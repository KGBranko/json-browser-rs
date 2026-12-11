use super::*;
use crate::reload_tests::{DocumentFile, app, pixels};
use serde_json::{Value, json};

fn document(title: &str, destination: &str) -> Value {
    json!({"version":1,"title":title,"state":{"count":0,"name":"Initial"},"root":{"type":"container","layout":{"padding":20,"gap":12},"children":[{"id":"field","type":"input","value":{"state":"name"}},{"id":"navigate","type":"button","text":"Open page","onClick":{"action":"navigate","path":destination}},{"id":"increment","type":"button","text":"Add","onClick":{"action":"add","path":"count","value":1}},{"type":"text","text":{"state":"count"}}]}})
}
fn file_name(file: &DocumentFile) -> &str {
    file.0.file_name().unwrap().to_str().unwrap()
}
fn pointer_click(app: &mut App, id: json_browser_engine::NodeId) {
    let center = app.view.rects[&id].center();
    app.pointer.position = Some((center.x, center.y - app.view.scroll_y()));
    app.pointer.update_hit(&app.view, &app.engine, 1.0);
    app.mouse_input(ElementState::Pressed);
    assert!(app.mouse_input(ElementState::Released));
}

#[test]
fn pointer_and_keyboard_navigation_change_source_and_reload_the_destination() {
    let first = DocumentFile::new(&document("First", "unused.json"));
    let second = DocumentFile::new(&document("Second", file_name(&first)));
    first.write(&document("First", file_name(&second)).to_string());
    let mut app = app(Some(first.0.clone()));
    app.engine.write_state("count", json!(4)).unwrap();
    app.view.sync(&mut app.engine, 320.0, 160.0).unwrap();
    app.view.scroll_by(10_000.0);
    let before = pixels(&mut app);
    let button = app.engine.find("navigate").unwrap();
    app.view.reveal_control(button);
    pointer_click(&mut app, button);
    assert_eq!(app.engine.title, "Second");
    assert_eq!(app.source, Some(Source::File(second.0.clone())));
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
    assert_eq!(app.view.scroll_y(), 0.0);
    assert!(app.view.input.focused.is_none() && app.view.input.held.is_none());
    assert!(app.pointer.pressed.is_none());
    assert_ne!(before, pixels(&mut app));
    let mut updated = document("Second updated", file_name(&first));
    updated["state"]["count"] = json!(8);
    second.write(&updated.to_string());
    app.keyboard_input(
        &Key::Named(NamedKey::F5),
        None,
        ElementState::Pressed,
        false,
    );
    assert_eq!(app.engine.title, "Second updated");
    assert_eq!(app.engine.state("count"), Some(&json!(8)));
    assert_eq!(app.source, Some(Source::File(second.0.clone())));
    let back = app.engine.find("navigate").unwrap();
    app.view.set_focus(&app.engine, Some(back), true);
    assert!(app.keyboard_input(
        &Key::Named(NamedKey::Enter),
        None,
        ElementState::Pressed,
        false
    ));
    assert!(app.keyboard_input(
        &Key::Named(NamedKey::Enter),
        None,
        ElementState::Released,
        false
    ));
    assert_eq!(app.engine.title, "First");
    assert_eq!(app.source, Some(Source::File(first.0.clone())));
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
    assert!(app.view.input.focused.is_none());
    assert!(!app.keyboard_input(
        &Key::Named(NamedKey::Enter),
        None,
        ElementState::Released,
        false
    ));
    assert!(!app.mouse_input(ElementState::Released));
    assert_eq!(app.engine.title, "First");
}

#[test]
fn document_link_ctrl_click_resolves_against_https_and_rejects_local_paths() {
    let remote = Source::https("https://example.com/docs/index.json").unwrap();
    let doc = json!({"version":1,"title":"Links","root":{"type":"container","children":[
        {"type":"link","id":"relative","text":"Next","href":"next.json"},
        {"type":"link","id":"local","text":"Local","href":"C:\\private.json"}
    ]}});
    let mut app = app(None);
    app.commit_document(
        Engine::new(json_browser_protocol::parse(&doc.to_string(), "links").unwrap()).unwrap(),
        Some(remote.clone()),
        "test",
        NavigationKind::Push,
    )
    .unwrap();
    app.view.sync(&mut app.engine, 320.0, 250.0).unwrap();
    app.view.input.modifiers = ModifiersState::CONTROL;
    let link = app.engine.find("relative").unwrap();
    pointer_click(&mut app, link);
    let Some(tabs::Command::OpenLink(source)) = app.tab_command.take() else {
        panic!("expected a new tab")
    };
    assert_eq!(
        source,
        Source::https("https://example.com/docs/next.json").unwrap()
    );
    let blocked = app.engine.find("local").unwrap();
    pointer_click(&mut app, blocked);
    assert!(app.tab_command.is_none());
    assert_eq!(app.source, Some(remote));
    assert_eq!(app.bar.engine.state("feedbackError"), Some(&json!(true)));
}

