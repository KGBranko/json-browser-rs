use super::*;
use crate::render::CpuBackend;
use json_browser_protocol::{Node, parse};
use serde_json::{Value, json};
use winit::{
    event::ElementState,
    keyboard::{Key, ModifiersState, NamedKey},
};

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../examples/textarea.json")).unwrap()
}
fn demo() -> (Engine, View) {
    let mut engine = Engine::new(parse(&fixture().to_string(), "textarea").unwrap()).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 320.0, 240.0).unwrap();
    (engine, view)
}
fn press(engine: &mut Engine, view: &mut View, key: NamedKey) -> bool {
    view.sync(engine, 320.0, 240.0).unwrap();
    let changed = view
        .keyboard_input(engine, &Key::Named(key), None, ElementState::Pressed, false)
        .unwrap();
    view.sync(engine, 320.0, 240.0).unwrap();
    changed
}

#[test]
fn textarea_validation_preserves_single_line_constraints_and_atomic_collection_restore() {
    let mut doc = fixture();
    for invalid in [
        json!(42),
        json!("bad\rline"),
        json!("bad\tline"),
        json!("bad\u{2028}line"),
    ] {
        doc["state"]["notes"] = invalid;
        assert!(parse(&doc.to_string(), "invalid").is_err());
    }
    doc = fixture();
    doc["root"]["children"][2]["value"] = json!(["concat", {"state":"notes"}, ""]);
    assert!(parse(&doc.to_string(), "expression").is_err());
    doc = fixture();
    doc["root"]["children"][2]["children"] = json!([]);
    assert!(parse(&doc.to_string(), "leaf").is_err());

    let mut task: Value =
        serde_json::from_str(include_str!("../../../examples/task-manager.json")).unwrap();
    task["state"]["tasks"][0]["notes"] = json!("line one\nline two");
    let mut engine = Engine::new(parse(&task.to_string(), "tasks").unwrap()).unwrap();
    let cards = engine.find("task-cards").unwrap();
    let notes = engine.find_repeated(cards, "plan", "notes").unwrap();
    let title = engine.find_repeated(cards, "plan", "title").unwrap();
    engine.write_state("showNotes", json!(true)).unwrap();
    let ids: Vec<_> = engine.node(cards).unwrap().children.clone();
    assert!(
        engine
            .edit_text(notes, "edited\nnotes".into())
            .unwrap()
            .state_changed
    );
    assert!(engine.edit_text(title, "bad\ntitle".into()).is_err());
    assert!(
        engine
            .write_item("tasks", "plan", "title", json!("bad\ntitle"))
            .is_err()
    );
    let saved = engine.state("tasks").unwrap().clone();
    let mut invalid = saved.clone();
    invalid[0]["title"] = json!("bad\ntitle");
    assert!(
        engine
            .restore_persistent_state(json!({"tasks":invalid}).as_object().unwrap().clone())
            .is_err()
    );
    assert_eq!(engine.state("tasks"), Some(&saved));
    engine
        .restore_persistent_state(json!({"tasks":saved}).as_object().unwrap().clone())
        .unwrap();
    assert_eq!(engine.node(cards).unwrap().children, ids);
    assert!(
        !engine
            .edit_text(notes, "edited\nnotes".into())
            .unwrap()
            .state_changed
    );
    assert!(
        engine
            .metrics()
            .bindings_recomputed_for_last_change
            .is_empty()
    );
    assert!(engine.metrics().nodes_created_for_last_change.is_empty());
    assert!(engine.metrics().nodes_removed_for_last_change.is_empty());
    // Constraints in empty repeat templates still reject before row allocation.
    engine.write_state("tasks", json!([])).unwrap();
    assert!(engine.write_state("tasks", invalid).is_err());
    assert_eq!(engine.state("tasks"), Some(&json!([])));
    assert!(engine.metrics().nodes_created_for_last_change.is_empty());
    task["state"]["tasks"][0]["id"] = json!("bad\nkey");
    assert!(parse(&task.to_string(), "key").is_err());
}

