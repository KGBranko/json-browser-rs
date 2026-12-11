//! One execution worker, one occupied slot, no backlog or UI-thread joins.
use crate::AppEvent;
use json_browser_engine::{CalculationIdentity, CalculationRequest};
use json_browser_ex1_host::{ExecutionControl, PreparedModule};
use std::{
    sync::{
        Arc,
        mpsc::{self, SyncSender},
    },
    time::Duration,
};
use winit::event_loop::EventLoopProxy;

pub const EPOCH_INTERVAL: Duration = Duration::from_millis(10);
pub const CALCULATION_TIMEOUT: Duration = Duration::from_secs(1);
const WORKER_STACK_BYTES: usize = 2 * 1024 * 1024;

pub struct CalculationEvent {
    pub identity: CalculationIdentity,
    pub result: Result<String, String>,
}
struct Work {
    request: CalculationRequest,
    module: Arc<PreparedModule>,
    control: ExecutionControl,
}
struct Active {
    identity: CalculationIdentity,
    module: Arc<PreparedModule>,
    control: ExecutionControl,
}
pub struct CalculationWorker {
    sender: SyncSender<Work>,
    active: Option<Active>,
}

impl CalculationWorker {
    pub fn new(proxy: EventLoopProxy<AppEvent>) -> Result<Self, std::io::Error> {
        Self::spawn(move |event| proxy.send_event(event).is_ok())
    }

    pub(super) fn spawn(
        send: impl Fn(AppEvent) -> bool + Send + 'static,
    ) -> Result<Self, std::io::Error> {
        Self::spawn_with(send, |module, inputs, control| {
            module
                .run_interruptible(inputs[0], inputs[1], control)
                .map(|result| result.value)
                .map_err(|error| crate::ex1::diagnostic(format_args!("{error:#}"), 2048))
        })
    }

    fn spawn_with(
        send: impl Fn(AppEvent) -> bool + Send + 'static,
        run: impl Fn(Arc<PreparedModule>, [u32; 2], ExecutionControl) -> Result<String, String>
        + Send
        + 'static,
    ) -> Result<Self, std::io::Error> {
        let (sender, receiver) = mpsc::sync_channel::<Work>(1);
        std::thread::Builder::new()
            .name("ex1-calculation".into())
            .stack_size(WORKER_STACK_BYTES)
            .spawn(move || {
                while let Ok(work) = receiver.recv() {
                    let result = run(work.module, work.request.inputs, work.control);
                    // run has dropped the per-call store and instance before delivery.
                    if !send(AppEvent::Calculation(CalculationEvent {
                        identity: work.request.identity,
                        result,
                    })) {
                        break;
                    }
                }
            })?;
        Ok(Self {
            sender,
            active: None,
        })
    }

    pub fn submit(
        &mut self,
        request: CalculationRequest,
        module: Arc<PreparedModule>,
    ) -> Result<(), &'static str> {
        self.submit_with_timeout(request, module, CALCULATION_TIMEOUT)
    }
    fn submit_with_timeout(
        &mut self,
        request: CalculationRequest,
        module: Arc<PreparedModule>,
        timeout: Duration,
    ) -> Result<(), &'static str> {
        if self.active.is_some() {
            return Err("Calculation is busy");
        }
        let control = ExecutionControl::new(timeout);
        let active = Active {
            identity: request.identity.clone(),
            module: module.clone(),
            control: control.clone(),
        };
        self.sender
            .try_send(Work {
                request,
                module,
                control,
            })
            .map_err(|_| "Calculation worker is unavailable")?;
        self.active = Some(active);
        Ok(())
    }
    pub fn is_busy(&self) -> bool {
        self.active.is_some()
    }
    pub fn tick(&self) {
        if let Some(active) = &self.active {
            active.module.increment_epoch();
        }
    }
    pub fn cancel(&self) {
        if let Some(active) = &self.active {
            active.control.cancel();
            active.module.increment_epoch();
        }
    }
    /// Only consuming the matching completion releases capacity, even if the
    /// corresponding document has already been replaced or the result invalidated.
    pub fn finish(&mut self, identity: &CalculationIdentity) -> bool {
        if !self
            .active
            .as_ref()
            .is_some_and(|active| &active.identity == identity)
        {
            return false;
        }
        self.active = None;
        true
    }
}