#[test]
fn failed_navigation_preserves_source_live_document_pending_work_and_reload_target() {
    let first = DocumentFile::new(&document("First", "unused.json"));
    let bad = DocumentFile::new(
        &json!({"version":999,"title":"Bad","root":{"type":"text","text":"invalid"}}),
    );
    first.write(&document("First", file_name(&bad)).to_string());
    let mut app = app(Some(first.0.clone()));
    let field = app.engine.find("field").unwrap();
    app.engine.edit_text(field, "Unsaved".into()).unwrap();
    app.view.sync(&mut app.engine, 320.0, 160.0).unwrap();
    app.view.set_focus(&app.engine, Some(field), true);
    app.view.scroll_by(1000.0);
    let before = pixels(&mut app);
    app.engine.write_state("count", json!(5)).unwrap();
    let nodes: Vec<_> = app
        .engine
        .nodes()
        .map(|(id, node)| (id, node.text.as_ref().map(|text| text.as_ptr())))
        .collect();
    let rects = app.view.rects.clone();
    let scroll = app.view.scroll_y();
    let metrics = app.view.metrics;
    let dirty = format!("{:?}", app.engine.pending_work());
    for destination in [
        file_name(&bad),
        "missing-navigation.json",
        "https://example.com/doc.json",
        "//server/doc.json",
    ] {
        assert!(app.navigate(destination).is_err());
        assert_eq!(app.source, Some(Source::File(first.0.clone())));
        assert_eq!(app.engine.title, "First");
        assert_eq!(app.engine.state("name"), Some(&json!("Unsaved")));
        assert_eq!(app.view.input.focused, Some(field));
        assert_eq!(app.view.rects, rects);
        assert_eq!(app.view.scroll_y(), scroll);
        assert_eq!(app.view.metrics, metrics);
        assert_eq!(
            app.engine
                .nodes()
                .map(|(id, node)| (id, node.text.as_ref().map(|text| text.as_ptr())))
                .collect::<Vec<_>>(),
            nodes
        );
        assert_eq!(format!("{:?}", app.engine.pending_work()), dirty);
        assert_eq!(before, pixels(&mut app));
        assert!(app.error.is_none());
    }
    // Actual failed activations clear their feedback and consume their host request.
    let button = app.engine.find("navigate").unwrap();
    app.view.sync(&mut app.engine, 320.0, 160.0).unwrap();
    app.view.reveal_control(button);
    pointer_click(&mut app, button);
    assert_eq!(app.engine.title, "First");
    assert!(app.pointer.pressed.is_none());
    assert!(app.engine.take_navigation_request().is_none());
    app.view.set_focus(&app.engine, Some(button), true);
    app.keyboard_input(
        &Key::Named(NamedKey::Space),
        None,
        ElementState::Pressed,
        false,
    );
    assert!(app.keyboard_input(
        &Key::Named(NamedKey::Space),
        None,
        ElementState::Released,
        false
    ));
    assert!(app.view.input.held.is_none());
    assert_eq!(app.source, Some(Source::File(first.0.clone())));
    bad.write(&document("Repaired", file_name(&first)).to_string());
    pointer_click(&mut app, button);
    assert_eq!(app.engine.title, "Repaired");
    assert_eq!(app.source, Some(Source::File(bad.0.clone())));
}

#[test]
fn path_resolution_uses_document_directory_and_embedded_requires_absolute_destination() {
    let directory = std::env::temp_dir().join("json-browser-nav-base");
    let source = directory.join("pages").join("start.json");
    let source = Source::File(source);
    assert_eq!(
        resolve_navigation(Some(&source), "next.json").unwrap(),
        Source::File(directory.join("pages").join("next.json"))
    );
    assert_eq!(
        resolve_navigation(Some(&source), "../target.json").unwrap(),
        Source::File(std::path::absolute(directory.join("pages").join("../target.json")).unwrap())
    );
    let target = DocumentFile::new(&document("Absolute", "unused.json"));
    assert_eq!(
        resolve_navigation(Some(&source), target.0.to_str().unwrap()).unwrap(),
        Source::File(target.0.clone())
    );
    let mut app = app(None);
    assert!(app.navigate("relative.json").is_err());
    assert!(app.source.is_none());
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
    app.navigate(target.0.to_str().unwrap()).unwrap();
    assert_eq!(app.engine.title, "Absolute");
    assert_eq!(app.source, Some(Source::File(target.0.clone())));
    // Following another relative link uses the new directory, not the CLI source.
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let nested = fixtures.join("nested-row.json");
    app.navigate(nested.to_str().unwrap()).unwrap();
    app.navigate("wrapping-row.json").unwrap();
    assert_eq!(
        app.source,
        Some(Source::File(fixtures.join("wrapping-row.json")))
    );
}

