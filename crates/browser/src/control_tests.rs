use super::*;
use crate::render::CpuBackend;
use serde_json::json;
use winit::{
    event::ElementState,
    keyboard::{Key, NamedKey},
};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../examples/controls.json")).unwrap()
}
fn demo() -> (Engine, View) {
    let mut engine =
        Engine::new(json_browser_protocol::parse(&fixture().to_string(), "controls").unwrap())
            .unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 360.0, 500.0).unwrap();
    (engine, view)
}
fn key(engine: &mut Engine, view: &mut View, named: NamedKey, state: ElementState) -> bool {
    view.keyboard_input(engine, &Key::Named(named), None, state, false)
        .unwrap()
}
fn activate(engine: &mut Engine, view: &mut View) {
    key(engine, view, NamedKey::Space, ElementState::Pressed);
    key(engine, view, NamedKey::Space, ElementState::Released);
}

#[test]
fn checkbox_keyboard_pointer_and_disabled_paths_preserve_ids_and_label_shaping() {
    let (mut engine, mut view) = demo();
    let check = engine.find("done").unwrap();
    let original = view.ids.clone();
    let shapes = view.text(check).unwrap().shape_count;
    view.set_focus(&engine, Some(check), true);
    view.reveal_control(check);
    let mut renderer = CpuBackend::new();
    let before = renderer
        .render(&view, &engine, (360, 500), 1.0, None, None)
        .unwrap()
        .clone();
    assert!(key(
        &mut engine,
        &mut view,
        NamedKey::Space,
        ElementState::Pressed
    ));
    assert_eq!(engine.state("done"), Some(&json!(false)));
    assert!(
        !view
            .keyboard_input(
                &mut engine,
                &Key::Named(NamedKey::Space),
                None,
                ElementState::Pressed,
                true
            )
            .unwrap()
    );
    assert!(key(
        &mut engine,
        &mut view,
        NamedKey::Space,
        ElementState::Released
    ));
    assert_eq!(engine.state("done"), Some(&json!(true)));
    view.sync(&mut engine, 360.0, 500.0).unwrap();
    assert_eq!(view.text(check).unwrap().shape_count, shapes);
    assert_eq!(view.ids, original);
    let after = renderer
        .render(&view, &engine, (360, 500), 1.0, None, None)
        .unwrap();
    assert_ne!(before.data_as_u8_slice(), after.data_as_u8_slice());
    let center = view.rects[&check].center();
    let position = (center.x * 1.25, (center.y - view.scroll_y()) * 1.25);
    assert_eq!(view.hit_test(&engine, position, 1.25), Some(check));
    view.activate_control(&mut engine, check).unwrap();
    assert_eq!(engine.state("done"), Some(&json!(false)));
    key(
        &mut engine,
        &mut view,
        NamedKey::Space,
        ElementState::Pressed,
    );
    engine.write_state("enabled", json!(false)).unwrap();
    view.sync(&mut engine, 360.0, 500.0).unwrap();
    assert!(view.input.focused.is_none() && view.input.held.is_none());
    key(
        &mut engine,
        &mut view,
        NamedKey::Space,
        ElementState::Released,
    );
    assert_eq!(engine.state("done"), Some(&json!(false)));
    assert!(view.hit_test(&engine, position, 1.25).is_none());
    view.focus_step(&engine, false);
    assert_eq!(view.input.focused, engine.find("enabled"));
}

