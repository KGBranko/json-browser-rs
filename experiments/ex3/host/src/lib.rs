//! A single explicit service route; no browser or dependency-resolution framework.
use anyhow::{Context, Result, bail, ensure};
use std::{fs::File, io::Read, path::Path, sync::Arc};
use wasmtime::component::{
    Component, ComponentExportIndex, Linker, TypedFunc,
    types::{ComponentItem, Type},
};
use wasmtime::{Config, Engine, Store, StoreContextMut, StoreLimits, StoreLimitsBuilder};

pub mod signed_provider;

pub const SERVICE: &str = "json-browser:ex3/task-service@0.1.0";
pub const CLIENT: &str = "json-browser:ex3/client@0.1.0";
pub const MAX_COMPONENT_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_SERVICE_BYTES: usize = 1024;
const MAX_CLIENT_BYTES: usize = 2048;
const FUEL: u64 = 100_000;
type Summary = std::result::Result<String, ()>;
type SummaryFunc = TypedFunc<(u32, u32), (Summary,)>;

pub fn read_bounded(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .with_context(|| format!("open {}", path.display()))?
        .take((MAX_COMPONENT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= MAX_COMPONENT_BYTES,
        "component exceeds byte limit"
    );
    Ok(bytes)
}

pub fn runtime() -> Result<Engine> {
    let mut config = Config::new();
    config
        .wasm_component_model(true)
        .consume_fuel(true)
        .max_wasm_stack(64 * 1024);
    Ok(Engine::new(&config)?)
}

fn limits() -> StoreLimits {
    StoreLimitsBuilder::new()
        .memory_size(16 * 1024 * 1024)
        .memories(2)
        .tables(2)
        .table_elements(4096)
        .instances(8)
        .trap_on_grow_failure(true)
        .build()
}

fn compile(engine: &Engine, bytes: &[u8]) -> Result<Component> {
    ensure!(
        bytes.len() <= MAX_COMPONENT_BYTES,
        "component exceeds byte limit"
    );
    ensure!(
        bytes.starts_with(b"\0asm\x0d\0\x01\0"),
        "expected ordinary component Wasm bytes"
    );
    Component::new(engine, bytes)
        .map_err(anyhow::Error::from)
        .context("validate and compile component")
}

fn signature(engine: &Engine, item: ComponentItem, name: &str) -> Result<()> {
    let ComponentItem::ComponentInstance(interface) = item else {
        bail!("{name} must be an interface");
    };
    // No other function/type/resource in this imported capability is delegated.
    ensure!(
        interface.exports(engine).count() == 1,
        "{name} must contain exactly one function"
    );
    let function_name = if name == SERVICE {
        "summarize"
    } else {
        "render"
    };
    let Some(ComponentItem::ComponentFunc(function)) =
        interface.get_export(engine, function_name).map(|e| e.ty)
    else {
        bail!("{name} is missing {function_name}");
    };
    ensure!(!function.async_(), "{function_name} must be synchronous");
    ensure!(
        function.params().collect::<Vec<_>>() == [("total", Type::U32), ("completed", Type::U32)],
        "{function_name} must accept total:u32 and completed:u32"
    );
    let results: Vec<_> = function.results().collect();
    let [Type::Result(result)] = results.as_slice() else {
        bail!("{function_name} must return result<string>")
    };
    ensure!(
        result.ok() == Some(Type::String) && result.err().is_none(),
        "{function_name} must return result<string>"
    );
    Ok(())
}

struct Prepared {
    component: Component,
    function: ComponentExportIndex,
}
impl Prepared {
    fn new(engine: &Engine, bytes: &[u8], consumer: bool) -> Result<Self> {
        let component = compile(engine, bytes)?;
        let ty = component.component_type();
        let imports: Vec<_> = ty.imports(engine).collect();
        if consumer {
            ensure!(
                imports.len() == 1 && imports[0].0 == SERVICE,
                "consumer may import only exact {SERVICE}; provider admin/host imports are not delegated"
            );
            signature(engine, imports[0].1.ty.clone(), SERVICE)?;
        } else {
            ensure!(imports.is_empty(), "provider imports are forbidden");
        }
        let interface = if consumer { CLIENT } else { SERVICE };
        signature(
            engine,
            ty.get_export(engine, interface)
                .with_context(|| format!("missing exact {interface}"))?
                .ty,
            interface,
        )?;
        let instance = component
            .get_export_index(None, interface)
            .context("interface export index")?;
        let function = component
            .get_export_index(
                Some(&instance),
                if consumer { "render" } else { "summarize" },
            )
            .context("function export index")?;
        Ok(Self {
            component,
            function,
        })
    }

    fn invoke<T>(
        &self,
        linker: &Linker<T>,
        store: &mut Store<T>,
        total: u32,
        completed: u32,
    ) -> Result<Summary> {
        let instance = linker
            .instantiate(&mut *store, &self.component)
            .map_err(anyhow::Error::from)
            .context("guest initialization")?;
        let function: SummaryFunc = instance.get_typed_func(&mut *store, self.function)?;
        // Wasmtime 49 includes canonical post-return in TypedFunc::call.
        let (value,) = function
            .call(store, (total, completed))
            .map_err(anyhow::Error::from)
            .context("guest call or canonical cleanup")?;
        Ok(value)
    }
}

struct Provider {
    prepared: Prepared,
}
impl Provider {
    fn call(&self, total: u32, completed: u32) -> Result<Summary> {
        let engine = self.prepared.component.engine();
        let mut store = Store::new(engine, limits());
        store.limiter(|data| data);
        store.set_fuel(FUEL)?;
        let result = self
            .prepared
            .invoke(&Linker::new(engine), &mut store, total, completed)?;
        check_output(&result, MAX_SERVICE_BYTES, "provider")?;
        Ok(result)
    }
}

fn check_output(value: &Summary, limit: usize, who: &str) -> Result<()> {
    if let Ok(text) = value {
        ensure!(
            text.len() <= limit,
            "{who} result exceeds {limit}-byte limit"
        );
    }
    Ok(())
}

struct ConsumerData {
    limits: StoreLimits,
    calls: u8,
}

/// The trusted caller selects both modules. A reload validates before replacing
/// the immutable provider; neither guest can select paths or acquire capabilities.
pub struct Session {
    engine: Engine,
    consumer: Prepared,
    provider: Option<Arc<Provider>>,
}

#[cfg(test)]
mod signed_provider_tests;
#[cfg(test)]
mod tests;
impl Session {
    pub fn new(engine: &Engine, consumer: &[u8]) -> Result<Self> {
        Ok(Self {
            engine: engine.clone(),
            consumer: Prepared::new(engine, consumer, true)?,
            provider: None,
        })
    }

    pub fn reload_provider(&mut self, bytes: &[u8]) -> Result<()> {
        let prepared = Prepared::new(&self.engine, bytes, false)?;
        self.provider = Some(Arc::new(Provider { prepared }));
        Ok(())
    }

    pub fn reload_signed_provider(
        &mut self,
        selection: &signed_provider::SignedProvider,
    ) -> Result<()> {
        let prepared = selection.prepare(&self.engine)?;
        self.provider = Some(Arc::new(Provider { prepared }));
        Ok(())
    }

    pub fn call(&self, total: u32, completed: u32) -> Result<Summary> {
        let provider = self
            .provider
            .clone()
            .context("no explicitly selected provider")?;
        let mut linker = Linker::new(&self.engine);
        linker.instance(SERVICE)?.func_wrap(
            "summarize",
            move |mut caller: StoreContextMut<ConsumerData>, (total, completed): (u32, u32)| {
                if caller.data().calls != 0 {
                    return Err(wasmtime::Error::msg(
                        "delegated service call quota exceeded",
                    ));
                }
                caller.data_mut().calls += 1;
                // Separate store: no provider handles or unrelated exports reach A.
                Ok((provider
                    .call(total, completed)
                    .map_err(|e| wasmtime::Error::msg(format!("delegated provider: {e:#}")))?,))
            },
        )?;
        let mut store = Store::new(
            &self.engine,
            ConsumerData {
                limits: limits(),
                calls: 0,
            },
        );
        store.limiter(|data| &mut data.limits);
        store.set_fuel(FUEL)?;
        let result = self
            .consumer
            .invoke(&linker, &mut store, total, completed)?;
        check_output(&result, MAX_CLIENT_BYTES, "consumer")?;
        Ok(result)
    }
}