impl Drop for CalculationWorker {
    fn drop(&mut self) {
        self.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ex1_tests::{component_source, configured, open},
        reload_tests::DocumentFile,
    };
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn activate(app: &mut crate::App) {
        app.engine
            .click(app.engine.find("calculate").unwrap())
            .unwrap();
        app.handle_calculation();
    }
    fn completion(receiver: &mpsc::Receiver<AppEvent>) -> CalculationEvent {
        match receiver.recv_timeout(Duration::from_secs(5)).unwrap() {
            AppEvent::Calculation(event) => event,
            _ => panic!("expected calculation completion"),
        }
    }
    fn real_worker(app: &mut crate::App) -> mpsc::Receiver<AppEvent> {
        let (sender, receiver) = mpsc::channel();
        app.calculation_worker =
            Some(CalculationWorker::spawn(move |event| sender.send(event).is_ok()).unwrap());
        receiver
    }

    /// Keeps the real native event loop observable while its worker slot is
    /// occupied. The pause is test instrumentation, never a guest host import
    /// or a production setting. Later calls use the ordinary runner directly.
    #[cfg(target_os = "windows")]
    #[test]
    #[ignore = "manual native check: desktop, component path and interactive stdin required"]
    fn native_pending_worker_acceptance() -> Result<(), Box<dyn std::error::Error>> {
        use std::sync::atomic::AtomicBool;
        use winit::{event_loop::EventLoop, platform::windows::EventLoopBuilderExtWindows};

        let component = std::env::var_os("JSON_BROWSER_EX1_TEST_COMPONENT")
            .ok_or("set JSON_BROWSER_EX1_TEST_COMPONENT to the EX1 A component path")?;
        let mut document: serde_json::Value =
            serde_json::from_str(include_str!("../../../experiments/ex1/worker-smoke.json"))?;
        document["title"] = json!("EX1 TEST ONLY — paused worker");
        document["root"]["children"][3]["onClick"]["path"] = json!(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples/hello.json")
                .to_str()
                .ok_or("test navigation path must be UTF-8")?
        );
        let doc = DocumentFile::new(&document);
        let source = crate::Source::File(doc.0.clone());
        let event_loop = EventLoop::<AppEvent>::with_user_event()
            .with_any_thread(true)
            .build()?;
        let mut app = crate::reload_tests::app(None);
        app.debug = true;
        app.ex1 = Some(crate::ex1::LocalGrant {
            source: source.clone(),
            module: "task-summary".into(),
            location: crate::ex1::ModuleLocation::Component(component.into()),
            snapshot: None,
        });
        app.loader = Some(crate::DocumentLoader::new(event_loop.create_proxy())?);
        let proxy = event_loop.create_proxy();
        let first = Arc::new(AtomicBool::new(true));
        let waiting = first.clone();
        app.calculation_worker = Some(CalculationWorker::spawn_with(
            move |event| proxy.send_event(event).is_ok(),
            move |module, inputs, control| {
                if waiting.swap(false, Ordering::SeqCst) {
                    eprintln!(
                        "TEST ONLY: worker paused; inputs={inputs:?}. Send Enter to stdin to release. Production deadline/cancellation still applies."
                    );
                    let mut line = String::new();
                    if std::io::stdin()
                        .read_line(&mut line)
                        .map_err(|error| error.to_string())?
                        == 0
                    {
                        return Err("test stdin closed before release".into());
                    }
                    eprintln!("TEST ONLY: worker released");
                }
                module
                    .run_interruptible(inputs[0], inputs[1], control)
                    .map(|result| result.value)
                    .map_err(|error| crate::ex1::diagnostic(format_args!("{error:#}"), 2048))
            },
        )?);
        app.open_document(Some(source), "test open")?;
        event_loop.run_app(&mut app)?;
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(
            !first.load(Ordering::SeqCst),
            "activate Calculate before closing"
        );
        Ok(())
    }

