use super::*;
use crate::{App, render::CpuBackend};
use crate::{BrowserBar, History};
use json_browser_protocol::{Node, parse};
use serde_json::json;
use winit::{dpi::PhysicalPosition, event::MouseScrollDelta};

fn document() -> (Engine, View) {
    let mut engine = Engine::new(
        parse(
            include_str!("../../../examples/scrolling.json"),
            "scrolling.json",
        )
        .unwrap(),
    )
    .unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 400.0, 160.0).unwrap();
    (engine, view)
}

#[test]
fn scrolling_preserves_state_bindings_geometry_layout_ids_and_shaping() {
    let (mut engine, mut view) = document();
    let ids = view.ids.clone();
    let rects = view.rects.clone();
    let order = view.order.clone();
    let engine_metrics = format!("{:?}", engine.metrics());
    let metrics = view.metrics;
    let shapes: Vec<_> = view
        .order
        .iter()
        .filter_map(|id| view.text(*id).map(|t| (*id, t.shape_count)))
        .collect();
    assert!(view.max_scroll_y() > 160.0);
    for delta in [40.0, 0.5, -0.25, 1e6, -1e6, 25.0] {
        assert!(view.scroll_by(delta));
        view.sync(&mut engine, 400.0, 160.0).unwrap();
        assert_eq!(view.ids, ids);
        assert_eq!(view.rects, rects);
        assert_eq!(view.order, order);
        assert_eq!(view.metrics, metrics);
        assert_eq!(format!("{:?}", engine.metrics()), engine_metrics);
        assert_eq!(engine.state("count"), Some(&json!(0)));
        for (id, count) in &shapes {
            assert_eq!(view.text(*id).unwrap().shape_count, *count);
        }
    }
    assert!(!view.scroll_by(f64::NAN));
    assert!(!view.scroll_by(f64::INFINITY));
    assert!(!view.scroll_by(0.0));
}

#[test]
fn clamping_tracks_resize_wrapping_append_remove_and_changed_text() {
    let (mut engine, mut view) = document();
    view.scroll_by(1e6);
    assert_eq!(view.scroll_y(), view.max_scroll_y());
    let passes = view.metrics.layout_pass_count;
    view.sync(&mut engine, 400.0, 240.0).unwrap();
    assert_eq!(view.scroll_y(), view.max_scroll_y());
    assert_eq!(
        view.metrics.layout_pass_count, passes,
        "height alone does not affect document layout"
    );
    let before = view.max_scroll_y();
    view.sync(&mut engine, 200.0, 160.0).unwrap();
    assert!(view.max_scroll_y() > before);
    assert!(view.scroll_y() <= view.max_scroll_y());
    view.scroll_by(1e6);
    view.sync(&mut engine, 700.0, 160.0).unwrap();
    assert_eq!(
        view.scroll_y(),
        view.max_scroll_y(),
        "width reflow shrinks the scroll range"
    );

    let root = engine.root();
    let added: Node =
        serde_json::from_value(json!({"type":"text", "text":"Extra content ".repeat(100)}))
            .unwrap();
    let id = engine.append_child(root, added).unwrap();
    let offset = view.scroll_y();
    view.sync(&mut engine, 700.0, 160.0).unwrap();
    assert_eq!(
        view.scroll_y(),
        offset,
        "append preserves the offset, without auto-follow"
    );
    view.scroll_by(1e6);
    engine.remove_subtree(id).unwrap();
    view.sync(&mut engine, 700.0, 160.0).unwrap();
    assert_eq!(view.scroll_y(), view.max_scroll_y());
    assert!(!view.rects.contains_key(&id));

    // Changing a bound paragraph can shrink content without any structural edit.
    let tail = engine.find("tail").unwrap();
    let bound: Node =
        serde_json::from_value(json!({"type":"text", "text":{"state":"copy"}})).unwrap();
    engine.append_child(tail, bound).unwrap();
    engine
        .write_state("copy", json!("Long content ".repeat(100)))
        .unwrap();
    view.sync(&mut engine, 700.0, 160.0).unwrap();
    view.scroll_by(1e6);
    engine.write_state("copy", json!("Short")).unwrap();
    view.sync(&mut engine, 700.0, 160.0).unwrap();
    assert_eq!(view.scroll_y(), view.max_scroll_y());
    engine.remove_subtree(tail).unwrap();
    view.sync(&mut engine, 700.0, 160.0).unwrap();
    assert_eq!(view.scroll_y(), view.max_scroll_y());
    view.sync(&mut engine, 700.0, 3000.0).unwrap();
    assert_eq!(view.scroll_y(), 0.0);
    assert!(!view.scroll_by(40.0));
    view.sync(&mut engine, 0.0, 0.0).unwrap();
    assert!(!view.scroll_by(40.0));
    assert_eq!(view.hit_test(&engine, (0.0, 0.0), 1.0), None);
}

#[test]
fn scrolled_hit_testing_respects_dpi_partial_clipping_and_pointer_activation() {
    let (mut engine, mut view) = document();
    let button = engine.find("bottom-button").unwrap();
    let rect = view.rects[&button];
    assert_eq!(
        view.hit_test(&engine, (rect.center().x, rect.center().y), 1.0),
        None
    );
    assert!(view.scroll_by(rect.y0 + 5.0));
    for scale in [1.0, 1.25, 2.0] {
        let x = rect.center().x * scale;
        assert_eq!(
            view.hit_test(&engine, (x, 2.0 * scale), scale),
            Some(button)
        );
        assert_eq!(view.hit_test(&engine, (x, -scale), scale), None);
        assert_eq!(view.hit_test(&engine, (x, 160.0 * scale), scale), None);
        assert_eq!(view.hit_test(&engine, (400.0 * scale, 0.0), scale), None);
    }
    let mut pointer = PointerInput {
        position: Some((rect.center().x, 2.0)),
        ..Default::default()
    };
    pointer.update_hit(&view, &engine, 1.0);
    pointer.press();
    let activated = pointer.release().unwrap();
    assert_eq!(activated, button);
    engine.click(activated).unwrap();
    view.sync(&mut engine, 400.0, 160.0).unwrap();
    assert_eq!(engine.state("count"), Some(&json!(1)));
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        1
    );
}

