#![deny(unsafe_code)]

use anyhow::{Context, Result, bail, ensure};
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
use wasmtime::component::types::{ComponentItem, Type};
use wasmtime::component::{Component, Linker};
use wasmtime::{Config, Engine, Store, StoreLimits, StoreLimitsBuilder};

// Only generated ABI bindings use unsafe code; the host never deserializes
// native code or exposes host functions to a guest.
#[allow(unsafe_code)]
pub mod bindings {
    wasmtime::component::bindgen!({
        path: "../guest/wit",
        world: "task-summary",
    });
}

pub const MAX_COMPONENT_BYTES: usize = 8 * 1024 * 1024;
const MAX_MEMORY_BYTES: usize = 16 * 1024 * 1024;
const MAX_OUTPUT_BYTES: usize = 1024;
const FUEL: u64 = 100_000;

pub fn read_bounded(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    // Reading at most limit + 1 also handles files that grow after metadata is read.
    File::open(path)
        .with_context(|| format!("open {}", path.display()))?
        .take((MAX_COMPONENT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .context("read component")?;
    ensure!(
        bytes.len() <= MAX_COMPONENT_BYTES,
        "component exceeds {MAX_COMPONENT_BYTES}-byte limit"
    );
    Ok(bytes)
}

pub fn read_component(path: &Path) -> Result<Vec<u8>> {
    let bytes = read_bounded(path)?;
    ensure!(
        bytes.starts_with(b"\0asm\x0d\0\x01\0"),
        "expected ordinary component Wasm bytes (not text, a core module or a precompiled artifact)"
    );
    Ok(bytes)
}

pub fn engine() -> Result<Engine> {
    configured_engine(false)
}

fn configured_engine(interruptible: bool) -> Result<Engine> {
    let mut config = Config::new();
    config
        .wasm_component_model(true)
        .consume_fuel(true)
        .epoch_interruption(interruptible)
        // Small calculation guests need little stack. This ceiling also makes
        // the recursion probe hit the stack limit before exhausting its fuel.
        .max_wasm_stack(64 * 1024);
    Engine::new(&config)
        .map_err(anyhow::Error::from)
        .context("create Wasmtime engine")
}

pub fn prepare(engine: &Engine, bytes: &[u8]) -> Result<bindings::TaskSummaryPre<StoreLimits>> {
    ensure!(
        bytes.len() <= MAX_COMPONENT_BYTES,
        "component exceeds {MAX_COMPONENT_BYTES}-byte limit"
    );
    let component = Component::new(engine, bytes)
        .map_err(anyhow::Error::from)
        .context("validate and compile component")?;
    prepare_component(engine, &component)
}

pub fn prepare_component(
    engine: &Engine,
    component: &Component,
) -> Result<bindings::TaskSummaryPre<StoreLimits>> {
    let ty = component.component_type();
    let imports: Vec<_> = ty.imports(engine).map(|(name, _)| name).collect();
    ensure!(
        imports.is_empty(),
        "host imports are forbidden: {imports:?}"
    );
    validate_signature(engine, &ty).context("component does not implement task-summary@0.1.0")?;
    let linker = Linker::new(engine);
    let pre = linker
        .instantiate_pre(component)
        .map_err(anyhow::Error::from)
        .context("link component without host capabilities")?;
    bindings::TaskSummaryPre::new(pre)
        .map_err(anyhow::Error::from)
        .context("component does not implement task-summary@0.1.0")
}

fn validate_signature(engine: &Engine, ty: &wasmtime::component::types::Component) -> Result<()> {
    // The generated Pre validates interface member names but defers nested
    // function signatures until instantiation. Check these before any start code.
    let Some(ComponentItem::ComponentInstance(interface)) = ty
        .get_export(engine, "json-browser:ex1/calculation@0.1.0")
        .map(|export| export.ty)
    else {
        bail!("missing calculation interface");
    };
    let Some(ComponentItem::ComponentFunc(function)) = interface
        .get_export(engine, "summarize")
        .map(|export| export.ty)
    else {
        bail!("missing summarize function");
    };
    ensure!(!function.async_(), "summarize must be synchronous");
    ensure!(
        function.params().collect::<Vec<_>>() == [("total", Type::U32), ("completed", Type::U32)],
        "summarize must accept total:u32 and completed:u32"
    );
    let results: Vec<_> = function.results().collect();
    let [Type::Result(result)] = results.as_slice() else {
        bail!("summarize must return a result");
    };
    ensure!(
        result.ok() == Some(Type::String),
        "summarize success must be a string"
    );
    let Some(Type::Enum(error)) = result.err() else {
        bail!("summarize error must be calculation-error");
    };
    ensure!(
        error.names().collect::<Vec<_>>() == ["invalid-counts"],
        "unexpected calculation-error cases"
    );
    let Some(ComponentItem::Type(declared_error)) = interface
        .get_export(engine, "calculation-error")
        .map(|export| export.ty)
    else {
        bail!("missing calculation-error type");
    };
    ensure!(
        declared_error == Type::Enum(error),
        "calculation-error type does not match result"
    );
    Ok(())
}

pub struct CallResult {
    pub value: String,
    pub duration: Duration,
    pub fuel_used: u64,
}

pub fn execute(
    pre: &bindings::TaskSummaryPre<StoreLimits>,
    total: u32,
    completed: u32,
) -> Result<CallResult> {
    execute_controlled(pre, total, completed, None, FUEL)
}

/// Cancellation and a deadline are host-owned; epochs must be driven from outside
/// the executing worker. These are coarse interruption, not hard real-time bounds.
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
            "calculation cancelled"
        );
        ensure!(
            Instant::now() < self.deadline,
            "calculation deadline exceeded"
        );
        Ok(())
    }
}