    #[test]
    fn real_worker_commits_only_on_event_consumption_with_stable_nodes_and_equal_result_noop() {
        let (mut app, doc, _module, loader_events) = configured();
        open(&mut app, &doc, &loader_events);
        let events = real_worker(&mut app);
        let nodes: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
        let rects = app.view.rects.clone();
        let created = app.engine.metrics().nodes_created;
        let evaluations = app.engine.metrics().binding_evaluation_count;
        app.engine.take_dirty();
        activate(&mut app);
        let event = completion(&events);
        assert_eq!(app.engine.state("summary"), Some(&json!("Last summary")));
        assert!(app.calculation_worker.as_ref().unwrap().is_busy());
        assert!(app.finish_calculation(event));
        assert_eq!(app.engine.state("summary"), Some(&json!("ok")));
        assert_eq!(
            app.engine.metrics().binding_evaluation_count,
            evaluations + 1
        );
        assert_eq!(app.engine.metrics().nodes_created, created);
        assert_eq!(
            app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
            nodes
        );
        assert_eq!(app.view.rects, rects);
        app.engine.take_dirty();
        activate(&mut app);
        assert!(!app.finish_calculation(completion(&events)));
        assert_eq!(
            app.engine.metrics().binding_evaluation_count,
            evaluations + 1
        );
        assert!(app.engine.pending_work().paint.is_empty());
    }

