//! EX2: guest composition and explicit completion requests; host-owned state.
use anyhow::{Context, Result, bail, ensure};
use json_browser_engine::{ComponentInstance, Engine, NodeId};
use json_browser_protocol::{Action, Expr, Node};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::Read,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use wasmtime::component::{
    Component, Linker,
    types::{ComponentItem, Type},
};
use wasmtime::{Config, Store, StoreLimits, StoreLimitsBuilder};

#[allow(unsafe_code)]
mod bindings {
    wasmtime::component::bindgen!({ path: "../guest/wit", world: "task-status" });
}

pub const MAX_COMPONENT_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_DESCRIPTION_BYTES: usize = 16 * 1024;
const MAX_NODES: usize = 64;
const MAX_DEPTH: usize = 8;
const FUEL: u64 = 100_000;

pub fn read_bounded(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take((MAX_COMPONENT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= MAX_COMPONENT_BYTES,
        "component exceeds byte limit"
    );
    Ok(bytes)
}

pub fn runtime() -> Result<wasmtime::Engine> {
    let mut config = Config::new();
    config
        .wasm_component_model(true)
        .consume_fuel(true)
        .epoch_interruption(true)
        .max_wasm_stack(64 * 1024);
    Ok(wasmtime::Engine::new(&config)?)
}

/// Compiled once, but every description call has a fresh limited store.
pub struct Prepared(bindings::TaskStatusPre<StoreLimits>);

#[derive(Clone)]
pub struct ExecutionControl {
    cancelled: Arc<AtomicBool>,
    deadline: Instant,
}
impl ExecutionControl {
    pub fn new(timeout: Duration) -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            deadline: Instant::now() + timeout,
        }
    }
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }
    fn check(&self) -> Result<()> {
        ensure!(
            !self.cancelled.load(Ordering::Acquire),
            "component request cancelled"
        );
        ensure!(
            Instant::now() < self.deadline,
            "component request deadline exceeded"
        );
        Ok(())
    }
}

impl Prepared {
    pub fn new(runtime: &wasmtime::Engine, bytes: &[u8]) -> Result<Self> {
        ensure!(
            bytes.len() <= MAX_COMPONENT_BYTES,
            "component exceeds byte limit"
        );
        ensure!(
            bytes.starts_with(b"\0asm\x0d\0\x01\0"),
            "expected ordinary component Wasm bytes"
        );
        let component = Component::new(runtime, bytes)
            .map_err(anyhow::Error::from)
            .context("compile component")?;
        Self::from_component(runtime, &component)
    }

    /// Reuse one compiled component when a later experiment adds checked exports.
    pub fn from_component(runtime: &wasmtime::Engine, component: &Component) -> Result<Self> {
        let ty = component.component_type();
        ensure!(ty.imports(runtime).len() == 0, "host imports are forbidden");
        // Generated Pre checks member names, but nested function types must be
        // checked here too, before any possibly nonterminating start function.
        let Some(ComponentItem::ComponentInstance(interface)) = ty
            .get_export(runtime, "json-browser:ex2/composition@0.2.0")
            .map(|e| e.ty)
        else {
            bail!("missing composition@0.2.0 interface")
        };
        let Some(ComponentItem::ComponentFunc(function)) =
            interface.get_export(runtime, "describe").map(|e| e.ty)
        else {
            bail!("missing describe function")
        };
        ensure!(
            !function.async_()
                && function.params().len() == 0
                && function.results().collect::<Vec<_>>() == [Type::String],
            "describe must be synchronous () -> string"
        );
        let Some(ComponentItem::ComponentFunc(function)) = interface
            .get_export(runtime, "request-completion")
            .map(|e| e.ty)
        else {
            bail!("missing request-completion function")
        };
        ensure!(
            !function.async_()
                && function.params().collect::<Vec<_>>() == [("completed", Type::Bool)]
                && function.results().collect::<Vec<_>>() == [Type::Bool],
            "request-completion must be synchronous (completed:bool) -> bool"
        );
        let pre = Linker::new(runtime).instantiate_pre(component)?;
        Ok(Self(bindings::TaskStatusPre::new(pre)?))
    }

