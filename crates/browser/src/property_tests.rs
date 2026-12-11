use super::*;
use crate::render::CpuBackend;
use json_browser_protocol::{Node, parse};
use serde_json::json;
use winit::{
    event::ElementState,
    keyboard::{Key, NamedKey},
};

fn demo() -> (Engine, View) {
    let mut engine = Engine::new(
        parse(
            include_str!("../tests/fixtures/task-manager-m62.json"),
            "task-manager.json",
        )
        .unwrap(),
    )
    .unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    (engine, view)
}

#[test]
fn hide_show_retains_nodes_contexts_cancels_focus_and_clamps_scroll_without_shaping() {
    let (mut engine, mut view) = demo();
    let ids = view.ids.clone();
    let first = engine.find("first-task").unwrap();
    let first_title = engine.find("first-title").unwrap();
    let toggle = engine.find("toggle-first").unwrap();
    engine.write_state("firstDone", json!(true)).unwrap();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    view.set_focus(&engine, Some(toggle), true);
    view.reveal_control(toggle);
    view.keyboard_input(
        &mut engine,
        &Key::Named(NamedKey::Space),
        None,
        ElementState::Pressed,
        false,
    )
    .unwrap();
    let center = view.rects[&toggle].center();
    let mut pointer = PointerInput {
        position: Some((center.x, center.y - view.scroll_y())),
        ..Default::default()
    };
    pointer.update_hit(&view, &engine, 1.0);
    pointer.press();
    let shapes: Vec<_> = view
        .order
        .iter()
        .filter_map(|id| view.text(*id).map(|t| (*id, t.shape_count)))
        .collect();
    engine.write_state("hideCompleted", json!(true)).unwrap();
    let text_changed = engine.pending_work().text_measure.clone();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    pointer.update_hit(&view, &engine, 1.0);
    assert!(view.input.focused.is_none() && view.input.held.is_none());
    assert!(pointer.pressed.is_none());
    assert_eq!(pointer.release(), None);
    for id in [first, first_title, toggle] {
        assert!(!view.rects.contains_key(&id));
        assert!(view.ids.contains_key(&id));
    }
    for (id, count) in shapes {
        assert_eq!(
            view.text(id).unwrap().shape_count,
            count + u64::from(text_changed.contains(&id))
        );
    }
    assert_eq!(
        engine.click(toggle).unwrap(),
        json_browser_engine::MutationResult::default()
    );
    engine
        .write_state("firstTitle", json!("Hidden updated title"))
        .unwrap();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    let updated_shapes = view.text(first_title).unwrap().shape_count;
    engine.write_state("secondDone", json!(true)).unwrap();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    assert!(
        !view
            .rects
            .contains_key(&engine.find("second-task").unwrap())
    );
    assert!(
        view.rects
            .contains_key(&engine.find("empty-tasks").unwrap())
    );
    assert!(view.scroll_y() <= view.max_scroll_y());
    engine.write_state("hideCompleted", json!(false)).unwrap();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    assert_eq!(view.ids, ids);
    assert!(view.rects.contains_key(&first_title));
    assert_eq!(view.text(first_title).unwrap().shape_count, updated_shapes);
    assert_eq!(
        engine.node(first_title).unwrap().text.as_deref(),
        Some("Hidden updated title")
    );
    assert_eq!(engine.metrics().nodes_removed, 0);
    assert!(view.input.focused.is_none(), "show does not restore focus");
}