fn execute_controlled(
    pre: &bindings::TaskSummaryPre<StoreLimits>,
    total: u32,
    completed: u32,
    control: Option<ExecutionControl>,
    fuel: u64,
) -> Result<CallResult> {
    let started = Instant::now();
    let limits = StoreLimitsBuilder::new()
        .memory_size(MAX_MEMORY_BYTES)
        .memories(2)
        .table_elements(4096)
        .tables(2)
        .instances(8)
        .trap_on_grow_failure(true)
        .build();
    let mut store = Store::new(pre.engine(), limits);
    store.limiter(|limits| limits);
    if let Some(control) = &control {
        let callback_control = control.clone();
        store.set_epoch_deadline(1);
        store.epoch_deadline_callback(move |_| {
            callback_control
                .check()
                .map_err(|error| wasmtime::Error::msg(error.to_string()))?;
            Ok(wasmtime::UpdateDeadline::Continue(1))
        });
        // Check after installing the deadline so cancellation before initialization
        // cannot lose its sole epoch tick when the event loop is closing.
        control.check()?;
    } else {
        store.set_epoch_deadline(u64::MAX / 2);
    }
    // This single budget covers initialization, the call and canonical post-return.
    store
        .set_fuel(fuel)
        .map_err(anyhow::Error::from)
        .context("set guest fuel budget")?;
    let instance = pre
        .instantiate(&mut store)
        .map_err(anyhow::Error::from)
        .context("instantiate guest within limits")?;
    let result = instance
        .json_browser_ex1_calculation()
        .call_summarize(&mut store, total, completed)
        .map_err(anyhow::Error::from)
        .context("guest call or canonical post-return failed")?;
    let value = result.map_err(|error| anyhow::anyhow!("guest rejected input: {error:?}"))?;
    if let Some(control) = &control {
        control.check()?;
    }
    // Typed lifting has already copied the string into host memory. This is an
    // acceptance limit, not a pre-allocation bound; linear memory is bounded above.
    ensure!(
        value.len() <= MAX_OUTPUT_BYTES,
        "guest output exceeds {MAX_OUTPUT_BYTES}-byte limit"
    );
    Ok(CallResult {
        value,
        duration: started.elapsed(),
        fuel_used: fuel - store.get_fuel()?,
    })
}