#[test]
fn select_popup_keyboard_cancel_commit_bounds_and_cleanup_are_presentation_owned() {
    let mut doc = fixture();
    let options = doc["root"]["children"][3]["options"]
        .as_array_mut()
        .unwrap();
    for i in 0..20 {
        options.push(json!({"value":format!("value-{i}"),"label":format!("Choice {i}")}));
    }
    let mut engine =
        Engine::new(json_browser_protocol::parse(&doc.to_string(), "many").unwrap()).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 360.0, 500.0).unwrap();
    let select = engine.find("priority").unwrap();
    view.set_focus(&engine, Some(select), true);
    view.reveal_control(select);
    let ids = view.ids.clone();
    let metrics = format!("{:?}", engine.metrics());
    let shapes = view.text(select).unwrap().shape_count;
    activate(&mut engine, &mut view);
    assert!(view.select_popup.is_some());
    let mut renderer = CpuBackend::new();
    renderer
        .render(&view, &engine, (360, 500), 1.25, None, None)
        .unwrap();
    key(&mut engine, &mut view, NamedKey::End, ElementState::Pressed);
    let popup = view.select_popup.as_ref().unwrap();
    assert_eq!(popup.active, 22);
    assert!(popup.first > 0);
    assert!(view.select_popup_geometry(&engine).unwrap().2 <= 8);
    assert_eq!(engine.state("priority"), Some(&json!("normal")));
    assert_eq!(format!("{:?}", engine.metrics()), metrics);
    assert_eq!(view.text(select).unwrap().shape_count, shapes);
    key(
        &mut engine,
        &mut view,
        NamedKey::Space,
        ElementState::Pressed,
    );
    key(
        &mut engine,
        &mut view,
        NamedKey::Escape,
        ElementState::Pressed,
    );
    key(
        &mut engine,
        &mut view,
        NamedKey::Space,
        ElementState::Released,
    );
    assert!(view.select_popup.is_none());
    assert_eq!(view.input.focused, Some(select));
    key(
        &mut engine,
        &mut view,
        NamedKey::ArrowDown,
        ElementState::Pressed,
    );
    assert_eq!(engine.state("priority"), Some(&json!("high")));
    view.sync(&mut engine, 360.0, 500.0).unwrap();
    activate(&mut engine, &mut view);
    key(
        &mut engine,
        &mut view,
        NamedKey::Home,
        ElementState::Pressed,
    );
    activate(&mut engine, &mut view);
    assert!(view.select_popup.is_none());
    assert_eq!(engine.state("priority"), Some(&json!("low")));
    view.sync(&mut engine, 360.0, 500.0).unwrap();
    assert_eq!(view.ids, ids);
    activate(&mut engine, &mut view);
    engine.write_state("priority", json!("normal")).unwrap();
    view.sync(&mut engine, 360.0, 500.0).unwrap();
    assert!(view.select_popup.is_none());
    activate(&mut engine, &mut view);
    engine.write_state("shown", json!(false)).unwrap();
    view.sync(&mut engine, 360.0, 500.0).unwrap();
    assert!(view.select_popup.is_none() && view.input.focused.is_none());
    engine.write_state("shown", json!(true)).unwrap();
    view.sync(&mut engine, 360.0, 500.0).unwrap();
    view.set_focus(&engine, Some(select), true);
    activate(&mut engine, &mut view);
    let context = view.ids[&select];
    engine.remove_subtree(select).unwrap();
    view.sync(&mut engine, 360.0, 500.0).unwrap();
    assert!(view.select_popup.is_none());
    assert!(view.tree.get_node_context(context).is_none());
    for (id, layout) in ids {
        if id != select {
            assert_eq!(view.ids[&id], layout);
        }
    }
}

#[test]
fn native_dispatch_popup_choice_and_outside_press_do_not_click_through() {
    let file = crate::reload_tests::DocumentFile::new(&fixture());
    let mut app = crate::reload_tests::app(Some(file.0.clone()));
    app.sync_views(360.0, 600.0).unwrap();
    let select = app.engine.find("priority").unwrap();
    app.view.reveal_control(select);
    let center = app.view.rects[&select].center();
    app.pointer.position = Some((center.x, center.y - app.view.scroll_y() + app.view.origin_y));
    app.pointer.update_hit(&app.view, &app.engine, 1.0);
    app.mouse_input(ElementState::Pressed);
    app.mouse_input(ElementState::Released);
    assert!(app.view.select_popup.is_some());
    let (rect, row, _) = app.view.select_popup_geometry(&app.engine).unwrap();
    app.pointer.position = Some((
        rect.x0 + 20.0,
        rect.y0 + row / 2.0 - app.view.scroll_y() + app.view.origin_y,
    ));
    app.mouse_input(ElementState::Pressed);
    app.mouse_input(ElementState::Released);
    assert_eq!(app.engine.state("priority"), Some(&json!("low")));
    assert!(app.view.select_popup.is_none());
    app.view.activate_control(&mut app.engine, select).unwrap();
    let button = app.engine.find("enabled").unwrap();
    let center = app.view.rects[&button].center();
    // Guaranteed outside even if the popup overlaps this button's visual rectangle.
    app.pointer.position = Some((359.0, app.view.origin_y + 1.0));
    app.mouse_input(ElementState::Pressed);
    app.mouse_input(ElementState::Released);
    assert_eq!(app.engine.state("enabled"), Some(&json!(true)));
    assert!(app.view.select_popup.is_none());
    app.pointer.position = Some((center.x, center.y - app.view.scroll_y() + app.view.origin_y));
    app.pointer.update_hit(&app.view, &app.engine, 1.0);
    app.mouse_input(ElementState::Pressed);
    app.mouse_input(ElementState::Released);
    assert_eq!(app.engine.state("enabled"), Some(&json!(false)));
}