#[test]
fn textarea_line_navigation_selection_enter_and_unicode_deletion_are_selective() {
    let (mut engine, mut view) = demo();
    let notes = engine.find("notes").unwrap();
    let title = engine.find("title").unwrap();
    engine.write_state("notes", json!("abc\ndef\nghi")).unwrap();
    view.sync(&mut engine, 320.0, 240.0).unwrap();
    let ids = view.ids.clone();
    view.set_focus(&engine, Some(notes), true);
    let metrics = view.metrics;
    let evals = engine.metrics().binding_evaluation_count;
    press(&mut engine, &mut view, NamedKey::ArrowUp);
    assert_eq!(view.input.selection.focus().index(), 7);
    press(&mut engine, &mut view, NamedKey::Home);
    assert_eq!(view.input.selection.focus().index(), 4);
    view.input.modifiers = ModifiersState::SHIFT;
    press(&mut engine, &mut view, NamedKey::ArrowUp);
    assert_eq!(view.input.selection.text_range(), 0..4);
    assert_eq!(view.metrics, metrics);
    assert_eq!(engine.metrics().binding_evaluation_count, evals);
    let mut renderer = CpuBackend::new();
    let selected = renderer
        .render(&view, &engine, (320, 240), 1.0, None, None)
        .unwrap()
        .clone();
    view.input.modifiers = ModifiersState::empty();
    press(&mut engine, &mut view, NamedKey::Enter);
    assert_eq!(engine.state("notes"), Some(&json!("\ndef\nghi")));
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        2
    );
    assert_eq!(view.input.selection.focus().index(), 1);
    press(&mut engine, &mut view, NamedKey::Backspace);
    assert_eq!(engine.state("notes"), Some(&json!("def\nghi")));
    view.input.modifiers = ModifiersState::CONTROL;
    press(&mut engine, &mut view, NamedKey::End);
    view.input.modifiers = ModifiersState::empty();
    view.keyboard_input(
        &mut engine,
        &Key::Character("é🦀e\u{301}".into()),
        Some("é🦀e\u{301}"),
        ElementState::Pressed,
        false,
    )
    .unwrap();
    press(&mut engine, &mut view, NamedKey::Backspace);
    assert_eq!(engine.state("notes"), Some(&json!("def\nghié🦀")));
    let edited = renderer
        .render(&view, &engine, (320, 240), 1.0, None, None)
        .unwrap();
    assert_ne!(selected.data_as_u8_slice(), edited.data_as_u8_slice());
    assert_eq!(view.ids, ids);
    assert_eq!(view.text(title).unwrap().shape_count, 1);
    view.set_focus(&engine, Some(title), true);
    assert!(!press(&mut engine, &mut view, NamedKey::Enter));
    assert_eq!(engine.state("title"), Some(&json!("Single-line title")));
}

