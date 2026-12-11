use super::*;
use serde_json::json;

#[test]
fn layout_order_and_cached_shaping_survive_resize_and_click() {
    let mut engine = load(None).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    let order = [
        "heading",
        "intro",
        "counter-label",
        "increment-button",
        "static-label",
    ]
    .map(|s| engine.find(s).unwrap());
    for pair in order.windows(2) {
        assert!(view.rects[&pair[0]].y1 < view.rects[&pair[1]].y0);
    }
    let intro = engine.find("intro").unwrap();
    let wide_height = view.rects[&intro].height();
    view.sync(&mut engine, 240.0, 420.0).unwrap();
    assert!(view.rects[&intro].height() > wide_height);
    let counter = engine.find("counter-label").unwrap();
    let initial: Vec<_> = order
        .iter()
        .map(|id| (*id, view.text(*id).unwrap().shape_count))
        .collect();
    engine
        .click(engine.find("increment-button").unwrap())
        .unwrap();
    view.sync(&mut engine, 240.0, 420.0).unwrap();
    for (id, count) in initial {
        assert_eq!(
            view.text(id).unwrap().shape_count,
            count + u64::from(id == counter)
        );
    }
    assert_eq!(engine.metrics().nodes_created, 6);
    let evaluations = engine.metrics().binding_evaluation_count;
    view.sync(&mut engine, 240.0, 420.0).unwrap();
    assert_eq!(engine.metrics().binding_evaluation_count, evaluations);
}
#[test]
fn dpi_hit_testing_press_release_and_wrapping_geometry() {
    let mut engine = load(None).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 240.0, 420.0).unwrap();
    let button = engine.find("increment-button").unwrap();
    let center = view.rects[&button].center();
    for scale in [1.0, 1.25, 2.0] {
        assert_eq!(
            view.hit_test(&engine, (center.x * scale, center.y * scale), scale),
            Some(button)
        );
        assert_eq!(view.hit_test(&engine, (0.0, 0.0), scale), None);
    }
    let mut pointer = PointerInput {
        position: Some((center.x, center.y)),
        ..Default::default()
    };
    pointer.update_hit(&view, &engine, 1.0);
    pointer.press();
    assert_eq!(pointer.release(), Some(button));
    assert_eq!(pointer.release(), None);
    pointer.press();
    pointer.position = Some((0.0, 0.0));
    pointer.update_hit(&view, &engine, 1.0);
    assert_eq!(pointer.release(), None);
    let counter = engine.find("counter-label").unwrap();
    let before = view.rects[&counter].height();
    engine
        .write_state("count", json!(1234567890123456789_u64))
        .unwrap();
    view.sync(&mut engine, 120.0, 420.0).unwrap();
    assert!(view.rects[&counter].height() > before);
    assert!(view.rects[&button].y0 > view.rects[&counter].y1);
    view.sync(&mut engine, 0.0, 0.0).unwrap();
    assert_eq!(view.hit_test(&engine, (center.x, center.y), 1.0), None);
}
#[test]
fn vello_pixels_change_after_engine_action() {
    let mut engine = load(None).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    let mut renderer = CpuBackend::new();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    let before = renderer
        .render(&view, &engine, (720, 420), 1.0, None, None)
        .unwrap()
        .clone();
    assert!(
        before
            .data()
            .iter()
            .filter(|p| p.r < 100 && p.g < 100 && p.b < 100)
            .count()
            > 100,
        "real shaped text is drawn"
    );
    let button = engine.find("increment-button").unwrap();
    let rect = view.rects[&button];
    let pixel = before.sample((rect.x0 + 4.0) as u16, (rect.y0 + 10.0) as u16);
    assert!(
        pixel.b > pixel.r,
        "button background is drawn at layout geometry"
    );
    engine.click(button).unwrap();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    let after = renderer
        .render(&view, &engine, (720, 420), 1.0, None, None)
        .unwrap()
        .clone();
    assert_ne!(before.data_as_u8_slice(), after.data_as_u8_slice());
    if let Some(directory) = std::env::var_os("JSON_BROWSER_TEST_ARTIFACTS") {
        let directory = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(
            directory.join("hello-before.png"),
            before.into_png().unwrap(),
        )
        .unwrap();
        std::fs::write(directory.join("hello-after.png"), after.into_png().unwrap()).unwrap();
    }
}
#[test]
fn cli_file_overrides_embedded_demo_and_missing_file_has_filename() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/nested-row.json");
    assert_eq!(load(Some(&path)).unwrap().title, "Nested row fixture");
    let path = path.with_file_name("missing-document.json");
    assert!(
        load(Some(&path))
            .err()
            .unwrap()
            .to_string()
            .contains("missing-document.json")
    );
}