    fn fresh_instance(
        &self,
        control: Option<&ExecutionControl>,
        fuel: u64,
    ) -> Result<(Store<StoreLimits>, bindings::TaskStatus)> {
        let limits = StoreLimitsBuilder::new()
            .memory_size(16 * 1024 * 1024)
            .memories(2)
            .table_elements(4096)
            .tables(2)
            .instances(8)
            .trap_on_grow_failure(true)
            .build();
        let mut store = Store::new(self.0.engine(), limits);
        store.limiter(|limits| limits);
        if let Some(control) = control {
            let callback = control.clone();
            store.set_epoch_deadline(1);
            store.epoch_deadline_callback(move |_| {
                callback
                    .check()
                    .map_err(|e| wasmtime::Error::msg(e.to_string()))?;
                Ok(wasmtime::UpdateDeadline::Continue(1))
            });
            control.check()?;
        } else {
            store.set_epoch_deadline(u64::MAX / 2);
        }
        // This budget covers initialization, the selected call and canonical post-return.
        store.set_fuel(fuel)?;
        let guest = self
            .0
            .instantiate(&mut store)
            .map_err(anyhow::Error::from)
            .context("guest initialization")?;
        Ok((store, guest))
    }

    pub fn describe(&self) -> Result<Description> {
        let (mut store, guest) = self.fresh_instance(None, FUEL)?;
        let text = guest
            .json_browser_ex2_composition()
            .call_describe(&mut store)
            .map_err(anyhow::Error::from)
            .context("guest description or canonical cleanup")?;
        // Canonical lifting already allocated text; this is an acceptance bound,
        // not a bound on total host allocation. No guest/store survives this call.
        Description::parse(&text)
    }

    /// No application/engine handle enters the guest. The caller must return the
    /// result to the matching engine request, which alone can commit its bool.
    pub fn request_completion(&self, completed: bool) -> Result<bool> {
        self.run_request(completed, None)
    }

    pub fn increment_epoch(&self) {
        self.0.engine().increment_epoch();
    }

    pub fn request_completion_interruptible(
        &self,
        completed: bool,
        control: ExecutionControl,
    ) -> Result<bool> {
        self.run_request(completed, Some(&control))
    }

    fn run_request(&self, completed: bool, control: Option<&ExecutionControl>) -> Result<bool> {
        let (mut store, guest) = self.fresh_instance(control, FUEL)?;
        let result = guest
            .json_browser_ex2_composition()
            .call_request_completion(&mut store, completed)
            .map_err(anyhow::Error::from)
            .context("guest completion request or canonical cleanup")?;
        if let Some(control) = control {
            control.check()?;
        }
        Ok(result)
    }
}

#[derive(Clone)]
pub struct Description(Node);

/// Only the trusted host supplies application state-key mappings.
#[derive(Clone, Copy)]
pub struct Properties<'a> {
    pub label: &'a str,
    pub completed: &'a str,
}

impl Description {
    pub fn parse(text: &str) -> Result<Self> {
        ensure!(
            text.len() <= MAX_DESCRIPTION_BYTES,
            "description exceeds byte limit"
        );
        let value: Value = serde_json::from_str(text).context("description JSON")?;
        check_shape(&value, 1, &mut 0)?;
        let node: Node = serde_json::from_value(value).context("description node")?;
        // Validate in the slot namespace first, including inactive branches,
        // duplicate IDs, styles and property types. No runtime allocation yet.
        let slots = json!({"label":"", "completed":false})
            .as_object()
            .unwrap()
            .clone();
        node.validate(&slots)?;
        prepare_node(
            &mut node.clone(),
            "candidate",
            Properties {
                label: "label",
                completed: "completed",
            },
        )?;
        Ok(Self(node))
    }

    pub fn mount(
        &self,
        engine: &mut Engine,
        parent: NodeId,
        instance: &str,
        properties: Properties<'_>,
    ) -> Result<NodeId> {
        let node = self.mapped_node(engine, instance, properties)?;
        Ok(engine.append_child(parent, node)?)
    }

