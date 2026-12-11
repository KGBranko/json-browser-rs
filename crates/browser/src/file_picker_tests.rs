use super::*;
use crate::reload_tests::{self, DocumentFile};
use serde_json::json;
use winit::event::ElementState;
use winit::keyboard::NamedKey;

fn document(title: &str) -> serde_json::Value {
    json!({"version":1,"title":title,"state":{"count":0},"root":{"type":"container","children":[{"id":"button","type":"button","text":"Add","onClick":{"action":"add","path":"count","value":1}},{"type":"text","text":"Long content ".repeat(200)}]}})
}

fn begin(app: &mut App) -> u64 {
    app.bar
        .picker
        .begin(app.load_id, app.document_generation)
        .unwrap()
        .unwrap()
}

#[test]
fn cancellation_and_rejection_preserve_live_edits_identity_scroll_source_and_history() {
    let first = DocumentFile::new(&document("Original"));
    let bad = DocumentFile::new(&document("Invalid"));
    bad.write("{broken");
    let mut app = reload_tests::app(Some(first.0.clone()));
    app.sync_views(400.0, 240.0).unwrap();
    app.engine.write_state("count", json!(7)).unwrap();
    app.view.scroll_by(100.0);
    app.bar
        .engine
        .write_state("address", json!("unsent address edit"))
        .unwrap();
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    let metrics = format!("{:?}", app.engine.metrics());
    let offset = app.view.scroll_y();
    let source = app.source.clone();
    let history = app.history.entries.clone();
    let id = begin(&mut app);
    assert!(!app.finish_file_selection(Selection { id, path: None }));
    assert_eq!(
        app.bar.engine.state("address"),
        Some(&json!("unsent address edit"))
    );
    let id = begin(&mut app);
    assert!(app.finish_file_selection(Selection {
        id,
        path: Some(bad.0.clone())
    }));
    assert!(app.load_status.as_ref().unwrap().contains("Load failed"));
    assert_eq!(app.engine.state("count"), Some(&json!(7)));
    assert_eq!(
        app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        ids
    );
    assert_eq!(format!("{:?}", app.engine.metrics()), metrics);
    assert_eq!(app.view.scroll_y(), offset);
    assert_eq!(app.source, source);
    assert_eq!(app.history.entries, history);
    assert_eq!(app.history.position, 0);
}

#[test]
fn unicode_space_selection_commits_once_and_back_uses_existing_navigation() {
    let first = DocumentFile::new(&document("Original"));
    let source = DocumentFile::new(&document("Selected"));
    let selected = DocumentFile(source.0.with_file_name(format!(
        "{} café space.json",
        source.0.file_stem().unwrap().to_str().unwrap()
    )));
    std::fs::copy(&source.0, &selected.0).unwrap();
    let mut app = reload_tests::app(Some(first.0.clone()));
    app.sync_views(400.0, 240.0).unwrap();
    let bar_ids: Vec<_> = app.bar.engine.nodes().map(|(id, _)| id).collect();
    let id = begin(&mut app);
    assert!(app.finish_file_selection(Selection {
        id,
        path: Some(selected.0.clone())
    }));
    assert_eq!(app.engine.title, "Selected");
    assert_eq!(app.source, Some(Source::File(selected.0.clone())));
    assert_eq!(app.history.entries.len(), 2);
    assert_eq!(app.history.position, 1);
    assert!(!app.finish_file_selection(Selection {
        id,
        path: Some(selected.0.clone())
    }));
    assert_eq!(app.history.entries.len(), 2);
    app.history_step(true).unwrap();
    assert_eq!(app.engine.title, "Original");
    assert_eq!(app.history.position, 0);
    assert_eq!(
        app.bar.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        bar_ids
    );
}