#[test]
fn nested_row_uses_parent_offsets_and_non_demo_action() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/nested-row.json");
    let mut engine = load(Some(&path)).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 500.0, 300.0).unwrap();
    let label = engine.find("label").unwrap();
    let button = engine.find("button").unwrap();
    assert_eq!(view.rects[&label].x0, 25.0);
    assert_eq!(view.rects[&label].y0, 25.0);
    assert!(view.rects[&button].x0 > view.rects[&label].x1);
    let point = view.rects[&button].center();
    assert_eq!(
        view.hit_test(&engine, (point.x, point.y), 1.0),
        Some(button)
    );
    engine.click(button).unwrap();
    view.sync(&mut engine, 500.0, 300.0).unwrap();
    assert_eq!(
        engine.node(label).unwrap().text.as_deref(),
        Some("Nested: 5")
    );
}

#[test]
fn dynamic_subtree_pixels_appear_and_disappear_without_stale_render_nodes() {
    let mut engine = Engine::new(
        json_browser_protocol::parse(
            include_str!("../../../examples/dynamic.json"),
            "dynamic.json",
        )
        .unwrap(),
    )
    .unwrap();
    let mut view = View::new(&mut engine).unwrap();
    let mut renderer = CpuBackend::new();
    view.sync(&mut engine, 720.0, 600.0).unwrap();
    let before = renderer
        .render(&view, &engine, (720, 600), 1.0, None, None)
        .unwrap()
        .clone();
    engine.click(engine.find("append-button").unwrap()).unwrap();
    view.sync(&mut engine, 720.0, 600.0).unwrap();
    let inserted = renderer
        .render(&view, &engine, (720, 600), 1.0, None, None)
        .unwrap()
        .clone();
    assert_ne!(before.data_as_u8_slice(), inserted.data_as_u8_slice());
    engine.click(engine.find("remove-button").unwrap()).unwrap();
    view.sync(&mut engine, 720.0, 600.0).unwrap();
    let removed = renderer
        .render(&view, &engine, (720, 600), 1.0, None, None)
        .unwrap();
    assert_eq!(before.data_as_u8_slice(), removed.data_as_u8_slice());
}

fn input_app(document: serde_json::Value) -> App {
    let mut engine =
        Engine::new(json_browser_protocol::parse(&document.to_string(), "input.json").unwrap())
            .unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    App {
        development: crate::development::Session::default(),
        engine,
        view,
        renderer: CpuBackend::new(),
        native: None,
        accessibility: Default::default(),
        pointer: PointerInput::default(),
        error: None,
        debug: false,
        source: None,
        watch: None,
        loader: None,
        image_loader: None,
        image_busy: None,
        api_loader: None,
        api_busy: None,
        store: None,
        persistence: None,
        storage_status: None,
        load_id: 0,
        document_generation: 1,
        external: Default::default(),
        #[cfg(feature = "ex2")]
        ex2: None,
        #[cfg(feature = "ex2")]
        pending_ex2: None,
        #[cfg(feature = "ex2")]
        component_worker: None,
        #[cfg(feature = "ex2")]
        component_status: None,
        #[cfg(feature = "component-pilot")]
        pilot: None,
        #[cfg(feature = "ex1")]
        ex1: None,
        #[cfg(feature = "ex1")]
        pending_ex1: None,
        #[cfg(feature = "ex1")]
        calculation_worker: None,
        #[cfg(feature = "ex1")]
        calculation_status: None,
        pending_load: None,
        load_status: None,
        clipboard: clipboard::Clipboard::default(),
        clipboard_status: None,
        history: History::new(None),
        bar: BrowserBar::new().unwrap(),
        bar_focus: false,
        tab_command: None,
    }
}