#[test]
fn pointer_section_jump_clamps_at_page_end_and_restores_the_live_link() {
    let source = json!({"version":1,"title":"Manual","state":{"count":0},"root":{"type":"container","children":[
        {"id":"jump","type":"link","text":"End","target":"last"},
        {"type":"image","source":"spacer.png","width":40,"height":420},
        {"type":"text","id":"last","text":"Credits","headingLevel":2}
    ]}});
    let file = DocumentFile::new(&source);
    let mut app = app(Some(file.0.clone()));
    app.view.sync(&mut app.engine, 320.0, 160.0).unwrap();
    let generation = app.document_generation;
    let jump = app.engine.find("jump").unwrap();
    let last = app.engine.find("last").unwrap();
    app.view.input.modifiers = ModifiersState::CONTROL;
    pointer_click(&mut app, jump);
    assert_eq!(app.view.input.focused, Some(last));
    assert!(app.view.max_scroll_y() > 0.0 && app.view.max_scroll_y() < app.view.rects[&last].y0);
    assert_eq!(app.view.scroll_y(), app.view.max_scroll_y());
    assert_eq!(app.document_generation, generation);
    assert!(app.tab_command.is_none());
    assert_eq!(app.history.entries.len(), 2);
    assert_eq!(app.history.position, 1);
    app.history_step(true).unwrap();
    assert_eq!(app.view.input.focused, Some(jump));
    assert_eq!(app.view.scroll_y(), 0.0);
    app.history_step(false).unwrap();
    assert_eq!(app.view.input.focused, Some(last));
    assert_eq!(app.view.scroll_y(), app.view.max_scroll_y());
    assert_eq!(app.document_generation, generation);
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
}

#[test]
fn section_history_branches_and_supersedes_remote_loads_without_replacing_edits() {
    let source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/section-notebook.json");
    let mut app = app(Some(source));
    app.sync_views(680., 380.).unwrap();
    let review = app.engine.find("review").unwrap();
    let summary = app.engine.find("summary").unwrap();
    let field = app.engine.find("observation").unwrap();
    app.view.set_focus(&app.engine, Some(field), true);
    assert!(app.keyboard_input(
        &Key::Character("x".into()),
        Some("Survey complete"),
        ElementState::Pressed,
        false
    ));
    app.sync_views(680., 380.).unwrap();
    app.engine.click(review).unwrap();
    app.handle_document_actions();
    let generation = app.document_generation;
    let stale = app.load_id + 1;
    app.load_id = stale;
    app.pending_load = Some(PendingLoad {
        id: stale,
        source: Source::https("https://example.org/next.json").unwrap(),
        kind: NavigationKind::Push,
    });
    // Browser chrome has focus when the Back button is clicked.
    app.view.set_focus(&app.engine, None, false);
    app.bar_focus = true;
    app.history_step(true).unwrap();
    assert!(!app.bar_focus);
    assert_eq!(app.view.input.focused, Some(review));
    assert!(app.pending_load.is_none());
    assert!(!app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: stale,
        result: Ok(json_browser_protocol::parse(DEMO, "late").unwrap())
    }));
    assert_eq!(app.bar.engine.state("canForward"), Some(&json!(true)));
    app.history_step(false).unwrap();
    assert_eq!(app.view.input.focused, Some(summary));
    assert_eq!(
        app.engine.node(field).unwrap().text.as_deref(),
        Some("Survey complete")
    );
    assert_eq!(
        app.engine
            .node(app.engine.find("result").unwrap())
            .unwrap()
            .text
            .as_deref(),
        Some("Survey complete")
    );
    assert_eq!(app.document_generation, generation);
    app.history_step(true).unwrap();
    app.engine.click(review).unwrap();
    app.handle_document_actions();
    assert_eq!(app.history.entries.len(), 2);
    assert_eq!(app.bar.engine.state("canForward"), Some(&json!(false)));
    app.engine.remove_subtree(review).unwrap();
    app.sync_views(680., 380.).unwrap();
    app.history_step(true).unwrap();
    assert_eq!(app.view.input.focused, None);
    assert_eq!(
        app.engine.state("observation"),
        Some(&json!("Survey complete"))
    );
}