#[test]
fn paint_only_properties_keep_geometry_and_shaping_and_disabled_controls_skip_input() {
    let doc = json!({"version":1,"title":"Paint only","state":{"flag":true,"count":0,"text":"value"},"root":{"type":"container","layout":{"gap":14,"padding":20},"children":[
        {"id":"label","type":"text","text":"Unchanged text","bindings":{"color":["if",{"state":"flag"},"#112233","#EE3344"]}},
        {"id":"button","type":"button","text":"Add","onClick":{"action":"add","path":"count","value":1},"bindings":{"enabled":{"state":"flag"},"background":["if",{"state":"flag"},"#2255CC","#55AA22"]}},
        {"id":"input","type":"input","value":{"state":"text"},"bindings":{"enabled":{"state":"flag"}}}
    ]}});
    let mut engine = Engine::new(parse(&doc.to_string(), "paint.json").unwrap()).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 320.0, 240.0).unwrap();
    let ids = view.ids.clone();
    let rects = view.rects.clone();
    let metrics = view.metrics;
    let mut renderer = CpuBackend::new();
    let before = renderer
        .render(&view, &engine, (320, 240), 1.0, None, None)
        .unwrap()
        .clone();
    let button = engine.find("button").unwrap();
    view.set_focus(&engine, Some(button), true);
    view.keyboard_input(
        &mut engine,
        &Key::Named(NamedKey::Enter),
        None,
        ElementState::Pressed,
        false,
    )
    .unwrap();
    engine.write_state("flag", json!(false)).unwrap();
    assert_eq!(
        engine
            .metrics()
            .nodes_with_changed_computed_properties
            .len(),
        3,
        "multiple property changes deduplicate target nodes"
    );
    view.sync(&mut engine, 320.0, 240.0).unwrap();
    assert!(view.input.focused.is_none());
    assert!(
        !view
            .keyboard_input(
                &mut engine,
                &Key::Named(NamedKey::Enter),
                None,
                ElementState::Released,
                false
            )
            .unwrap()
    );
    let after = renderer
        .render(&view, &engine, (320, 240), 1.0, None, None)
        .unwrap();
    assert_ne!(before.data_as_u8_slice(), after.data_as_u8_slice());
    assert_eq!(view.metrics, metrics);
    assert_eq!(view.rects, rects);
    assert_eq!(view.ids, ids);
    assert_eq!(
        view.text(engine.find("label").unwrap())
            .unwrap()
            .shape_count,
        1
    );
    let p = rects[&button].center();
    assert_eq!(view.hit_test(&engine, (p.x, p.y), 1.0), None);
    assert!(!view.focus_step(&engine, false));
    assert_eq!(engine.state("count"), Some(&json!(0)));
}

#[test]
fn notes_visibility_clears_edit_focus_and_removal_releases_hidden_text_contexts() {
    let (mut engine, mut view) = demo();
    let section = engine.find("first-notes-section").unwrap();
    let input = engine.find("first-notes").unwrap();
    assert!(!view.rects.contains_key(&input));
    engine.write_state("showNotes", json!(true)).unwrap();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    view.set_focus(&engine, Some(input), true);
    view.reveal_control(input);
    engine.write_state("showNotes", json!(false)).unwrap();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    assert!(view.input.focused.is_none());
    assert!(!view.rects.contains_key(&input));
    let layout_id = view.ids[&input];
    engine.remove_subtree(section).unwrap();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    assert!(!view.ids.contains_key(&input));
    assert!(view.tree.get_node_context(layout_id).is_none());
    let source:Node = serde_json::from_value(json!({"id":"first-notes","type":"input","value":{"state":"firstNotes"},"bindings":{"visible":false}})).unwrap();
    let new = engine
        .append_child(engine.find("first-task").unwrap(), source)
        .unwrap();
    view.sync(&mut engine, 720.0, 420.0).unwrap();
    assert_ne!(new, input);
    assert!(!view.rects.contains_key(&new));
    assert!(view.input.focused.is_none());
}