fn input_pixels(app: &mut App) -> Vec<u8> {
    app.view.sync(&mut app.engine, 720.0, 420.0).unwrap();
    app.pointer.update_hit(&app.view, &app.engine, 1.0);
    app.renderer
        .render(
            &app.view,
            &app.engine,
            (720, 420),
            1.0,
            app.pointer.hovered,
            app.pointer.pressed,
        )
        .unwrap()
        .data_as_u8_slice()
        .to_vec()
}

#[test]
fn input_redraws_only_for_visible_changes_including_noop_and_failed_actions() {
    for (name, initial, increment, subscribed) in [
        ("visible", 0, 1, true),
        ("noop", 0, 0, true),
        ("unsubscribed", 0, 1, false),
        ("overflow", u64::MAX, 1, true),
    ] {
        let mut doc: serde_json::Value = serde_json::from_str(DEMO).unwrap();
        doc["state"]["count"] = json!(initial);
        doc["root"]["children"][3]["onClick"]["value"] = json!(increment);
        if !subscribed {
            doc["root"]["children"][2]["text"] = json!("Unsubscribed count");
        }
        let mut app = input_app(doc);
        let blank = input_pixels(&mut app);
        app.pointer.position = Some((0.0, 0.0));
        assert!(!app.pointer.update_hit(&app.view, &app.engine, 1.0));
        assert!(
            !app.mouse_input(ElementState::Pressed),
            "{name}: empty-space press"
        );
        assert!(
            !app.mouse_input(ElementState::Released),
            "{name}: empty-space release"
        );
        assert_eq!(blank, input_pixels(&mut app));

        let button = app.engine.find("increment-button").unwrap();
        let center = app.view.rects[&button].center();
        app.pointer.position = Some((center.x, center.y));
        assert!(app.pointer.update_hit(&app.view, &app.engine, 1.0));
        assert!(!app.pointer.update_hit(&app.view, &app.engine, 1.0));
        let hovered = input_pixels(&mut app);
        assert_ne!(blank, hovered);
        assert!(
            app.mouse_input(ElementState::Pressed),
            "{name}: pressed feedback"
        );
        assert!(
            !app.mouse_input(ElementState::Pressed),
            "{name}: repeated press"
        );
        assert_ne!(hovered, input_pixels(&mut app));
        assert!(
            app.mouse_input(ElementState::Released),
            "{name}: released feedback"
        );
        let released = input_pixels(&mut app);
        if name == "visible" {
            assert_ne!(hovered, released);
        } else {
            assert_eq!(
                hovered, released,
                "{name}: only temporary pressed feedback changed"
            );
        }
        assert_eq!(
            app.engine.state("count"),
            Some(&json!(initial.checked_add(increment).unwrap_or(initial)))
        );
        assert!(
            !app.mouse_input(ElementState::Released),
            "{name}: duplicate release"
        );
        assert!(app.pointer.clear(), "hover clearing repaints");
        assert!(
            !app.pointer.clear(),
            "repeated focus loss/leave is visually unchanged"
        );
    }
}

