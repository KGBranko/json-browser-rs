use super::*;
use crate::{
    ex1::{LocalGrant, PreflightEvent, preflight},
    reload_tests::DocumentFile,
};
use json_browser_engine::CalculationRequest;
use serde_json::json;
use std::{
    sync::{Arc, mpsc},
    time::Duration,
};

#[test]
fn diagnostics_preserve_unicode_strip_controls_and_stop_formatting_at_the_limit() {
    use std::{cell::Cell, fmt};
    struct LargeError<'a>(&'a Cell<usize>);
    impl fmt::Display for LargeError<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            for _ in 0..100_000 {
                self.0.set(self.0.get() + 1);
                f.write_str("é\n\t\u{1b}")?;
            }
            Ok(())
        }
    }
    let chunks = Cell::new(0);
    let message = ex1::diagnostic(LargeError(&chunks), 2048);
    assert_eq!(message.chars().count(), 2048);
    assert!(message.starts_with("é   é   "));
    assert!(message.chars().all(|ch| !ch.is_control()));
    assert_eq!(chunks.get(), 513); // Stops the producer, not just the final string.
    let (mut app, _doc, _module, _events) = configured();
    app.report_calculation_action_error(&format!("ex1calculate: {message}"));
    assert_eq!(
        app.calculation_status.as_ref().unwrap().chars().count(),
        240
    );
}

pub(super) fn document() -> serde_json::Value {
    json!({"version":1,"title":"Authorized EX1","state":{"total":2,"completed":1,"summary":"Last summary","edit":""},"root":{"type":"container","children":[
        {"id":"calculate","type":"button","text":"Calculate","onClick":{"action":"ex1calculate","module":"task-summary","inputs":[{"state":"total"},{"state":"completed"}],"output":"summary"}},
        {"id":"summary","type":"text","text":{"state":"summary"}},
        {"id":"editor","type":"input","value":{"state":"edit"}}
    ]}})
}

pub(super) fn component(start: &str) -> Vec<u8> {
    wat::parse_str(component_source(start, "i32.const 0")).unwrap()
}

pub(super) fn component_source(start: &str, call: &str) -> String {
    // Tiny real component, with configurable initialization to prove preflight
    // does not instantiate it. Same WIT boundary as EX1a's independent guest.
    format!(
        r#"(component
      (core module $m
        (memory (export "memory") 1)
        (data (i32.const 0) "\00\00\00\00\10\00\00\00\02\00\00\00")
        (data (i32.const 16) "ok")
        (func $start {start}) (start $start)
        (func (export "summarize") (param i32 i32) (result i32) {call}))
      (core instance $i (instantiate $m))
      (alias core export $i "memory" (core memory $memory))
      (alias core export $i "summarize" (core func $run))
      (type $error (enum "invalid-counts"))
      (type $result (result string (error $error)))
      (type $signature (func (param "total" u32) (param "completed" u32) (result $result)))
      (func $summarize (type $signature) (canon lift (core func $run) (memory $memory)))
      (instance $calculation (export "calculation-error" (type $error)) (export "summarize" (func $summarize)))
      (export "json-browser:ex1/calculation@0.1.0" (instance $calculation)))"#
    )
}

pub(super) fn configured() -> (App, DocumentFile, DocumentFile, mpsc::Receiver<AppEvent>) {
    let doc = DocumentFile::new(&document());
    let module = DocumentFile::new(&json!(null));
    std::fs::write(&module.0, component("")).unwrap();
    let mut app = reload_tests::app(None);
    app.ex1 = Some(LocalGrant {
        source: Source::File(doc.0.clone()),
        module: "task-summary".into(),
        location: ex1::ModuleLocation::Component(module.0.clone()),
        snapshot: None,
    });
    let (sender, receiver) = mpsc::channel();
    app.loader = Some(DocumentLoader::spawn(move |event| sender.send(event).is_ok()).unwrap());
    (app, doc, module, receiver)
}

fn receive(receiver: &mpsc::Receiver<AppEvent>) -> PreflightEvent {
    match receiver
        .recv_timeout(Duration::from_secs(15))
        .expect("preflight event deadline")
    {
        AppEvent::Preflight(event) => *event,
        _ => {
            panic!("expected local preflight")
        }
    }
}