    #[test]
    fn cancelled_work_retains_capacity_across_reload_until_consumed_without_replacement_workers() {
        let (mut app, doc, _module, loader_events) = configured();
        open(&mut app, &doc, &loader_events);
        let (sender, events) = mpsc::channel();
        let (started, starts) = mpsc::channel();
        let (release, gate) = mpsc::sync_channel(0);
        let executions = Arc::new(AtomicUsize::new(0));
        let count = executions.clone();
        app.calculation_worker = Some(
            CalculationWorker::spawn_with(
                move |event| sender.send(event).is_ok(),
                move |_module, _, control| {
                    count.fetch_add(1, Ordering::SeqCst);
                    started.send(std::thread::current().id()).unwrap();
                    gate.recv_timeout(Duration::from_secs(5)).unwrap();
                    control.cancel(); // deliberately return a result even after cancellation
                    Ok("gated result".into())
                },
            )
            .unwrap(),
        );
        let mut thread_id = None;
        for _ in 0..3 {
            activate(&mut app);
            let id = starts.recv_timeout(Duration::from_secs(5)).unwrap();
            if let Some(expected) = thread_id {
                assert_eq!(id, expected);
            } else {
                thread_id = Some(id);
            }
            let busy = app
                .engine
                .click(app.engine.find("calculate").unwrap())
                .unwrap_err();
            app.report_calculation_action_error(&busy.to_string());
            assert!(app.calculation_status.as_ref().unwrap().contains("busy"));
            // Engine mutation and view synchronization remain usable while gated.
            app.engine
                .edit_text(
                    app.engine.find("editor").unwrap(),
                    "edited while pending".into(),
                )
                .unwrap();
            app.view.sync(&mut app.engine, 280.0, 80.0).unwrap();
            app.view.scroll_by(50.0);
            open(&mut app, &doc, &loader_events); // successful reload cancels old work
            activate(&mut app); // new engine accepts a request, worker remains occupied
            assert_eq!(
                app.calculation_status.as_deref(),
                Some("Calculation is busy")
            );
            assert!(starts.try_recv().is_err());
            release.send(()).unwrap();
            let mut old = completion(&events);
            let actual = old.identity.clone();
            old.identity.request_id += 100;
            assert!(!app.finish_calculation(old));
            assert!(app.calculation_worker.as_ref().unwrap().is_busy());
            assert!(!app.finish_calculation(CalculationEvent {
                identity: actual,
                result: Ok("stale".into())
            }));
            assert!(!app.calculation_worker.as_ref().unwrap().is_busy());
            assert_eq!(app.engine.state("summary"), Some(&json!("Last summary")));
        }
        assert_eq!(executions.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn event_delivery_rechecks_inputs_output_conflicts_and_failed_navigation() {
        let (mut app, doc, _module, loader_events) = configured();
        open(&mut app, &doc, &loader_events);
        let events = real_worker(&mut app);
        for conflict in ["inputs", "output", "none"] {
            activate(&mut app);
            let event = completion(&events);
            match conflict {
                "inputs" => {
                    app.engine.write_state("total", json!(3)).unwrap();
                }
                "output" => {
                    app.engine
                        .write_state("summary", json!("temporary"))
                        .unwrap();
                    app.engine
                        .write_state("summary", json!("Last summary"))
                        .unwrap();
                }
                _ => {
                    assert!(app.navigate("missing-b3-document.json").is_err());
                }
            }
            let changed = app.finish_calculation(event);
            assert_eq!(changed, conflict == "none");
            assert_eq!(
                app.engine.state("summary"),
                Some(&json!(if changed { "ok" } else { "Last summary" }))
            );
        }
    }

    #[test]
    fn real_worker_faults_release_stores_and_allow_fresh_call_recovery() {
        for (body, expected) in [
            ("unreachable", "unreachable"),
            ("(loop br 0)", "fuel"),
            ("i32.const 512 memory.grow drop", "grow"),
            ("call $recurse", "stack"),
        ] {
            let (mut app, doc, module, loader_events) = configured();
            let source = component_source(
                "",
                &format!("local.get 0 i32.eqz if {body} end i32.const 0"),
            )
            .replace("(func $start", "(func $recurse call $recurse) (func $start");
            std::fs::write(&module.0, wat::parse_str(source).unwrap()).unwrap();
            open(&mut app, &doc, &loader_events);
            let events = real_worker(&mut app);
            app.engine.write_state("total", json!(0)).unwrap();
            activate(&mut app);
            let event = completion(&events);
            assert!(
                event.result.as_ref().unwrap_err().contains(expected),
                "{:?}",
                event.result
            );
            assert!(!app.finish_calculation(event));
            assert_eq!(app.engine.state("summary"), Some(&json!("Last summary")));
            app.engine.write_state("total", json!(2)).unwrap();
            activate(&mut app);
            assert!(app.finish_calculation(completion(&events)));
        }
    }

    #[test]
    fn expired_queued_work_and_close_cancel_before_start_without_late_writes() {
        let (mut app, doc, _module, loader_events) = configured();
        open(&mut app, &doc, &loader_events);
        let events = real_worker(&mut app);
        let module = app.ex1.as_ref().unwrap().snapshot.clone().unwrap();
        app.engine
            .click(app.engine.find("calculate").unwrap())
            .unwrap();
        let request = app.engine.take_calculation_request().unwrap();
        app.calculation_worker
            .as_mut()
            .unwrap()
            .submit_with_timeout(request, module, Duration::ZERO)
            .unwrap();
        let event = completion(&events);
        assert!(event.result.as_ref().unwrap_err().contains("deadline"));
        assert!(!app.finish_calculation(event));
        assert_eq!(app.engine.state("summary"), Some(&json!("Last summary")));
        activate(&mut app);
        assert!(app.finish_calculation(completion(&events)));
        activate(&mut app);
        let completed = completion(&events);
        let other = DocumentFile::new(&serde_json::from_str(crate::DEMO).unwrap());
        app.open_document(Some(crate::Source::File(other.0.clone())), "away")
            .unwrap();
        assert!(!app.finish_calculation(completed));
        app.invalidate_session();
        assert!(app.ex1.is_none());
    }

    #[test]
    fn close_returns_while_worker_is_gated_and_cancels_before_guest_initialization() {
        let (mut app, doc, _module, loader_events) = configured();
        open(&mut app, &doc, &loader_events);
        let (sender, events) = mpsc::channel();
        let (started, starts) = mpsc::channel();
        let (release, gate) = mpsc::sync_channel(0);
        app.calculation_worker = Some(
            CalculationWorker::spawn_with(
                move |event| sender.send(event).is_ok(),
                move |module, inputs, control| {
                    started.send(()).unwrap();
                    gate.recv_timeout(Duration::from_secs(5)).unwrap();
                    module
                        .run_interruptible(inputs[0], inputs[1], control)
                        .map(|result| result.value)
                        .map_err(|error| format!("{error:#}"))
                },
            )
            .unwrap(),
        );
        activate(&mut app);
        starts.recv_timeout(Duration::from_secs(5)).unwrap();
        app.invalidate_session(); // returns before the gate releases execution
        assert!(app.calculation_worker.as_ref().unwrap().is_busy());
        release.send(()).unwrap();
        let event = completion(&events);
        assert!(event.result.as_ref().unwrap_err().contains("cancelled"));
        assert!(!app.finish_calculation(event));
        assert_eq!(app.engine.state("summary"), Some(&json!("Last summary")));
        assert!(!app.calculation_worker.as_ref().unwrap().is_busy());
    }
}