#[test]
fn cancelled_presses_do_not_activate_or_repaint_after_feedback_is_gone() {
    let mut app = input_app(serde_json::from_str(DEMO).unwrap());
    let button = app.engine.find("increment-button").unwrap();
    let center = app.view.rects[&button].center();
    app.pointer.position = Some((center.x, center.y));
    app.pointer.update_hit(&app.view, &app.engine, 1.0);
    assert!(app.mouse_input(ElementState::Pressed));
    app.pointer.position = Some((0.0, 0.0));
    assert!(app.pointer.update_hit(&app.view, &app.engine, 1.0));
    assert!(
        !app.mouse_input(ElementState::Released),
        "dragging off already removed the pressed appearance"
    );
    app.pointer.position = Some((center.x, center.y));
    app.pointer.update_hit(&app.view, &app.engine, 1.0);
    assert!(app.mouse_input(ElementState::Pressed));
    assert!(
        app.pointer.clear(),
        "focus loss/leave clears pressed feedback"
    );
    assert!(!app.mouse_input(ElementState::Released));
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
    assert_eq!(app.engine.metrics().state_write_count, 0);
}

#[test]
fn native_input_dispatch_cancels_keyboard_activation_on_blur_wheel_and_pointer_focus_changes() {
    use winit::keyboard::{ModifiersState, NamedKey};
    let mut app = input_app(serde_json::from_str(DEMO).unwrap());
    let button = app.engine.find("increment-button").unwrap();
    app.view.set_focus(&app.engine, Some(button), true);
    assert!(app.keyboard_input(
        &Key::Named(NamedKey::Space),
        None,
        ElementState::Pressed,
        false
    ));
    app.view.input.modifiers = ModifiersState::SHIFT;
    assert!(app.clear_input());
    assert!(!app.clear_input());
    assert!(app.view.input.modifiers.is_empty());
    assert!(!app.keyboard_input(
        &Key::Named(NamedKey::Space),
        None,
        ElementState::Released,
        false
    ));
    app.view.set_focus(&app.engine, Some(button), true);
    app.keyboard_input(
        &Key::Named(NamedKey::Enter),
        None,
        ElementState::Pressed,
        false,
    );
    app.pointer.position = Some((0.0, 0.0));
    assert!(app.mouse_input(ElementState::Pressed));
    assert!(!app.keyboard_input(
        &Key::Named(NamedKey::Enter),
        None,
        ElementState::Released,
        false
    ));
    app.view.sync(&mut app.engine, 720.0, 100.0).unwrap();
    app.view.set_focus(&app.engine, Some(button), true);
    app.keyboard_input(
        &Key::Named(NamedKey::Enter),
        None,
        ElementState::Pressed,
        false,
    );
    assert!(app.mouse_wheel(MouseScrollDelta::LineDelta(0.0, -1.0), 1.0));
    assert!(!app.keyboard_input(
        &Key::Named(NamedKey::Enter),
        None,
        ElementState::Released,
        false
    ));
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
    assert_eq!(app.engine.metrics().state_write_count, 0);
}

#[test]
fn keyboard_noop_and_failed_actions_clear_pressed_pixels_without_state_writes() {
    use winit::keyboard::NamedKey;
    for (initial, increment) in [(0, 0), (u64::MAX, 1)] {
        let mut document: serde_json::Value = serde_json::from_str(DEMO).unwrap();
        document["state"]["count"] = json!(initial);
        document["root"]["children"][3]["onClick"]["value"] = json!(increment);
        let mut app = input_app(document);
        app.view
            .set_focus(&app.engine, app.engine.find("increment-button"), true);
        let before = input_pixels(&mut app);
        assert!(app.keyboard_input(
            &Key::Named(NamedKey::Space),
            None,
            ElementState::Pressed,
            false
        ));
        assert_ne!(before, input_pixels(&mut app));
        assert!(app.keyboard_input(
            &Key::Named(NamedKey::Space),
            None,
            ElementState::Released,
            false
        ));
        assert_eq!(before, input_pixels(&mut app));
        assert_eq!(app.engine.state("count"), Some(&json!(initial)));
        assert_eq!(app.engine.metrics().state_write_count, 0);
    }
}