pub(super) fn open(app: &mut App, doc: &DocumentFile, receiver: &mpsc::Receiver<AppEvent>) {
    app.open_document(Some(Source::File(doc.0.clone())), "test")
        .unwrap();
    assert!(app.finish_preflight(receive(receiver)));
}

fn start(app: &mut App) -> CalculationRequest {
    app.engine
        .click(app.engine.find("calculate").unwrap())
        .unwrap();
    app.engine.take_calculation_request().unwrap()
}

#[test]
fn explicit_launch_configuration_rejects_remote_paths_and_invalid_identifiers() {
    let args = |items: &[&str]| items.iter().map(std::ffi::OsString::from).collect();
    for items in [
        vec!["--ex1-local"],
        vec![
            "--ex1-local",
            "https://example.com/app.json",
            "task-summary",
            "module.wasm",
        ],
        vec!["--ex1-local", "local.json", "../module", "module.wasm"],
        vec![
            "--ex1-local",
            "local.json",
            "task-summary",
            "https://example.com/module.wasm",
        ],
        vec![
            "--ex1-local",
            "local.json",
            "task-summary",
            "//server/module.wasm",
        ],
    ] {
        assert!(ex1::launch(args(&items)).is_err());
    }
    let (source, grant) = ex1::launch(args(&[
        "--ex1-local",
        "selected.json",
        "task-summary",
        "module.wasm",
    ]))
    .unwrap();
    let grant = grant.unwrap();
    assert_eq!(source, Some(grant.source));
    assert!(matches!(grant.location, ex1::ModuleLocation::Component(path) if path.is_absolute()));
    assert!(grant.snapshot.is_none());
    assert!(ex1::launch(args(&["ordinary.json"])).unwrap().1.is_none());
}

#[test]
fn real_background_preflight_and_reload_retain_snapshot_and_advance_only_committed_generation() {
    let (mut app, doc, module, receiver) = configured();
    let initial = app.document_generation;
    open(&mut app, &doc, &receiver);
    assert_eq!(app.document_generation, initial + 1);
    let snapshot = app.ex1.as_ref().unwrap().snapshot.clone().unwrap();
    assert_eq!(snapshot.byte_len(), component("").len());
    let old = start(&mut app);
    assert_eq!(
        old.identity.authority.document_generation,
        app.document_generation
    );
    // A replaced module file cannot replace authorized bytes during this session.
    std::fs::write(&module.0, b"invalid replacement").unwrap();
    app.reload().unwrap();
    assert_eq!(app.document_generation, initial + 1);
    assert!(app.finish_preflight(receive(&receiver)));
    assert_eq!(app.document_generation, initial + 2);
    assert!(Arc::ptr_eq(
        &snapshot,
        app.ex1.as_ref().unwrap().snapshot.as_ref().unwrap()
    ));
    assert!(
        app.engine
            .complete_calculation(&old.identity, Ok("old document".into()))
            .is_err()
    );
    let current = start(&mut app);
    assert_eq!(
        current.identity.authority.grant_id,
        old.identity.authority.grant_id
    );
    assert_eq!(
        current.identity.authority.module_snapshot_id,
        old.identity.authority.module_snapshot_id
    );
    assert_eq!(current.identity.authority.document_generation, initial + 2);
}

#[test]
fn failed_reload_preserves_grant_ids_edits_pending_calculation_and_queued_work() {
    let (mut app, doc, _module, receiver) = configured();
    open(&mut app, &doc, &receiver);
    let request = start(&mut app);
    app.engine.write_state("edit", json!("user edit")).unwrap();
    let nodes: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    let work = format!("{:?}", app.engine.pending_work());
    let generation = app.document_generation;
    let snapshot = app.ex1.as_ref().unwrap().snapshot.clone().unwrap();
    doc.write("{broken");
    app.reload().unwrap();
    assert!(!app.finish_preflight(receive(&receiver)));
    assert_eq!(app.document_generation, generation);
    assert_eq!(
        app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        nodes
    );
    assert_eq!(format!("{:?}", app.engine.pending_work()), work);
    assert!(Arc::ptr_eq(
        &snapshot,
        app.ex1.as_ref().unwrap().snapshot.as_ref().unwrap()
    ));
    app.engine
        .complete_calculation(&request.identity, Ok("still valid".into()))
        .unwrap();
    assert_eq!(app.engine.state("edit"), Some(&json!("user edit")));
}

