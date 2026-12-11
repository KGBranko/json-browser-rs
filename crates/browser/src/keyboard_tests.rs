use super::*;
use crate::render::CpuBackend;
use json_browser_protocol::{Node, parse};
use serde_json::json;
use winit::{
    event::ElementState,
    keyboard::{Key, ModifiersState, NamedKey},
};

fn demo() -> (Engine, View) {
    let mut engine =
        Engine::new(parse(include_str!("../../../examples/inputs.json"), "inputs.json").unwrap())
            .unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 320.0, 180.0).unwrap();
    (engine, view)
}
fn key(
    engine: &mut Engine,
    view: &mut View,
    key: Key,
    text: Option<&str>,
    state: ElementState,
    repeat: bool,
) -> bool {
    view.sync(engine, 320.0, 180.0).unwrap();
    view.keyboard_input(engine, &key, text, state, repeat)
        .unwrap()
}
fn press(engine: &mut Engine, view: &mut View, named: NamedKey) -> bool {
    key(
        engine,
        view,
        Key::Named(named),
        None,
        ElementState::Pressed,
        false,
    )
}
fn type_text(engine: &mut Engine, view: &mut View, text: &str) {
    assert!(key(
        engine,
        view,
        Key::Character(text.into()),
        Some(text),
        ElementState::Pressed,
        false
    ));
    view.sync(engine, 320.0, 180.0).unwrap();
}

#[test]
fn tab_order_wraps_reverses_and_reveals_without_engine_or_layout_work() {
    let (mut engine, mut view) = demo();
    let ids = view.ids.clone();
    let metrics = view.metrics;
    let engine_metrics = format!("{:?}", engine.metrics());
    for author in ["name", "increment", "mirror", "note", "remove", "name"] {
        assert!(press(&mut engine, &mut view, NamedKey::Tab));
        let id = engine.find(author).unwrap();
        assert_eq!(view.input.focused, Some(id));
        assert!(view.input.focus_visible);
        let rect = view.rects[&id];
        assert!(rect.y0 >= view.scroll_y() - 0.01);
        assert!(rect.y1 <= view.scroll_y() + 180.01);
    }
    view.input.modifiers = ModifiersState::SHIFT;
    press(&mut engine, &mut view, NamedKey::Tab);
    assert_eq!(view.input.focused, engine.find("remove"));
    assert!(!key(
        &mut engine,
        &mut view,
        Key::Named(NamedKey::Tab),
        None,
        ElementState::Pressed,
        true
    ));
    assert_eq!(view.metrics, metrics);
    assert_eq!(format!("{:?}", engine.metrics()), engine_metrics);
    assert_eq!(view.ids, ids);
}

#[test]
fn enter_space_activate_once_on_release_and_cancel_on_focus_change_or_removal() {
    let (mut engine, mut view) = demo();
    let button = engine.find("increment").unwrap();
    view.set_focus(&engine, Some(button), true);
    for (i, named) in [NamedKey::Enter, NamedKey::Space].into_iter().enumerate() {
        assert!(press(&mut engine, &mut view, named));
        assert_eq!(engine.state("count"), Some(&json!(i)));
        assert!(!key(
            &mut engine,
            &mut view,
            Key::Named(named),
            None,
            ElementState::Pressed,
            true
        ));
        assert!(key(
            &mut engine,
            &mut view,
            Key::Named(named),
            None,
            ElementState::Released,
            false
        ));
        assert_eq!(engine.state("count"), Some(&json!(i + 1)));
        assert!(!key(
            &mut engine,
            &mut view,
            Key::Named(named),
            None,
            ElementState::Released,
            false
        ));
        assert_eq!(
            engine.metrics().bindings_recomputed_for_last_change.len(),
            1
        );
    }
    press(&mut engine, &mut view, NamedKey::Space);
    press(&mut engine, &mut view, NamedKey::Tab);
    assert!(!key(
        &mut engine,
        &mut view,
        Key::Named(NamedKey::Space),
        None,
        ElementState::Released,
        false
    ));
    assert_eq!(engine.state("count"), Some(&json!(2)));
    let remove = engine.find("remove").unwrap();
    view.set_focus(&engine, Some(remove), true);
    press(&mut engine, &mut view, NamedKey::Enter);
    key(
        &mut engine,
        &mut view,
        Key::Named(NamedKey::Enter),
        None,
        ElementState::Released,
        false,
    );
    view.sync(&mut engine, 320.0, 180.0).unwrap();
    assert!(view.input.focused.is_none());
    assert!(view.input.held.is_none());
    assert!(!view.rects.contains_key(&remove));
    press(&mut engine, &mut view, NamedKey::Tab);
    assert_eq!(view.input.focused, engine.find("name"));
}

