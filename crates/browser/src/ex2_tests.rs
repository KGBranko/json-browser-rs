//! EX2c source/worker/presentation regression tests.
use super::*;
use crate::{ex2::PreflightEvent, reload_tests::DocumentFile};
use serde_json::{Value, json};
use std::{
    sync::{Arc, mpsc},
    time::Duration,
};

pub(super) fn document() -> Value {
    serde_json::from_str(include_str!("../../../examples/task-status-ex2.json")).unwrap()
}
pub(super) fn component(code: &str) -> DocumentFile {
    let bytes = wat::parse_str(component_source(code, DESCRIPTION)).unwrap();
    let file = DocumentFile::new(&json!(null));
    std::fs::write(&file.0, bytes).unwrap();
    file
}
pub(super) const DESCRIPTION: &str = r#"{"type":"container","children":[{"type":"text","id":"status","text":["if",{"state":"completed"},"Done",{"state":"label"}]},{"type":"button","id":"toggle","bindings":{"enabled":["if",["eq",{"state":"label"},""],false,true]},"text":["if",{"state":"completed"},"Reopen task","Complete task"],"onClick":{"action":"ex2emit","event":"toggle-completed"}}]}"#;
pub(super) fn component_source(code: &str, payload: &str) -> String {
    let encode = |b: &[u8]| b.iter().map(|b| format!("\\{b:02x}")).collect::<String>();
    let header = encode(&[16_u32.to_le_bytes(), (payload.len() as u32).to_le_bytes()].concat());
    let payload = encode(payload.as_bytes());
    format!(
        r#"(component
      (core module $m (memory (export "memory") 1)
        (data (i32.const 0) "{header}") (data (i32.const 16) "{payload}")
        (func (export "describe") (result i32) i32.const 0)
        (func (export "request") (param i32) (result i32) {code}))
      (core instance $i (instantiate $m))
      (alias core export $i "memory" (core memory $memory))
      (alias core export $i "describe" (core func $describe))
      (alias core export $i "request" (core func $request))
      (func $d (result string) (canon lift (core func $describe) (memory $memory)))
      (func $r (param "completed" bool) (result bool) (canon lift (core func $request)))
      (instance $composition (export "describe" (func $d)) (export "request-completion" (func $r)))
      (export "json-browser:ex2/composition@0.2.0" (instance $composition)))"#
    )
}
pub(super) fn configured() -> (App, DocumentFile, DocumentFile, mpsc::Receiver<AppEvent>) {
    configured_with("local.get 0 i32.eqz")
}
fn configured_with(code: &str) -> (App, DocumentFile, DocumentFile, mpsc::Receiver<AppEvent>) {
    let doc = DocumentFile::new(&document());
    let module = component(code);
    let mut app = reload_tests::app(None);
    let (_, grant) = ex2::launch(vec![
        "--ex2-local".into(),
        doc.0.clone().into_os_string(),
        module.0.clone().into_os_string(),
        "component-slot".into(),
        "taskLabel".into(),
        "taskDone".into(),
    ])
    .unwrap();
    app.ex2 = grant;
    let (sender, receiver) = mpsc::channel();
    let worker_sender = sender.clone();
    app.loader = Some(DocumentLoader::spawn(move |e| sender.send(e).is_ok()).unwrap());
    app.component_worker =
        Some(ex2_worker::ComponentWorker::spawn(move |e| worker_sender.send(e).is_ok()).unwrap());
    open(&mut app, &doc, &receiver);
    (app, doc, module, receiver)
}
pub(super) fn preflight(receiver: &mpsc::Receiver<AppEvent>) -> PreflightEvent {
    match receiver.recv_timeout(Duration::from_secs(15)).unwrap() {
        AppEvent::ComponentPreflight(e) => *e,
        _ => panic!("expected component preflight"),
    }
}
pub(super) fn open(app: &mut App, doc: &DocumentFile, receiver: &mpsc::Receiver<AppEvent>) {
    app.open_document(Some(Source::File(doc.0.clone())), "test")
        .unwrap();
    assert!(app.finish_component_preflight(preflight(receiver)));
}
pub(super) fn completion(receiver: &mpsc::Receiver<AppEvent>) -> ex2_worker::ComponentEvent {
    match receiver.recv_timeout(Duration::from_secs(5)).unwrap() {
        AppEvent::Component(e) => e,
        _ => panic!("expected component completion"),
    }
}
pub(super) fn activate(app: &mut App) {
    app.engine
        .click(app.engine.find("ex2/status/toggle").unwrap())
        .unwrap();
    app.handle_document_actions();
}

