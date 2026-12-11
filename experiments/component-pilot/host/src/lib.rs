//! No-import, fresh-store implementation of the versioned component pilot ABI.
use anyhow::{Result, ensure};
pub use json_browser_ex2_host::{read_bounded, runtime};
pub use json_browser_ex4_host::{Appearance, Drawing};
use json_browser_protocol::pilot::{Descriptor, Presentation};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use wasmtime::{
    Store, StoreLimits, StoreLimitsBuilder,
    component::{
        Component, Linker,
        types::{ComponentItem, Type},
    },
};

#[allow(unsafe_code)]
mod bindings {
    wasmtime::component::bindgen!({ path: "../../../docs/component-pilot", world: "widget" });
}
use bindings::exports::json_browser::component_pilot::component::{Property, Scalar};
#[cfg(test)]
mod tests;
pub const INTERFACE: &str = "json-browser:component-pilot/component@0.1.0";
static RUNTIME: std::sync::OnceLock<wasmtime::Engine> = std::sync::OnceLock::new();
fn shared_runtime() -> Result<wasmtime::Engine> {
    if let Some(engine) = RUNTIME.get() {
        return Ok(engine.clone());
    }
    let _ = RUNTIME.set(runtime()?);
    Ok(RUNTIME.get().expect("initialized runtime").clone())
}
pub fn tick_preflight() {
    if let Some(engine) = RUNTIME.get() {
        engine.increment_epoch();
    }
}
#[derive(Clone)]
pub struct Control {
    cancelled: Arc<AtomicBool>,
    deadline: Instant,
}
impl Default for Control {
    fn default() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            deadline: Instant::now() + Duration::from_secs(1),
        }
    }
}
impl Control {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }
    fn check(&self) -> Result<()> {
        ensure!(
            !self.cancelled.load(Ordering::Acquire) && Instant::now() < self.deadline,
            "component cancelled/deadline exceeded"
        );
        Ok(())
    }
}
pub struct Prepared {
    pre: bindings::WidgetPre<StoreLimits>,
    pub descriptor: Arc<Descriptor>,
    pub sha256: String,
}
fn scalar(t: Type) -> bool {
    let Type::Variant(v) = t else {
        return false;
    };
    let c: Vec<_> = v.cases().collect();
    c.len() == 3
        && c[0].name == "text"
        && c[0].ty == Some(Type::String)
        && c[1].name == "flag"
        && c[1].ty == Some(Type::Bool)
        && c[2].name == "unsigned"
        && c[2].ty == Some(Type::U32)
}
fn record(t: Type, first: &str) -> bool {
    let Type::Record(r) = t else {
        return false;
    };
    let f: Vec<_> = r.fields().collect();
    f.len() == 2
        && f[0].name == first
        && f[0].ty == Type::String
        && f[1].name == "value"
        && scalar(f[1].ty.clone())
}
fn properties(t: &Type) -> bool {
    matches!(t, Type::List(l) if record(l.ty(), "name"))
}
fn output(t: &Type, activation: bool) -> bool {
    let Type::Result(r) = t else {
        return false;
    };
    r.err() == Some(Type::String)
        && if activation {
            matches!(r.ok(), Some(Type::Option(o)) if record(o.ty(), "event"))
        } else {
            r.ok() == Some(Type::String)
        }
}
impl Prepared {
    pub fn new(bytes: &[u8], sha256: String) -> Result<Self> {
        ensure!(
            bytes.len() <= 8 * 1024 * 1024 && bytes.starts_with(b"\0asm\x0d\0\x01\0"),
            "expected bounded ordinary component Wasm"
        );
        let runtime = shared_runtime()?;
        let component = Component::new(&runtime, bytes)?;
        let ty = component.component_type();
        ensure!(
            ty.imports(&runtime).len() == 0,
            "component imports forbidden"
        );
        let Some(ComponentItem::ComponentInstance(interface)) =
            ty.get_export(&runtime, INTERFACE).map(|e| e.ty)
        else {
            anyhow::bail!("missing {INTERFACE}");
        };
        for (name, count, activation) in [
            ("describe", 0, false),
            ("present", 1, false),
            ("activate", 2, true),
        ] {
            let Some(ComponentItem::ComponentFunc(f)) =
                interface.get_export(&runtime, name).map(|e| e.ty)
            else {
                anyhow::bail!("missing {name}");
            };
            let params: Vec<_> = f.params().collect();
            let results: Vec<_> = f.results().collect();
            ensure!(
                !f.async_()
                    && params.len() == count
                    && results.len() == 1
                    && output(&results[0], activation),
                "incompatible {name} result/signature"
            );
            if count > 0 {
                ensure!(
                    params[0].0 == "properties" && properties(&params[0].1),
                    "incompatible property list"
                );
            }
            if activation {
                ensure!(
                    params[1] == ("source", Type::String),
                    "incompatible activation source"
                );
            }
        }
        let pre = bindings::WidgetPre::new(Linker::new(&runtime).instantiate_pre(&component)?)?;
        let control = Control::default();
        let (mut store, guest) = instantiate(&pre, control.clone())?;
        let text = guest
            .json_browser_component_pilot_component()
            .call_describe(&mut store)?
            .map_err(|e| anyhow::anyhow!(bounded_error(e)))?;
        control.check()?;
        let descriptor: Descriptor = json_browser_protocol::pilot::parse(&text)?;
        descriptor.validate()?;
        Ok(Self {
            pre,
            descriptor: Arc::new(descriptor),
            sha256,
        })
    }
    pub fn tick(&self) {
        self.pre.engine().increment_epoch();
    }
    pub fn present(
        &self,
        properties: &BTreeMap<String, Value>,
        control: Control,
    ) -> Result<Presentation> {
        let values = self.values(properties)?;
        let (mut store, guest) = instantiate(&self.pre, control.clone())?;
        let text = guest
            .json_browser_component_pilot_component()
            .call_present(&mut store, &values)?
            .map_err(|e| anyhow::anyhow!(bounded_error(e)))?;
        control.check()?;
        let p: Presentation = json_browser_protocol::pilot::parse(&text)?;
        p.validate(&self.descriptor)?;
        for part in self.descriptor.parts() {
            if let json_browser_protocol::pilot::Part::Surface {
                id, width, height, ..
            } = part
            {
                let commands = p
                    .nodes
                    .iter()
                    .find_map(|n| match n {
                        json_browser_protocol::pilot::Leaf::Surface {
                            id: target,
                            commands,
                        } if target == id => Some(commands),
                        _ => None,
                    })
                    .expect("validated surface target");
                drawing(*width, *height, commands)?;
            }
        }
        Ok(p)
    }
    pub fn activate(
        &self,
        properties: &BTreeMap<String, Value>,
        source: &str,
        control: Control,
    ) -> Result<Option<(String, Value)>> {
        let values = self.values(properties)?;
        ensure!(self.descriptor.parts().into_iter().any(|p| matches!(p, json_browser_protocol::pilot::Part::Button { id, .. } if id == source)), "unknown activation source");
        let (mut store, guest) = instantiate(&self.pre, control.clone())?;
        let result = guest
            .json_browser_component_pilot_component()
            .call_activate(&mut store, &values, source)?
            .map_err(|e| anyhow::anyhow!(bounded_error(e)))?;
        control.check()?;
        result
            .map(|e| {
                let domain = self
                    .descriptor
                    .events
                    .get(&e.event)
                    .and_then(|p| self.descriptor.properties.get(p))
                    .ok_or_else(|| anyhow::anyhow!("undeclared emission"))?;
                let value = match e.value {
                    Scalar::Text(s) => Value::String(s),
                    Scalar::Flag(b) => Value::Bool(b),
                    Scalar::Unsigned(n) => Value::from(n),
                };
                ensure!(domain.accepts(&value), "emission outside declared domain");
                Ok((e.event, value))
            })
            .transpose()
    }
    fn values(&self, properties: &BTreeMap<String, Value>) -> Result<Vec<Property>> {
        ensure!(
            properties.len() == self.descriptor.properties.len(),
            "property count mismatch"
        );
        self.descriptor
            .properties
            .iter()
            .map(|(name, d)| {
                let value = properties
                    .get(name)
                    .ok_or_else(|| anyhow::anyhow!("missing property {name}"))?;
                ensure!(d.accepts(value), "property {name} outside domain");
                let value = match value {
                    Value::String(s) => Scalar::Text(s.clone()),
                    Value::Bool(b) => Scalar::Flag(*b),
                    _ => Scalar::Unsigned(value.as_u64().unwrap() as u32),
                };
                Ok(Property {
                    name: name.clone(),
                    value,
                })
            })
            .collect()
    }
}
fn instantiate(
    pre: &bindings::WidgetPre<StoreLimits>,
    control: Control,
) -> Result<(Store<StoreLimits>, bindings::Widget)> {
    control.check()?;
    let limits = StoreLimitsBuilder::new()
        .memory_size(16 * 1024 * 1024)
        .memories(2)
        .tables(2)
        .table_elements(4096)
        .instances(8)
        .trap_on_grow_failure(true)
        .build();
    let mut store = Store::new(pre.engine(), limits);
    store.limiter(|s| s);
    store.set_fuel(100_000)?;
    store.set_epoch_deadline(1);
    store.epoch_deadline_callback(move |_| {
        control
            .check()
            .map_err(|e| wasmtime::Error::msg(e.to_string()))?;
        Ok(wasmtime::UpdateDeadline::Continue(1))
    });
    let guest = pre.instantiate(&mut store)?;
    Ok((store, guest))
}
fn bounded_error(text: String) -> String {
    if text.len() > 1024 {
        "Component guest error exceeds 1 KiB".into()
    } else {
        text
    }
}
pub fn drawing(width: f64, height: f64, commands: &[Value]) -> Result<Drawing> {
    // Adapt validated numeric geometry to the existing renderer; frame names are
    // internal cache data, never a guest-facing selection mechanism in this ABI.
    Drawing::parse(&serde_json::json!({"target":"surface","width":width,"height":height,"frames":[{"name":"current","commands":commands}]}).to_string())
}