#[test]
fn unicode_editing_selection_deletion_and_external_updates_preserve_unrelated_shaping() {
    let (mut engine, mut view) = demo();
    let ids = view.ids.clone();
    let name = engine.find("name").unwrap();
    let counter = engine.find("counter").unwrap();
    view.set_focus(&engine, Some(name), true);
    view.input.modifiers = ModifiersState::CONTROL;
    key(
        &mut engine,
        &mut view,
        Key::Character("a".into()),
        None,
        ElementState::Pressed,
        false,
    );
    view.input.modifiers = ModifiersState::empty();
    type_text(&mut engine, &mut view, "é🦀e\u{301}");
    assert_eq!(engine.state("name"), Some(&json!("é🦀e\u{301}")));
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        3
    );
    press(&mut engine, &mut view, NamedKey::Backspace);
    assert_eq!(
        engine.state("name"),
        Some(&json!("é🦀")),
        "delete the combining cluster safely"
    );
    press(&mut engine, &mut view, NamedKey::ArrowLeft);
    press(&mut engine, &mut view, NamedKey::Delete);
    assert_eq!(engine.state("name"), Some(&json!("é")));
    press(&mut engine, &mut view, NamedKey::Home);
    assert!(!press(&mut engine, &mut view, NamedKey::Backspace));
    view.input.modifiers = ModifiersState::SHIFT;
    press(&mut engine, &mut view, NamedKey::End);
    view.input.modifiers = ModifiersState::empty();
    type_text(&mut engine, &mut view, "Replacement");
    assert_eq!(engine.state("name"), Some(&json!("Replacement")));
    assert!(!key(
        &mut engine,
        &mut view,
        Key::Named(NamedKey::Enter),
        Some("\r"),
        ElementState::Pressed,
        false
    ));
    engine.write_state("name", json!("")).unwrap();
    view.sync(&mut engine, 320.0, 180.0).unwrap();
    assert_eq!(view.input.selection.focus().index(), 0);
    assert!(!press(&mut engine, &mut view, NamedKey::Delete));
    assert_eq!(view.ids, ids);
    assert_eq!(view.text(counter).unwrap().shape_count, 1);
    assert_eq!(
        view.text(engine.find("static").unwrap())
            .unwrap()
            .shape_count,
        1
    );
}

#[test]
fn focused_input_removal_reappend_and_mouse_caret_use_fresh_ids_and_scaled_scrolled_geometry() {
    let (mut engine, mut view) = demo();
    let note = engine.find("note").unwrap();
    view.set_focus(&engine, Some(note), true);
    view.reveal_control(note);
    let rect = view.rects[&note];
    for scale in [1.0, 1.25, 2.0] {
        let p = (
            (rect.x0 + 11.0) * scale,
            (rect.y0 - view.scroll_y() + 12.0) * scale,
        );
        assert!(view.hit_test(&engine, p, scale).is_some());
        view.focus_at_pointer(&engine, p, scale);
        assert_eq!(view.input.focused, Some(note));
        assert_eq!(view.input.selection.focus().index(), 0);
    }
    type_text(
        &mut engine,
        &mut view,
        "A long note value ".repeat(15).as_str(),
    );
    assert!(view.input.offset_x > 0.0);
    let height = view.rects[&note].height();
    assert_eq!(view.text(note).unwrap().paragraph.lines().count(), 1);
    view.sync(&mut engine, 120.0, 180.0).unwrap();
    assert!((view.rects[&note].height() - height).abs() < 0.01);
    let layout_id = view.ids[&note];
    engine.remove_subtree(note).unwrap();
    view.sync(&mut engine, 320.0, 180.0).unwrap();
    assert!(view.input.focused.is_none());
    assert!(view.tree.get_node_context(layout_id).is_none());
    let source: Node =
        serde_json::from_value(json!({"id":"note", "type":"input", "value":{"state":"note"}}))
            .unwrap();
    let new = engine
        .append_child(engine.find("optional").unwrap(), source)
        .unwrap();
    view.sync(&mut engine, 320.0, 180.0).unwrap();
    assert_ne!(new, note);
    assert!(view.input.focused.is_none());
    assert_eq!(
        engine.node(new).unwrap().text,
        engine.state("note").unwrap().as_str().map(str::to_owned)
    );
}