#[test]
fn wheel_and_trackpad_deltas_refresh_hover_cancel_press_and_skip_clamped_redraws() {
    let (engine, view) = document();
    let mut app = App {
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
        clipboard: crate::clipboard::Clipboard::default(),
        clipboard_status: None,
        history: History::new(None),
        bar: BrowserBar::new().unwrap(),
        bar_focus: false,
        tab_command: None,
    };
    let top = app.engine.find("top-button").unwrap();
    let center = app.view.rects[&top].center();
    app.pointer.position = Some((center.x, center.y));
    app.pointer.update_hit(&app.view, &app.engine, 1.0);
    app.pointer.press();
    assert_eq!(app.pointer.pressed, Some(top));
    assert!(!app.mouse_wheel(MouseScrollDelta::LineDelta(0.0, 1.0), 1.0));
    assert_eq!(app.pointer.pressed, Some(top));
    assert!(app.mouse_wheel(MouseScrollDelta::LineDelta(0.0, -1.0), 1.0));
    assert_eq!(app.view.scroll_y(), 40.0);
    assert_eq!(app.pointer.pressed, None);
    assert_ne!(app.pointer.hovered, Some(top));
    assert_eq!(app.pointer.release(), None);
    app.pointer.position = Some((center.x * 2.0, center.y * 2.0));
    assert!(app.mouse_wheel(
        MouseScrollDelta::PixelDelta(PhysicalPosition::new(0.0, -1.0)),
        2.0
    ));
    assert_eq!(
        app.view.scroll_y(),
        40.5,
        "physical pixel deltas retain subpixel precision"
    );
    assert!(app.mouse_wheel(
        MouseScrollDelta::PixelDelta(PhysicalPosition::new(0.0, 81.0)),
        2.0
    ));
    assert_eq!(app.view.scroll_y(), 0.0);
    assert_eq!(app.pointer.hovered, Some(top));
    assert!(!app.mouse_wheel(MouseScrollDelta::LineDelta(1.0, 0.0), 1.0));
    app.mouse_wheel(MouseScrollDelta::LineDelta(0.0, -1e6), 1.0);
    assert_eq!(app.view.scroll_y(), app.view.max_scroll_y());
    assert!(!app.mouse_wheel(MouseScrollDelta::LineDelta(0.0, -1.0), 1.0));
    assert_eq!(app.engine.metrics().state_write_count, 0);
}

#[test]
fn vello_scrolls_backgrounds_and_glyphs_with_viewport_clipping() {
    let (engine, mut view) = document();
    let mut renderer = CpuBackend::new();
    let metrics = view.metrics;
    // Render into a larger target to prove the logical viewport clip is explicit.
    let before = renderer
        .render(&view, &engine, (500, 200), 1.0, None, None)
        .unwrap()
        .clone();
    let button = engine.find("bottom-button").unwrap();
    view.scroll_by(view.rects[&button].y0 + 5.0);
    let after = renderer
        .render(&view, &engine, (500, 200), 1.0, None, None)
        .unwrap()
        .clone();
    assert_ne!(before.data_as_u8_slice(), after.data_as_u8_slice());
    let pixel = after.sample((view.rects[&button].x0 + 15.0) as u16, 1);
    assert!(
        pixel.b > pixel.r,
        "partially clipped button background moves with the viewport"
    );
    let rect = view.rects[&button];
    let white_pixels = (5..(rect.height() as u16 - 15))
        .flat_map(|y| (rect.x0 as u16 + 10..rect.x1 as u16 - 10).map(move |x| (x, y)))
        .filter(|(x, y)| {
            let p = after.sample(*x, *y);
            p.r > 240 && p.g > 240 && p.b > 240
        })
        .count();
    assert!(
        white_pixels > 10,
        "button glyphs move into the viewport with their background"
    );
    for y in 0..200 {
        for x in 0..500 {
            if x >= 400 || y >= 160 {
                let p = after.sample(x, y);
                assert_eq!(
                    (p.r, p.g, p.b),
                    (248, 249, 252),
                    "outside viewport at {x}, {y}"
                );
            }
        }
    }
    assert_eq!(view.metrics, metrics);
    assert_eq!(renderer.metrics.frames_rendered, 2);
    assert_eq!(
        renderer.metrics.nodes_visited_for_last_frame,
        engine.nodes().count()
    );
    assert!(renderer.metrics.nodes_painted_for_last_frame > 0);
    // Equivalent physical coordinates at 2x DPI land on the same background.
    let scaled = renderer
        .render(&view, &engine, (800, 320), 2.0, None, None)
        .unwrap();
    let p = scaled.sample(((view.rects[&button].x0 + 15.0) * 2.0) as u16, 2);
    assert!(p.b > p.r);
    view.scroll_by(-1e6);
    let restored = renderer
        .render(&view, &engine, (500, 200), 1.0, None, None)
        .unwrap();
    assert_eq!(before.data_as_u8_slice(), restored.data_as_u8_slice());
}
