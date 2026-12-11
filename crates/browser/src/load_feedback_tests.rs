use super::*;
use crate::{
    NavigationKind, PendingLoad,
    accessibility::{Part, Sources, Target},
    clipboard::{Clipboard, TestClipboard},
    loader::LoadEvent,
    reload_tests::{self, DocumentFile},
};
use serde_json::json;

fn app() -> App {
    let file = DocumentFile::new(
        &serde_json::from_str(include_str!("../../../examples/inputs.json")).unwrap(),
    );
    let mut app = reload_tests::app(Some(file.0.clone()));
    app.sync_views(720.0, 420.0).unwrap();
    app
}

fn pending(app: &mut App, id: u64, source: Source) {
    app.load_id = id;
    app.document_loading(&source.label());
    app.pending_load = Some(PendingLoad {
        id,
        source,
        kind: NavigationKind::Push,
    });
}

#[test]
fn error_copy_dismiss_preserve_application_edits_identity_focus_and_work() {
    let mut app = app();
    let bad = DocumentFile::new(
        &json!({"version":1,"title":"Bad","root":{"type":"text","text":"unused","unknown":true}}),
    );
    let field = app.engine.find("name").unwrap();
    app.engine.edit_text(field, "Grace".into()).unwrap();
    app.sync_views(720.0, 420.0).unwrap();
    app.view.set_focus(&app.engine, Some(field), true);
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    let metrics = format!("{:?}", app.engine.metrics());
    let view_metrics = app.view.metrics;
    let source = app.source.clone();
    let history = app.history.entries.clone();
    let error = app.navigate(bad.0.to_str().unwrap()).unwrap_err();
    app.report_load_error("navigate", &error);
    app.sync_views(720.0, 420.0).unwrap();
    assert_eq!(app.view.input.focused, Some(field));
    assert!(!app.bar_focus);
    assert_eq!(app.view.metrics, view_metrics);
    assert_eq!(app.engine.state("name"), Some(&json!("Grace")));
    let details = app.bar.feedback.details(app.source.as_ref()).unwrap();
    assert!(details.contains("Live source:"));
    assert!(details.contains(bad.0.to_str().unwrap()));
    assert!(details.contains("unknown"));
    app.clipboard = Clipboard::Test(TestClipboard::default());
    app.bar
        .engine
        .write_state("command", json!("copy-load-details"))
        .unwrap();
    app.handle_bar_command();
    let Clipboard::Test(clipboard) = &app.clipboard else {
        panic!("test clipboard");
    };
    assert_eq!(clipboard.writes, 1);
    assert_eq!(clipboard.reads, 0);
    assert_eq!(clipboard.text, details);
    app.dismiss_load_feedback();
    app.sync_views(720.0, 420.0).unwrap();
    assert!(
        !app.bar
            .engine
            .is_visible(app.bar.engine.find("load-feedback").unwrap())
    );
    assert_eq!(app.view.input.focused, Some(field));
    assert_eq!(app.source, source);
    assert_eq!(app.history.entries, history);
    assert_eq!(format!("{:?}", app.engine.metrics()), metrics);
    assert_eq!(
        app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        ids
    );
}

#[test]
fn loading_error_recovery_and_rejected_source_own_their_status_over_stale_results() {
    let mut app = app();
    let first = Source::https("https://first.example/app.json").unwrap();
    pending(&mut app, 1, first);
    assert!(app.bar.feedback.current.as_ref().unwrap().error.is_none());
    let error = app
        .open_argument(
            std::ffi::OsStr::new("https://127.0.0.1/rejected.json"),
            "address",
        )
        .unwrap_err();
    app.report_load_error("address", error);
    let rejected = app.bar.feedback.details(app.source.as_ref()).unwrap();
    assert!(rejected.contains("127.0.0.1"));
    assert!(!app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 1,
        result: Err("obsolete failure".into())
    }));
    assert!(!app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 1,
        result: Ok(json_browser_protocol::parse(crate::DEMO, "obsolete success").unwrap())
    }));
    assert_eq!(
        app.bar.feedback.details(app.source.as_ref()).unwrap(),
        rejected
    );
    let next = Source::https("https://next.example/app.json").unwrap();
    pending(&mut app, 3, next.clone());
    assert!(app.bar.feedback.details(app.source.as_ref()).is_none());
    app.dismiss_load_feedback();
    assert!(
        app.pending_load.is_some(),
        "dismiss does not cancel the request"
    );
    assert!(!app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 3,
        result: Err("controlled HTTP failure".into())
    }));
    assert!(
        app.bar
            .feedback
            .details(app.source.as_ref())
            .unwrap()
            .contains("controlled HTTP failure")
    );
    pending(&mut app, 4, next.clone());
    assert!(app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 4,
        result: Ok(json_browser_protocol::parse(crate::DEMO, "recovery").unwrap())
    }));
    assert!(app.bar.feedback.current.is_none());
    assert!(app.load_status.is_none());
    assert_eq!(app.source, Some(next));
    assert!(!app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 3,
        result: Err("late error after recovery".into())
    }));
    assert!(app.bar.feedback.current.is_none());
}