#[test]
fn focus_selection_and_caret_render_without_layout_or_state_changes_and_clip_long_values() {
    let (mut engine, mut view) = demo();
    let mut renderer = CpuBackend::new();
    let button = engine.find("increment").unwrap();
    view.reveal_control(button);
    let unfocused_button = renderer
        .render(&view, &engine, (320, 180), 1.0, None, None)
        .unwrap()
        .clone();
    view.set_focus(&engine, Some(button), true);
    let focused_button = renderer
        .render(&view, &engine, (320, 180), 1.0, None, None)
        .unwrap();
    assert_ne!(
        unfocused_button.data_as_u8_slice(),
        focused_button.data_as_u8_slice(),
        "keyboard focus ring must be visible beyond a blue button's background"
    );
    let name = engine.find("name").unwrap();
    view.set_focus(&engine, Some(name), true);
    view.reveal_control(name);
    let before = renderer
        .render(&view, &engine, (320, 180), 1.0, None, None)
        .unwrap()
        .clone();
    let metrics = view.metrics;
    let evaluations = engine.metrics().binding_evaluation_count;
    view.input.modifiers = ModifiersState::CONTROL;
    key(
        &mut engine,
        &mut view,
        Key::Character("a".into()),
        None,
        ElementState::Pressed,
        false,
    );
    let selected = renderer
        .render(&view, &engine, (320, 180), 1.0, None, None)
        .unwrap()
        .clone();
    assert_ne!(before.data_as_u8_slice(), selected.data_as_u8_slice());
    assert_eq!(view.metrics, metrics);
    assert_eq!(engine.metrics().binding_evaluation_count, evaluations);
    view.input.modifiers = ModifiersState::empty();
    type_text(&mut engine, &mut view, "Wide value ".repeat(100).as_str());
    let rect = view.rects[&name];
    view.reveal_control(name);
    let pixels = renderer
        .render(&view, &engine, (320, 180), 1.0, None, None)
        .unwrap();
    let y = (rect.center().y - view.scroll_y()) as u16;
    for x in rect.x1 as u16 + 2..320 {
        let p = pixels.sample(x, y);
        assert_eq!(
            (p.r, p.g, p.b),
            (248, 249, 252),
            "field glyphs must clip at the control"
        );
    }
    press(&mut engine, &mut view, NamedKey::Home);
    assert_eq!(view.input.offset_x, 0.0);
    // Clicking a previously unfocused long field resolves against the visible
    // beginning, rather than an end offset introduced by focus initialization.
    view.set_focus(&engine, None, false);
    let p = (rect.x0 + 11.0, rect.y0 - view.scroll_y() + 12.0);
    view.focus_at_pointer(&engine, p, 1.0);
    assert_eq!(view.input.selection.focus().index(), 0);
    // A shared bound label above the mirror can grow during typing.
    let mirror = engine.find("mirror").unwrap();
    view.set_focus(&engine, Some(mirror), true);
    view.input.modifiers = ModifiersState::CONTROL;
    key(
        &mut engine,
        &mut view,
        Key::Character("a".into()),
        None,
        ElementState::Pressed,
        false,
    );
    view.input.modifiers = ModifiersState::empty();
    type_text(
        &mut engine,
        &mut view,
        "Another lengthy name ".repeat(30).as_str(),
    );
    let mirror_rect = view.rects[&mirror];
    assert!(mirror_rect.y0 >= view.scroll_y() - 0.01);
    assert!(mirror_rect.y1 <= view.scroll_y() + 180.01);
    engine.write_state("name", json!("")).unwrap();
    view.sync(&mut engine, 320.0, 180.0).unwrap();
    view.set_focus(&engine, Some(name), true);
    view.reveal_control(name);
    let rect = view.rects[&name];
    let image = renderer
        .render(&view, &engine, (320, 180), 1.0, None, None)
        .unwrap();
    let x = (rect.x0 + f64::from(BUTTON_PADDING)) as u16;
    let y = (rect.y0 - view.scroll_y() + f64::from(BUTTON_PADDING) + 5.0) as u16;
    let pixel = image.sample(x, y);
    assert!(
        pixel.r < 100 && pixel.g < 100 && pixel.b < 100,
        "empty field must have a visible caret"
    );
    if let Some(directory) = std::env::var_os("JSON_BROWSER_TEST_ARTIFACTS") {
        let directory = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&directory).unwrap();
        // A full document image is headless rendering evidence, not GUI proof.
        view.sync(&mut engine, 720.0, 700.0).unwrap();
        view.scroll_by(-1e6);
        let image = renderer
            .render(&view, &engine, (720, 700), 1.0, None, None)
            .unwrap()
            .clone();
        std::fs::write(directory.join("m5-inputs.png"), image.into_png().unwrap()).unwrap();
    }
}