#[test]
fn explicit_local_configuration_does_not_authorize_remote_or_other_sources() {
    for (doc, module) in [
        ("https://example.com/app.json", "guest.wasm"),
        ("examples/hello.json", "https://example.com/guest.wasm"),
        ("//server/app.json", "guest.wasm"),
        ("examples/hello.json", "//server/guest.wasm"),
    ] {
        assert!(
            ex2::launch(vec![
                "--ex2-local".into(),
                doc.into(),
                module.into(),
                "slot".into(),
                "label".into(),
                "done".into()
            ])
            .is_err()
        );
    }
    let (mut app, doc, _module, _receiver) = configured();
    let source = Source::File(doc.0.clone());
    let hello = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/hello.json");
    app.open_document(Some(Source::File(hello)), "other")
        .unwrap();
    assert!(app.ex2.is_none());
    app.open_document(Some(source), "back").unwrap();
    assert!(app.engine.find("component-slot").is_some());
    assert!(app.engine.find("ex2/status").is_none());
    assert!(app.ex2.is_none());
}

#[test]
fn failed_candidates_preserve_grant_event_and_ids_reload_retains_snapshot_and_rejects_stale_preflight()
 {
    let (mut app, doc, module, receiver) = configured();
    let snapshot = app.ex2.as_ref().unwrap().snapshot.clone().unwrap();
    let instance = app.ex2.as_ref().unwrap().instance.clone().unwrap();
    let generation = app.document_generation;
    let ids = app.view.order.clone();
    app.engine
        .click(app.engine.find("ex2/status/toggle").unwrap())
        .unwrap();
    let request = app.engine.take_component_event().unwrap();
    doc.write("{broken");
    app.reload().unwrap();
    assert!(!app.finish_component_preflight(preflight(&receiver)));
    assert_eq!(app.document_generation, generation);
    assert_eq!(app.view.order, ids);
    assert_eq!(app.ex2.as_ref().unwrap().instance.as_ref(), Some(&instance));
    app.engine
        .complete_component_event(&request.identity, Ok(true))
        .unwrap();
    doc.write(&document().to_string());
    std::fs::write(&module.0, b"replaced bytes").unwrap();
    app.reload().unwrap();
    let stale = preflight(&receiver);
    app.reload().unwrap();
    assert!(!app.finish_component_preflight(stale));
    assert!(app.finish_component_preflight(preflight(&receiver)));
    assert!(Arc::ptr_eq(
        &snapshot,
        app.ex2.as_ref().unwrap().snapshot.as_ref().unwrap()
    ));
    assert_ne!(app.ex2.as_ref().unwrap().instance.as_ref(), Some(&instance));
    assert!(
        app.engine
            .complete_component_event(&request.identity, Ok(true))
            .is_err()
    );
    assert_eq!(app.engine.state("taskDone"), Some(&json!(false)));
}