#[test]
fn history_keeps_the_link_at_its_reading_position_after_reflow() {
    let file = DocumentFile::new(
        &json!({"version":1,"title":"Reflow","state":{"intro":"Short introduction."},
        "root":{"type":"container","layout":{"gap":25},"children":[
            {"type":"text","text":{"state":"intro"}},
            {"type":"link","id":"link","text":"Instructions","target":"heading"},
            {"type":"text","id":"heading","headingLevel":2,"text":"Instructions"},
            {"type":"button","id":"focus","text":"Focus heading","onClick":{"action":"focus","target":"heading"}},
            {"type":"textarea","value":{"state":"intro"}}
        ]}}),
    );
    let mut app = app(Some(file.0.clone()));
    app.view.sync(&mut app.engine, 300., 95.).unwrap();
    app.engine.click(app.engine.find("focus").unwrap()).unwrap();
    app.handle_document_actions();
    assert_eq!(app.history.entries.len(), 1);
    let link = app.engine.find("link").unwrap();
    let y = app.view.rects[&link].y0 - 12.;
    app.view.scroll_by(y - app.view.scroll_y());
    app.engine.click(link).unwrap();
    app.handle_document_actions();
    app.engine
        .write_state("intro", "Longer introduction. ".repeat(20).into())
        .unwrap();
    app.view.sync(&mut app.engine, 210., 95.).unwrap();
    assert!(app.view.rects[&link].y0 > y + 100.);
    app.history_step(true).unwrap();
    assert_eq!(app.view.input.focused, Some(link));
    assert!((app.view.rects[&link].y0 - app.view.scroll_y() - 12.).abs() < 0.001);
}

#[test]
fn section_focus_from_an_old_document_cannot_target_a_new_instance() {
    let source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/section-notebook.json");
    let mut app = app(Some(source));
    let link = app.engine.find("review").unwrap();
    app.engine.click(link).unwrap();
    app.handle_document_actions();
    let other = DocumentFile::new(&document("Other", "next.json"));
    app.navigate(other.0.to_str().unwrap()).unwrap();
    app.history_step(true).unwrap(); // Ordinary document load back to the notebook.
    app.sync_views(680., 380.).unwrap();
    let generation = app.document_generation;
    app.history_step(true).unwrap(); // The notebook's old section step.
    assert!(app.view.input.focused.is_none());
    assert_eq!(app.document_generation, generation);
    app.history_step(false).unwrap();
    assert!(app.view.input.focused.is_none());
    assert_eq!(app.document_generation, generation);
    app.history_step(false).unwrap();
    assert_eq!(app.engine.title, "Other");
}

#[test]
fn external_link_cancellation_and_launcher_failure_preserve_the_page() {
    let file = DocumentFile::new(
        &json!({"version":1,"title":"Events","state":{"enabled":true,"draft":"Unsaved"},"root":{
            "type":"link","id":"rsvp","text":"Register","external":"https://example.org/rsvp",
            "bindings":{"enabled":{"state":"enabled"}}
        }}),
    );
    let mut app = app(Some(file.0.clone()));
    let id = app.engine.find("rsvp").unwrap();
    let generation = app.document_generation;
    let enter = Key::Named(NamedKey::Enter);
    app.view.set_focus(&app.engine, Some(id), true);
    app.view
        .keyboard_input(&mut app.engine, &enter, None, ElementState::Pressed, false)
        .unwrap();
    app.view.set_focus(&app.engine, None, false);
    app.view
        .keyboard_input(&mut app.engine, &enter, None, ElementState::Released, false)
        .unwrap();
    assert!(app.engine.take_external_request().is_none());
    app.engine.write_state("enabled", json!(false)).unwrap();
    app.engine.click(id).unwrap();
    assert!(app.engine.take_external_request().is_none());
    app.engine.write_state("enabled", json!(true)).unwrap();
    app.engine.click(id).unwrap();
    assert_eq!(
        app.engine.take_external_request().as_deref(),
        Some("https://example.org/rsvp")
    );
    assert!(app.engine.take_navigation().is_none());
    assert!(app.engine.take_clipboard_text().is_none());
    app.view.sync(&mut app.engine, 320.0, 160.0).unwrap();
    pointer_click(&mut app, id);
    // The headless App has no native launcher. Its error belongs to browser chrome.
    assert_eq!(
        app.bar.engine.state("feedbackTitle"),
        Some(&json!("Could not open external link"))
    );
    assert_eq!(app.document_generation, generation);
    assert_eq!(app.history.entries.len(), 1);
    assert_eq!(app.engine.state("draft"), Some(&json!("Unsaved")));
    assert_eq!(app.source, Some(Source::File(file.0.clone())));
}