#[test]
fn unauthorized_hidden_payload_and_https_candidates_preserve_live_grant() {
    let (mut app, doc, _module, receiver) = configured();
    open(&mut app, &doc, &receiver);
    let generation = app.document_generation;
    let request = start(&mut app);
    let mut bad = document();
    bad["root"]["children"][0]["onClick"]["module"] = json!("other");
    bad["root"]["children"][0]["bindings"] = json!({"visible":false});
    doc.write(&bad.to_string());
    app.reload().unwrap();
    assert!(!app.finish_preflight(receive(&receiver)));
    let payload = bad["root"].clone();
    bad["root"] = json!({"type":"button","text":"Append","onClick":{"action":"append","parent":"later","node":payload}});
    let unauthorized = DocumentFile::new(&bad);
    assert!(
        app.open_document(Some(Source::File(unauthorized.0.clone())), "unauthorized")
            .is_err()
    );
    app.pending_load = Some(PendingLoad {
        id: app.load_id,
        source: Source::https("https://example.com/app.json").unwrap(),
        kind: NavigationKind::Push,
    });
    assert!(!app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: app.load_id,
        result: Ok(json_browser_protocol::parse(&document().to_string(), "remote").unwrap())
    }));
    assert_eq!(app.document_generation, generation);
    assert!(app.ex1.is_some());
    app.engine
        .complete_calculation(&request.identity, Ok("preserved".into()))
        .unwrap();
}

#[test]
fn navigation_away_revokes_and_history_does_not_reauthorize_or_accept_old_preflight() {
    let (mut app, doc, _module, receiver) = configured();
    open(&mut app, &doc, &receiver);
    let request = start(&mut app);
    app.reload().unwrap();
    let obsolete = receive(&receiver);
    let other = DocumentFile::new(&serde_json::from_str(DEMO).unwrap());
    app.open_document(Some(Source::File(other.0.clone())), "away")
        .unwrap();
    assert!(app.ex1.is_none());
    let generation = app.document_generation;
    assert!(!app.finish_preflight(obsolete));
    assert_eq!(app.document_generation, generation);
    assert!(
        app.engine
            .complete_calculation(&request.identity, Ok("stale".into()))
            .is_err()
    );
    assert!(app.history_step(true).is_err());
    assert_eq!(app.source, Some(Source::File(other.0.clone())));
    assert!(app.ex1.is_none());
}

#[test]
fn out_of_order_preflight_and_close_cannot_commit() {
    let (mut app, doc, _module, receiver) = configured();
    open(&mut app, &doc, &receiver);
    app.reload().unwrap();
    let obsolete = receive(&receiver);
    app.reload().unwrap();
    let current = receive(&receiver);
    let generation = app.document_generation;
    assert!(!app.finish_preflight(obsolete));
    assert!(app.finish_preflight(current));
    assert_eq!(app.document_generation, generation + 1);
    let request = start(&mut app);
    app.reload().unwrap();
    let closed = receive(&receiver);
    app.invalidate_session();
    assert!(!app.finish_preflight(closed));
    assert!(app.ex1.is_none());
    assert!(
        app.engine
            .complete_calculation(&request.identity, Ok("closed".into()))
            .is_err()
    );
}

#[test]
fn module_preflight_rejects_bad_bytes_imports_and_contracts_without_guest_initialization() {
    let (app, doc, module, _receiver) = configured();
    let grant = app.ex1.as_ref().unwrap();
    for bytes in [
        b"not a component".to_vec(),
        wat::parse_str("(component)").unwrap(),
        wat::parse_str("(component (import \"host\" (func)))").unwrap(),
        component("").iter().copied().take(10).collect(),
        vec![0; 8 * 1024 * 1024 + 1],
    ] {
        std::fs::write(&module.0, bytes).unwrap();
        assert!(preflight(&grant.source, grant.request()).is_err());
    }
    std::fs::write(&module.0, component("unreachable")).unwrap();
    let candidate = preflight(&grant.source, grant.request()).unwrap();
    assert!(candidate.snapshot.run(2, 1).is_err()); // only this explicit call instantiates
    assert!(
        preflight(
            &Source::https("https://example.com/app.json").unwrap(),
            grant.request()
        )
        .is_err()
    );
    assert!(doc.0.exists());
}