#[test]
fn candidate_parent_and_property_failures_are_atomic_and_worker_recovers_after_real_guest_failure()
{
    let (mut app, doc, _module, receiver) =
        configured_with("local.get 0 i32.eqz if unreachable end i32.const 0");
    let ids = app.view.order.clone();
    for (key, value) in [("taskLabel", json!(false)), ("taskDone", json!("wrong"))] {
        let mut bad = document();
        bad["state"][key] = value;
        doc.write(&bad.to_string());
        app.reload().unwrap();
        assert!(!app.finish_component_preflight(preflight(&receiver)));
        assert_eq!(app.view.order, ids);
    }
    let parent = app.ex2.as_ref().unwrap().parent.clone();
    app.ex2.as_mut().unwrap().parent = "missing".into();
    doc.write(&document().to_string());
    app.reload().unwrap();
    assert!(!app.finish_component_preflight(preflight(&receiver)));
    app.ex2.as_mut().unwrap().parent = parent;
    activate(&mut app);
    assert!(!app.finish_component(completion(&receiver)));
    assert_eq!(app.engine.state("taskDone"), Some(&json!(false)));
    app.engine.write_state("taskDone", json!(true)).unwrap();
    activate(&mut app);
    assert!(app.finish_component(completion(&receiver)));
    assert_eq!(app.engine.state("taskDone"), Some(&json!(false)));
}

impl App {
    pub(super) fn test_remove_focused_component(&mut self) -> bool {
        let button = self
            .engine
            .find("ex2/status/toggle")
            .expect("native component is mounted");
        assert_eq!(
            self.view.input.focused,
            Some(button),
            "focus the guest button before releasing stdin"
        );
        let instance = self.ex2.as_ref().unwrap().instance.clone().unwrap();
        self.engine.remove_component(&instance).unwrap();
        self.handle_component();
        self.prepare().unwrap();
        self.publish_accessibility();
        assert_eq!(self.view.input.focused, None);
        assert!(self.engine.find("ex2/status").is_none());
        #[cfg(feature = "ex4")]
        assert!(self.view.drawing.is_none());
        eprintln!(
            "TEST ONLY: focused component removed; focus cleared and native semantics republished"
        );
        true
    }
}

#[cfg(target_os = "windows")]
#[test]
#[ignore = "manual native check: Windows desktop, component file and stdin release required"]
fn native_focused_removal_acceptance() -> Result<(), Box<dyn Error>> {
    use winit::platform::windows::EventLoopBuilderExtWindows;
    let custom_module = if cfg!(feature = "ex4") {
        std::env::var_os("JSON_BROWSER_EX4_TEST_COMPONENT")
    } else {
        None
    };
    let ex4 = custom_module.is_some();
    let module = custom_module
        .or_else(|| std::env::var_os("JSON_BROWSER_EX2_TEST_COMPONENT"))
        .ok_or("set JSON_BROWSER_EX2_TEST_COMPONENT or JSON_BROWSER_EX4_TEST_COMPONENT")?;
    let document = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(if ex4 {
        "../../examples/task-status-ex4.json"
    } else {
        "../../examples/task-status-ex2.json"
    });
    let (_, grant) = ex2::launch(vec![
        if ex4 { "--ex4-local" } else { "--ex2-local" }.into(),
        document.into_os_string(),
        module,
        "component-slot".into(),
        "taskLabel".into(),
        "taskDone".into(),
    ])?;
    let source = grant.as_ref().unwrap().source.clone();
    let event_loop = EventLoop::<AppEvent>::with_user_event()
        .with_any_thread(true)
        .build()?;
    let mut app = reload_tests::app(None);
    app.ex2 = grant;
    app.loader = Some(DocumentLoader::new(event_loop.create_proxy())?);
    app.component_worker = Some(ex2_worker::ComponentWorker::new(event_loop.create_proxy())?);
    app.accessibility.proxy = Some(event_loop.create_proxy());
    app.open_document(Some(source), "native removal fixture")?;
    let proxy = event_loop.create_proxy();
    std::thread::spawn(move || {
        eprintln!(
            "TEST ONLY: focus the native guest button, then send Enter to stdin to remove its subtree without moving focus"
        );
        let mut line = String::new();
        if std::io::stdin().read_line(&mut line).is_ok_and(|n| n > 0) {
            let _ = proxy.send_event(AppEvent::RemoveFocusedComponent);
        }
    });
    event_loop.run_app(&mut app)?;
    if let Some(error) = app.error {
        return Err(error.into());
    }
    Ok(())
}