#[test]
fn newer_load_committed_generation_wrong_dialog_and_shutdown_reject_late_selection() {
    let file = DocumentFile::new(&document("Candidate"));
    let mut app = reload_tests::app(None);
    let initial = app.source.clone();
    let id = begin(&mut app);
    assert!(
        app.bar
            .picker
            .begin(app.load_id, app.document_generation)
            .unwrap()
            .is_none()
    );
    assert!(!app.finish_file_selection(Selection {
        id: id + 1,
        path: Some(file.0.clone())
    }));
    assert!(app.bar.picker.pending.is_some());
    // Even a failed newer load supersedes the older dialog result.
    let invalid = DocumentFile::new(&document("Invalid"));
    invalid.write("{broken");
    assert!(app.navigate(invalid.0.to_str().unwrap()).is_err());
    assert!(!app.finish_file_selection(Selection {
        id,
        path: Some(file.0.clone())
    }));
    assert_eq!(app.source, initial);
    let id = begin(&mut app);
    // An already pending load may commit while the dialog is open.
    app.commit_document(
        reload_tests::app(None).engine,
        None,
        "pending load",
        crate::NavigationKind::Reload,
    )
    .unwrap();
    assert!(!app.finish_file_selection(Selection {
        id,
        path: Some(file.0.clone())
    }));
    let id = begin(&mut app);
    app.invalidate_session();
    assert!(!app.finish_file_selection(Selection {
        id,
        path: Some(file.0.clone())
    }));
    assert_eq!(app.source, initial);
}

#[test]
fn local_picker_gesture_is_allowed_from_https_without_granting_document_navigation() {
    let file = DocumentFile::new(&document("Local selection"));
    let mut app = reload_tests::app(None);
    app.source = Some(Source::https("https://example.com/app.json").unwrap());
    assert!(app.navigate(file.0.to_str().unwrap()).is_err());
    let id = begin(&mut app);
    assert!(app.finish_file_selection(Selection {
        id,
        path: Some(file.0.clone())
    }));
    assert_eq!(app.engine.title, "Local selection");
    assert_eq!(app.source, Some(Source::File(file.0.clone())));
    let forbidden = json!({"version":1,"title":"No picker action","root":{"type":"button","text":"Open","onClick":{"action":"openfile"}}});
    assert!(json_browser_protocol::parse(&forbidden.to_string(), "document action").is_err());
}

#[test]
fn open_shortcut_is_browser_owned_ignores_repeats_releases_and_duplicate_dialogs() {
    for modifiers in [ModifiersState::CONTROL, ModifiersState::SUPER] {
        assert!(is_open_shortcut(&Key::Character("O".into()), modifiers));
    }
    for modifiers in [
        ModifiersState::empty(),
        ModifiersState::CONTROL | ModifiersState::ALT,
        ModifiersState::CONTROL | ModifiersState::SHIFT,
    ] {
        assert!(!is_open_shortcut(&Key::Character("o".into()), modifiers));
    }
    assert!(!is_open_shortcut(
        &Key::Named(NamedKey::Enter),
        ModifiersState::CONTROL
    ));
    let mut app = reload_tests::app(None);
    let id = begin(&mut app);
    let metrics = format!("{:?}", app.engine.metrics());
    app.view.input.modifiers = ModifiersState::CONTROL;
    for (state, repeat) in [
        (ElementState::Pressed, false),
        (ElementState::Pressed, true),
        (ElementState::Released, false),
    ] {
        assert!(!app.keyboard_input(&Key::Character("o".into()), None, state, repeat));
    }
    assert_eq!(app.bar.picker.pending.unwrap().id, id);
    assert_eq!(format!("{:?}", app.engine.metrics()), metrics);
    app.sync_views(240.0, 420.0).unwrap();
    app.view.input.modifiers = ModifiersState::empty();
    assert!(app.keyboard_input(
        &Key::Named(NamedKey::Tab),
        None,
        ElementState::Pressed,
        false
    ));
    assert!(app.bar_focus);
    assert_eq!(app.bar.view.input.focused, app.bar.engine.find("open"));
    let open = app.bar.engine.find("open").unwrap();
    assert!(app.bar.view.rects[&open].x1 <= 240.0);
}