#[test]
fn bounded_unicode_details_keep_path_and_reason_and_leave_room_for_the_document() {
    let mut app = app();
    let attempted = format!("C:/{}file.json", "資料/".repeat(2000));
    let error = format!("root.children[0]: {}invalid property", "問題".repeat(10000));
    app.document_error(&attempted, &error);
    let copied = app.bar.feedback.details(app.source.as_ref()).unwrap();
    assert!(copied.len() <= COPY_LIMIT);
    assert!(copied.contains("root.children[0]"));
    assert!(copied.ends_with("invalid property"));
    for width in [240.0, 320.0, 720.0] {
        app.sync_views(width, 420.0).unwrap();
        assert!(
            app.view.viewport_rect().height() >= 100.0,
            "status consumes too much height at {width}"
        );
        for name in ["copy-load-details", "dismiss-load-feedback"] {
            let bounds = app.bar.view.rects[&app.bar.engine.find(name).unwrap()];
            assert!(bounds.x0 >= 0.0 && bounds.x1 <= f64::from(width) + 0.01);
            assert!(bounds.y1 <= app.view.origin_y);
        }
    }
}

#[test]
fn status_is_polite_accessible_and_explicit_dismiss_returns_from_hidden_controls() {
    let mut app = app();
    let field = app.engine.find("name").unwrap();
    app.view.set_focus(&app.engine, Some(field), true);
    app.document_error("missing.json", &"root.children[0]: missing text");
    app.sync_views(720.0, 420.0).unwrap();
    let update = app.accessibility.tree.update(Sources {
        bar: (&app.bar.engine, &app.bar.view),
        document: (&app.engine, &app.view),
        generation: app.document_generation,
        bar_focus: false,
        scale: 1.0,
    });
    let status = app
        .accessibility
        .tree
        .nodes
        .values()
        .find(|n| n.role() == accesskit::Role::Status)
        .unwrap();
    assert_eq!(status.live(), Some(accesskit::Live::Polite));
    assert!(status.label().unwrap().contains("root.children[0]"));
    let focused = app.accessibility.tree.ids[&Target {
        bar: false,
        generation: app.document_generation,
        runtime: field,
        part: Part::Control,
    }];
    assert_eq!(update.focus, focused);
    let copy = app.bar.engine.find("copy-load-details").unwrap();
    let target = app.accessibility.tree.ids[&Target {
        bar: true,
        generation: 0,
        runtime: copy,
        part: Part::Control,
    }];
    assert!(app.accessibility.tree.nodes[&target].supports_action(accesskit::Action::Click));
    app.bar_focus = true;
    app.bar.view.set_focus(
        &app.bar.engine,
        app.bar.engine.find("dismiss-load-feedback"),
        true,
    );
    app.dismiss_load_feedback();
    app.sync_views(720.0, 420.0).unwrap();
    assert_eq!(app.bar.view.input.focused, app.bar.engine.find("address"));
    app.accessibility.tree.update(Sources {
        bar: (&app.bar.engine, &app.bar.view),
        document: (&app.engine, &app.view),
        generation: app.document_generation,
        bar_focus: true,
        scale: 1.0,
    });
    assert!(
        !app.accessibility
            .tree
            .nodes
            .values()
            .any(|n| n.role() == accesskit::Role::Status)
    );
    assert!(app.accessibility.tree.target(target).is_none());
}

#[test]
fn unrelated_diagnostics_do_not_enter_document_feedback_and_copy_failure_preserves_details() {
    let mut app = app();
    app.report_load_error("EX1 preflight", "module failure");
    assert!(app.bar.feedback.current.is_none());
    app.document_error("missing.json", &"missing document");
    let details = app.bar.feedback.details(app.source.as_ref());
    app.clipboard = Clipboard::Test(TestClipboard {
        fail_write: true,
        ..Default::default()
    });
    app.copy_load_details();
    assert!(app.clipboard_status.is_some());
    assert_eq!(app.bar.feedback.details(app.source.as_ref()), details);
}