    pub fn mount_component(
        &self,
        engine: &mut Engine,
        parent: NodeId,
        instance: &str,
        properties: Properties<'_>,
    ) -> Result<ComponentInstance> {
        let node = self.mapped_node(engine, instance, properties)?;
        Ok(engine.append_component_child(parent, node, properties.completed)?)
    }

    fn mapped_node(
        &self,
        engine: &Engine,
        instance: &str,
        properties: Properties<'_>,
    ) -> Result<Node> {
        ensure!(valid_id(instance), "invalid component instance ID");
        ensure!(
            engine.state(properties.label).is_some_and(Value::is_string),
            "label mapping must name a string"
        );
        ensure!(
            engine
                .state(properties.completed)
                .is_some_and(Value::is_boolean),
            "completed mapping must name a bool"
        );
        let mut node = self.0.clone();
        prepare_node(&mut node, instance, properties)?;
        // A host-owned root name prevents two live mounts using the same
        // instance namespace, even if a guest supplies no author IDs.
        match &mut node {
            Node::Container { id, .. } | Node::Text { id, .. } | Node::Button { id, .. } => {
                *id = Some(format!("ex2/{instance}"))
            }
            _ => unreachable!("checked component primitive"),
        }
        Ok(node)
    }
}

fn check_shape(value: &Value, depth: usize, count: &mut usize) -> Result<()> {
    *count += 1;
    ensure!(
        depth <= MAX_DEPTH && *count <= MAX_NODES,
        "description exceeds node/depth limit"
    );
    match value.get("type").and_then(Value::as_str) {
        Some("text" | "button") => {}
        Some("container") => {
            for child in value
                .get("children")
                .and_then(Value::as_array)
                .context("expected container children")?
            {
                check_shape(child, depth + 1, count)?;
            }
        }
        _ => bail!("only container/text/event-button primitives are allowed"),
    }
    Ok(())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn prepare_node(node: &mut Node, instance: &str, properties: Properties<'_>) -> Result<()> {
    let (id, bindings) = match node {
        Node::Container { id, bindings, .. }
        | Node::Text { id, bindings, .. }
        | Node::Button { id, bindings, .. } => (id, bindings),
        _ => bail!("only container/text/event-button primitives are allowed"),
    };
    if let Some(id) = id {
        ensure!(valid_id(id), "invalid local author ID");
        *id = format!("ex2/{instance}/{id}");
    }
    for expression in [
        &mut bindings.visible,
        &mut bindings.enabled,
        &mut bindings.color,
        &mut bindings.background,
    ]
    .into_iter()
    .flatten()
    {
        prepare_expression(expression, properties)?;
    }
    match node {
        Node::Container { children, .. } => {
            for child in children {
                prepare_node(child, instance, properties)?;
            }
        }
        Node::Text { text, .. } => prepare_expression(text, properties)?,
        Node::Button { text, on_click, .. } => {
            ensure!(
                matches!(on_click, Action::Ex2Emit { .. }),
                "component buttons may only emit toggle-completed"
            );
            prepare_expression(text, properties)?;
        }
        _ => unreachable!(),
    }
    Ok(())
}

#[cfg(test)]
#[path = "control_tests.rs"]
mod control_tests;
pub mod proof;

fn prepare_expression(expression: &mut Expr, properties: Properties<'_>) -> Result<()> {
    match expression {
        Expr::String(_) | Expr::Number(_) | Expr::Bool(_) => {}
        Expr::State(key) => {
            *key = match key.as_str() {
                "label" => properties.label.to_owned(),
                "completed" => properties.completed.to_owned(),
                _ => bail!("undeclared component property"),
            }
        }
        Expr::Concat(parts) => {
            for part in parts {
                prepare_expression(part, properties)?;
            }
        }
        Expr::Equal(left, right) => {
            prepare_expression(left, properties)?;
            prepare_expression(right, properties)?;
        }
        Expr::If {
            condition,
            then_value,
            else_value,
        } => {
            prepare_expression(condition, properties)?;
            prepare_expression(then_value, properties)?;
            prepare_expression(else_value, properties)?;
        }
        _ => bail!("collection/item reads are forbidden"),
    }
    Ok(())
}