#[test]
fn textarea_wrap_caret_reveal_pointer_and_lifecycle_keep_surviving_presentation() {
    let (mut engine, mut view) = demo();
    let notes = engine.find("notes").unwrap();
    let layout_id = view.ids[&notes];
    engine
        .write_state("notes", json!("Long wrapped notes ".repeat(30)))
        .unwrap();
    view.sync(&mut engine, 320.0, 240.0).unwrap();
    assert!(view.text(notes).unwrap().paragraph.lines().count() > 3);
    let height = view.rects[&notes].height();
    view.sync(&mut engine, 180.0, 240.0).unwrap();
    assert!(view.rects[&notes].height() > height);
    assert_eq!(view.ids[&notes], layout_id);
    view.set_focus(&engine, Some(notes), true);
    view.input.modifiers = ModifiersState::CONTROL;
    press(&mut engine, &mut view, NamedKey::End);
    let caret = view
        .input
        .selection
        .focus()
        .geometry(&view.text(notes).unwrap().paragraph, 1.5);
    let y = view.rects[&notes].y0 + f64::from(BUTTON_PADDING) + caret.y1 - view.scroll_y();
    assert!((0.0..=240.01).contains(&y));
    assert!(view.scroll_y() > 0.0);
    assert!(view.input.offset_x < 2.0);
    engine.write_state("notes", json!("abc\ndef")).unwrap();
    view.sync(&mut engine, 320.0, 240.0).unwrap();
    view.reveal_control(notes);
    view.set_focus(&engine, None, false);
    view.input.modifiers = ModifiersState::empty();
    let rect = view.rects[&notes];
    let line_y = view
        .text(notes)
        .unwrap()
        .paragraph
        .get(1)
        .unwrap()
        .metrics()
        .block_min_coord;
    for scale in [1.0, 1.25, 2.0] {
        let point = (
            (rect.x0 + 10.1) * scale,
            (rect.y0 + 10.0 + f64::from(line_y) + 3.0 - view.scroll_y()) * scale,
        );
        view.focus_at_pointer(&engine, point, scale);
        assert_eq!(view.input.focused, Some(notes));
        assert_eq!(view.input.selection.focus().index(), 4);
    }
    engine.write_state("enabled", json!(false)).unwrap();
    view.sync(&mut engine, 320.0, 240.0).unwrap();
    assert!(view.input.focused.is_none());
    assert!(engine.edit_text(notes, "blocked".into()).is_err());
    engine.write_state("enabled", json!(true)).unwrap();
    view.set_focus(&engine, Some(notes), true);
    engine.write_state("visible", json!(false)).unwrap();
    view.sync(&mut engine, 320.0, 240.0).unwrap();
    assert!(view.input.focused.is_none());
    engine.remove_subtree(notes).unwrap();
    view.sync(&mut engine, 320.0, 240.0).unwrap();
    assert!(!view.ids.contains_key(&notes));
    assert!(view.tree.get_node_context(layout_id).is_none());
    let replacement: Node =
        serde_json::from_value(json!({"id":"notes", "type":"textarea", "value":{"state":"notes"}}))
            .unwrap();
    let new = engine.append_child(engine.root(), replacement).unwrap();
    assert_ne!(new, notes);
    view.sync(&mut engine, 320.0, 240.0).unwrap();
    assert!(view.input.focused.is_none());
}

#[test]
fn textarea_app_tab_reveals_tall_field_caret_and_dispatches_enter_without_rebuilding() {
    let mut doc = fixture();
    doc["state"]["notes"] = json!("Wrapped note line. ".repeat(60));
    let file = crate::reload_tests::DocumentFile::new(&doc);
    let mut app = crate::reload_tests::app(Some(file.0.clone()));
    app.sync_views(320.0, 300.0).unwrap();
    let notes = app.engine.find("notes").unwrap();
    let ids = app.view.ids.clone();
    app.view
        .set_focus(&app.engine, app.engine.find("title"), true);
    app.view.input.modifiers = ModifiersState::SHIFT;
    assert!(app.keyboard_input(
        &Key::Named(NamedKey::Tab),
        None,
        ElementState::Pressed,
        false
    ));
    assert_eq!(app.view.input.focused, Some(notes));
    let caret = app
        .view
        .input
        .selection
        .focus()
        .geometry(&app.view.text(notes).unwrap().paragraph, 1.5);
    let y = app.view.rects[&notes].y0 + f64::from(BUTTON_PADDING) + caret.y1 - app.view.scroll_y();
    assert!((0.0..=app.view.viewport_rect().height() + 0.01).contains(&y));
    assert!(app.view.scroll_y() > 0.0);
    app.view.input.modifiers = ModifiersState::empty();
    assert!(app.keyboard_input(
        &Key::Named(NamedKey::Enter),
        Some("\r"),
        ElementState::Pressed,
        false
    ));
    assert!(!app.keyboard_input(
        &Key::Named(NamedKey::Enter),
        None,
        ElementState::Released,
        false
    ));
    assert!(
        app.engine
            .state("notes")
            .unwrap()
            .as_str()
            .unwrap()
            .ends_with('\n')
    );
    app.sync_views(320.0, 300.0).unwrap();
    assert_eq!(app.view.ids, ids);
    assert_eq!(
        app.engine
            .metrics()
            .bindings_recomputed_for_last_change
            .len(),
        2
    );
}