/// Immutable, preflighted ordinary component bytes and compiled code. No guest
/// initialization or exported code runs during construction.
pub struct PreparedModule {
    bytes: Vec<u8>,
    pre: bindings::TaskSummaryPre<StoreLimits>,
}
impl PreparedModule {
    pub fn from_file(path: &Path) -> Result<Self> {
        Self::from_bytes(read_component(path)?)
    }
    /// Compile the exact owned bytes checked by the caller, without reopening a file.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        ensure!(
            bytes.len() <= MAX_COMPONENT_BYTES,
            "component exceeds {MAX_COMPONENT_BYTES}-byte limit"
        );
        ensure!(
            bytes.starts_with(b"\0asm\x0d\0\x01\0"),
            "expected ordinary component Wasm bytes (not text, a core module or a precompiled artifact)"
        );
        let engine = configured_engine(true)?;
        let pre = prepare(&engine, &bytes)?;
        Ok(Self { bytes, pre })
    }
    pub fn byte_len(&self) -> usize {
        self.bytes.len()
    }
    pub fn run(&self, total: u32, completed: u32) -> Result<CallResult> {
        execute(&self.pre, total, completed)
    }
    pub fn run_interruptible(
        &self,
        total: u32,
        completed: u32,
        control: ExecutionControl,
    ) -> Result<CallResult> {
        execute_controlled(&self.pre, total, completed, Some(control), FUEL)
    }
    pub fn increment_epoch(&self) {
        self.pre.engine().increment_epoch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A tiny hand-authored component exercises phases Rust guest fixtures cannot
    // conveniently customize. Its successful return is the string "ok".
    fn fixture(start: &str, call: &str, post_return: &str) -> String {
        format!(
            r#"(component
          (core module $m
            (memory (export "memory") 1)
            (data (i32.const 0) "\00\00\00\00\10\00\00\00\02\00\00\00")
            (data (i32.const 16) "ok")
            (func $start {start}) (start $start)
            (func (export "summarize") (param i32 i32) (result i32) {call})
            (func (export "post") (param i32) {post_return}))
          (core instance $i (instantiate $m))
          (alias core export $i "memory" (core memory $memory))
          (alias core export $i "summarize" (core func $run))
          (alias core export $i "post" (core func $post))
          (type $error (enum "invalid-counts"))
          (type $result (result string (error $error)))
          (type $signature (func (param "total" u32) (param "completed" u32) (result $result)))
          (func $summarize (type $signature)
            (canon lift (core func $run) (memory $memory) (post-return $post)))
          (instance $calculation
            (export "calculation-error" (type $error))
            (export "summarize" (func $summarize)))
          (export "json-browser:ex1/calculation@0.1.0" (instance $calculation)))"#
        )
    }

    #[test]
    fn normal_call_can_repeat_in_fresh_stores() -> Result<()> {
        let engine = engine()?;
        let pre = prepare(&engine, fixture("", "i32.const 0", "").as_bytes())?;
        assert_eq!(execute(&pre, 2, 1)?.value, "ok");
        assert_eq!(execute(&pre, 2, 1)?.value, "ok");
        Ok(())
    }

    #[test]
    fn failed_call_does_not_poison_next_fresh_store() -> Result<()> {
        let engine = engine()?;
        let pre = prepare(
            &engine,
            fixture("", "local.get 0 i32.eqz if unreachable end i32.const 0", "").as_bytes(),
        )?;
        let error = execute(&pre, 0, 0).err().context("expected trap")?;
        assert!(format!("{error:#}").contains("unreachable"));
        assert_eq!(execute(&pre, 2, 1)?.value, "ok");
        Ok(())
    }

    #[test]
    fn resource_and_cleanup_failures_allow_recovery_on_same_engine() -> Result<()> {
        let engine = engine()?;
        let good = prepare(&engine, fixture("", "i32.const 0", "").as_bytes())?;
        for (start, call, post, expected) in [
            ("(loop br 0)", "i32.const 0", "", "fuel"),
            ("", "(loop br 0) i32.const 0", "", "fuel"),
            ("", "i32.const 512 memory.grow drop i32.const 0", "", "grow"),
            ("", "i32.const 0", "(loop br 0)", "fuel"),
            ("", "i32.const 0", "unreachable", "unreachable"),
        ] {
            let bad = prepare(&engine, fixture(start, call, post).as_bytes())?;
            let error = execute(&bad, 2, 1)
                .err()
                .context("expected guest failure")?;
            assert!(format!("{error:#}").contains(expected), "{error:#}");
            assert_eq!(execute(&good, 2, 1)?.value, "ok");
        }
        Ok(())
    }

    #[test]
    fn rejects_host_imports_before_instantiation() -> Result<()> {
        let engine = engine()?;
        let error = prepare(&engine, br#"(component (import "host" (func)))"#)
            .err()
            .context("expected import rejection")?;
        assert!(format!("{error:#}").contains("host imports are forbidden"));
        Ok(())
    }

    #[test]
    fn rejects_missing_or_wrong_contract_before_instantiation() -> Result<()> {
        let engine = engine()?;
        for wat in [
            "(component)".to_owned(),
            fixture("(loop br 0)", "i32.const 0", "")
                .replace("(param \"total\" u32)", "(param \"total\" s32)"),
        ] {
            let error = prepare(&engine, wat.as_bytes())
                .err()
                .context("expected contract rejection")?;
            assert!(format!("{error:#}").contains("does not implement task-summary"));
        }
        Ok(())
    }

    #[test]
    fn rejects_malformed_and_oversized_components() -> Result<()> {
        let engine = engine()?;
        assert!(prepare(&engine, b"not wasm").is_err());
        let error = prepare(&engine, &vec![0; MAX_COMPONENT_BYTES + 1])
            .err()
            .context("expected size rejection")?;
        assert!(error.to_string().contains("exceeds"));
        Ok(())
    }

    #[test]
    fn fuel_limits_initialization_and_post_return() -> Result<()> {
        let engine = engine()?;
        for (start, post) in [("(loop br 0)", ""), ("", "(loop br 0)")] {
            let pre = prepare(&engine, fixture(start, "i32.const 0", post).as_bytes())?;
            let error = execute(&pre, 2, 1)
                .err()
                .context("expected fuel exhaustion")?;
            assert!(format!("{error:#}").contains("fuel"));
        }
        Ok(())
    }

    #[test]
    fn post_return_trap_discards_otherwise_valid_output() -> Result<()> {
        let engine = engine()?;
        let pre = prepare(
            &engine,
            fixture("", "i32.const 0", "unreachable").as_bytes(),
        )?;
        let error = execute(&pre, 2, 1)
            .err()
            .context("expected post-return failure")?;
        assert!(format!("{error:#}").contains("unreachable"));
        Ok(())
    }

    #[test]
    fn epochs_cancel_initialization_call_and_cleanup_and_deadline_then_recover() -> Result<()> {
        let engine = configured_engine(true)?;
        let good = prepare(&engine, fixture("", "i32.const 0", "").as_bytes())?;
        for (start, call, post, cancel) in [
            ("(loop br 0)", "i32.const 0", "", true),
            ("", "(loop br 0) i32.const 0", "", true),
            ("", "i32.const 0", "(loop br 0)", true),
            ("", "(loop br 0) i32.const 0", "", false),
        ] {
            let pre = prepare(&engine, fixture(start, call, post).as_bytes())?;
            let control = ExecutionControl::new(if cancel {
                Duration::from_secs(2)
            } else {
                Duration::from_millis(20)
            });
            let other = control.clone();
            let (sender, receiver) = std::sync::mpsc::channel();
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    // Test-only larger fuel lets epoch checks win deterministically
                    // over the normal 100,000-unit budget, which ends these loops
                    // before a wall-clock tick. Public entry points keep FUEL.
                    let error = execute_controlled(&pre, 2, 1, Some(control), 10_000_000_000)
                        .err()
                        .expect("expected interruption");
                    sender.send(format!("{error:#}")).unwrap();
                });
                std::thread::sleep(Duration::from_millis(5));
                if cancel {
                    other.cancel();
                }
                loop {
                    engine.increment_epoch();
                    match receiver.recv_timeout(Duration::from_millis(2)) {
                        Ok(error) => {
                            assert!(
                                error.contains(if cancel { "cancelled" } else { "deadline" }),
                                "{error}"
                            );
                            break;
                        }
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                        Err(error) => panic!("{error}"),
                    }
                }
            });
            assert_eq!(execute(&good, 2, 1)?.value, "ok");
        }
        Ok(())
    }
}