#[test]
fn initially_hidden_root_can_show_with_stable_ids_and_no_text_reshaping() {
    let doc = json!({"version":1,"title":"Hidden root","state":{"shown":false,"count":0},"root":{"type":"container","layout":{"padding":80},"bindings":{"visible":{"state":"shown"}},"children":[{"id":"button","type":"button","text":"Add","onClick":{"action":"add","path":"count","value":1}}]}});
    let mut engine = Engine::new(parse(&doc.to_string(), "root.json").unwrap()).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 320.0, 100.0).unwrap();
    let ids = view.ids.clone();
    assert!(view.rects.is_empty());
    assert_eq!(view.max_scroll_y(), 0.0);
    let mut renderer = CpuBackend::new();
    let hidden = renderer
        .render(&view, &engine, (320, 100), 1.0, None, None)
        .unwrap()
        .clone();
    engine.write_state("shown", json!(true)).unwrap();
    view.sync(&mut engine, 320.0, 100.0).unwrap();
    assert_eq!(view.ids, ids);
    let button = engine.find("button").unwrap();
    assert_eq!(view.text(button).unwrap().shape_count, 1);
    assert!(view.scroll_by(10_000.0));
    assert!(view.scroll_y() > 0.0);
    let shown = renderer
        .render(&view, &engine, (320, 100), 1.0, None, None)
        .unwrap();
    assert_ne!(hidden.data_as_u8_slice(), shown.data_as_u8_slice());
    engine.write_state("shown", json!(false)).unwrap();
    view.sync(&mut engine, 320.0, 100.0).unwrap();
    assert_eq!(view.scroll_y(), 0.0);
    assert_eq!(view.max_scroll_y(), 0.0);
    let restored = renderer
        .render(&view, &engine, (320, 100), 1.0, None, None)
        .unwrap();
    assert_eq!(hidden.data_as_u8_slice(), restored.data_as_u8_slice());
}

#[test]
fn responsive_grid_reflows_in_place_and_images_reserve_proportional_height() {
    let source = json!({"version":1,"title":"Responsive","root":{
    "type":"container","layout":{"direction":"grid","columns":[2,1],"stackAt":600,"gap":12,"maxWidth":900},
    "children":[
      {"type":"container","children":[{"type":"text","id":"title","text":"Headline",
        "style":{"fluidFontSize":{"min":24,"max":60,"viewportPercent":6}}}]},
      {"type":"container","children":[{"type":"image","id":"photo","source":"photo.png","width":300,"height":200,"responsive":true},
                                      {"type":"text","id":"caption","text":"Caption"}]}
    ]}});
    let mut engine = Engine::new(parse(&source.to_string(), "grid").unwrap()).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    let ids = view.ids.clone();
    let photo = engine.find("photo").unwrap();
    let caption = engine.find("caption").unwrap();
    let title = engine.find("title").unwrap();
    for (width, expected_width, left) in [
        (1200., 296., 754.),
        (600., 600., 0.),
        (360., 360., 0.),
        (320., 320., 0.),
        (1200., 296., 754.),
    ] {
        view.sync(&mut engine, width, 800.).unwrap();
        let image = view.rects[&photo];
        assert!(
            (image.width() - expected_width).abs() < 0.1,
            "{width}: {image:?}"
        );
        assert!(
            (image.height() - expected_width * 2. / 3.).abs() < 0.1,
            "{width}: {image:?}"
        );
        assert!((image.x0 - left).abs() < 0.1, "{width}: {image:?}");
        assert!(view.rects[&caption].y0 >= image.y1 - 0.1);
        assert_eq!(view.ids, ids);
        assert_eq!(view.text(caption).unwrap().shape_count, 1);
        if width == 320. {
            assert_eq!(view.text(title).unwrap().shape_count, 4);
        }
        if width <= 600. {
            assert!(image.y0 >= view.rects[&title].y1 - 0.1);
        }
    }
}

#[test]
fn invalid_responsive_layout_and_font_are_rejected() {
    for layout in [
        json!({"direction":"grid","columns":[]}),
        json!({"direction":"grid","columns":[1,-2]}),
        json!({"direction":"grid","columns":[1],"stackAt":0}),
        json!({"columns":[1]}),
        json!({"maxWidth":0}),
    ] {
        let doc = json!({"version":1,"title":"Invalid","root":{"type":"container","layout":layout,"children":[]}});
        assert!(parse(&doc.to_string(), "grid").is_err());
    }
    let doc = json!({"version":1,"title":"Invalid","root":{"type":"text","text":"Bad",
        "style":{"fluidFontSize":{"min":80,"max":24,"viewportPercent":6}}}});
    assert!(parse(&doc.to_string(), "fluid font").is_err());
}
