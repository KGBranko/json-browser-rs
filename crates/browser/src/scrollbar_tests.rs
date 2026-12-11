use crate::{
    App,
    reload_tests::{self, DocumentFile},
};
use serde_json::json;
use winit::{
    event::ElementState,
    keyboard::{Key, ModifiersState, NamedKey},
};

fn app() -> App {
    let doc = serde_json::from_str(include_str!("../../../examples/scrolling.json")).unwrap();
    let file = DocumentFile::new(&doc);
    let mut app = reload_tests::app(Some(file.0.clone()));
    app.sync_views(400.0, 240.0).unwrap();
    app
}

fn key(app: &mut App, key: NamedKey) -> bool {
    app.keyboard_input(&Key::Named(key), None, ElementState::Pressed, false)
}

#[test]
fn middle_click_scrolls_from_a_fixed_anchor_and_sleeps_when_idle() {
    use std::time::{Duration, Instant};
    let mut app = app();
    let anchor = app.view.viewport_rect().center();
    app.pointer.position = Some((anchor.x, 0.0));
    assert!(!app.start_autoscroll(1.0)); // browser chrome
    app.pointer.position = Some((anchor.x, anchor.y));
    assert!(app.start_autoscroll(1.0));
    let now = Instant::now();
    app.pointer.position = Some((anchor.x + 30.0, anchor.y + 6.0));
    assert!(app.autoscroll_wake(now).is_none());
    app.pointer.position = Some((anchor.x, anchor.y + 28.0));
    let tick = app.autoscroll_wake(now).unwrap();
    assert_eq!(app.view.scroll_y(), 0.0);
    let next = app.autoscroll_wake(tick).unwrap();
    let slow = app.view.scroll_y();
    assert!(slow > 0.0);
    app.pointer.position = Some((anchor.x, anchor.y + 68.0));
    let next = app.autoscroll_wake(next).unwrap();
    assert!(app.view.scroll_y() - slow > 2.0 * slow);
    app.pointer.position = Some((anchor.x, anchor.y - 100.0));
    app.autoscroll_wake(next + Duration::from_secs(3));
    assert_eq!(app.view.scroll_y(), 0.0);
    assert!(app.autoscroll_wake(next + Duration::from_secs(4)).is_none());
    assert!(key(&mut app, NamedKey::Escape));
    assert!(app.view.autoscroll.is_none());
    app.sync_views(400.0, 3000.0).unwrap();
    app.pointer.position = Some((anchor.x, anchor.y));
    assert!(!app.start_autoscroll(1.0)); // document fits
}

#[test]
fn proportional_thumb_scales_clamps_and_never_overlaps_document_hits() {
    let mut app = app();
    let (track, thumb) = app.view.scrollbar_geometry().unwrap();
    assert_eq!(track.width(), 16.0);
    assert_eq!(track.x0, app.view.viewport_rect().x1);
    assert_eq!(track.y0, app.view.origin_y);
    assert!(thumb.height() >= 28.0);
    assert_eq!(thumb.y0, track.y0);
    assert!(
        app.view
            .hit_test(
                &app.engine,
                (track.center().x * 2.0, track.center().y * 2.0),
                2.0
            )
            .is_none()
    );
    app.scroll_document(f64::MAX);
    let (_, bottom) = app.view.scrollbar_geometry().unwrap();
    assert!((bottom.y1 - track.y1).abs() < 1e-8);
    app.sync_views(400.0, 3000.0).unwrap();
    assert!(app.view.scrollbar_geometry().is_none());
    assert_eq!(app.view.scroll_y(), 0.0);
    assert_eq!(app.view.outer_rect().width(), 400.0);
    app.sync_views(400.0, 240.0).unwrap();
    app.engine
        .write_state("copy", json!("Long content ".repeat(500)))
        .unwrap();
    let paragraph = serde_json::from_value(json!({"type":"text","text":{"state":"copy"}})).unwrap();
    app.engine
        .append_child(app.engine.root(), paragraph)
        .unwrap();
    app.sync_views(400.0, 240.0).unwrap();
    let (_, tiny) = app.view.scrollbar_geometry().unwrap();
    assert_eq!(tiny.height(), 28.0);
    app.sync_views(8.0, 0.0).unwrap();
    assert!(app.view.scrollbar_geometry().is_none());
}

#[test]
fn drag_and_track_preserve_ids_bindings_layout_shapes_and_cancel_activation() {
    let mut app = app();
    let ids = app.view.ids.clone();
    let rects = app.view.rects.clone();
    let metrics = app.view.metrics;
    let engine_metrics = format!("{:?}", app.engine.metrics());
    let shapes: Vec<_> = app
        .view
        .order
        .iter()
        .filter_map(|id| app.view.text(*id).map(|t| (*id, t.shape_count)))
        .collect();
    let (_, thumb) = app.view.scrollbar_geometry().unwrap();
    let scale = 1.5;
    let physical = (thumb.center().x * scale, thumb.center().y * scale);
    // Exercise View's scaled native input route; App has no native window here.
    assert!(
        app.view
            .scrollbar_input(Some(physical), scale, ElementState::Pressed)
    );
    assert!(app.view.scrollbar_move(Some((physical.0, 10000.0)), scale));
    assert_eq!(app.view.scroll_y(), app.view.max_scroll_y());
    assert!(
        app.view
            .scrollbar_input(Some((20.0, 40.0)), scale, ElementState::Released)
    );
    assert!(!app.view.scrollbar_move(Some(physical), scale));
    let (track, _) = app.view.scrollbar_geometry().unwrap();
    app.pointer.position = Some((track.center().x, track.y0 + 1.0));
    app.pointer.pressed = app.engine.find("top-button");
    assert!(app.mouse_input(ElementState::Pressed));
    assert!(app.view.scroll_y() < app.view.max_scroll_y());
    assert!(app.pointer.pressed.is_none());
    app.pointer.position = Some((40.0, app.view.origin_y + 20.0));
    assert!(app.mouse_input(ElementState::Released));
    app.sync_views(400.0, 240.0).unwrap();
    assert_eq!(app.view.ids, ids);
    assert_eq!(app.view.rects, rects);
    assert_eq!(app.view.metrics, metrics);
    assert_eq!(format!("{:?}", app.engine.metrics()), engine_metrics);
    for (id, count) in shapes {
        assert_eq!(app.view.text(id).unwrap().shape_count, count);
    }
}

#[test]
fn capture_cancels_on_focus_loss_replacement_and_content_removal() {
    let mut app = app();
    let (_, thumb) = app.view.scrollbar_geometry().unwrap();
    app.pointer.position = Some((thumb.center().x, thumb.center().y));
    app.mouse_input(ElementState::Pressed);
    assert!(app.clear_input());
    assert!(app.view.scrollbar_capture.is_none());
    app.pointer.position = Some((thumb.center().x, thumb.center().y));
    app.mouse_input(ElementState::Pressed);
    let doc =
        json!({"version":1,"title":"Replacement","root":{"type":"text","text":"Replacement"}});
    let file = DocumentFile::new(&doc);
    app.navigate(file.0.to_str().unwrap()).unwrap();
    assert!(app.view.scrollbar_capture.is_none());
    assert_eq!(app.view.scroll_y(), 0.0);
    assert_eq!(app.view.outer_rect().width(), 400.0);
    let mut app = self::app();
    let (_, thumb) = app.view.scrollbar_geometry().unwrap();
    app.pointer.position = Some((thumb.center().x, thumb.center().y));
    app.mouse_input(ElementState::Pressed);
    let children = app.engine.node(app.engine.root()).unwrap().children.clone();
    for id in children {
        app.engine.remove_subtree(id).unwrap();
    }
    app.sync_views(400.0, 240.0).unwrap();
    assert!(app.view.scrollbar_geometry().is_none());
    assert!(!app.drag_scrollbar(1.0));
    app.pointer.position = Some((10.0, app.view.origin_y + 20.0));
    assert!(app.mouse_input(ElementState::Released));
    assert!(app.view.scrollbar_capture.is_none());
}

#[test]
fn page_keys_keep_control_precedence_and_preserve_engine_work() {
    let mut app = app();
    let metrics = format!("{:?}", app.engine.metrics());
    assert!(key(&mut app, NamedKey::PageDown));
    assert_eq!(app.view.scroll_y(), app.view.page_step());
    assert!(key(&mut app, NamedKey::PageUp));
    assert_eq!(app.view.scroll_y(), 0.0);
    assert!(key(&mut app, NamedKey::End));
    assert_eq!(app.view.scroll_y(), app.view.max_scroll_y());
    assert!(key(&mut app, NamedKey::Home));
    assert_eq!(format!("{:?}", app.engine.metrics()), metrics);
    app.view.input.modifiers = ModifiersState::CONTROL;
    assert!(!key(&mut app, NamedKey::End));
    assert_eq!(app.view.scroll_y(), 0.0);
    app.view.input.modifiers = ModifiersState::empty();
    let field: json_browser_protocol::Node =
        serde_json::from_value(json!({"type":"textarea","id":"editor","value":{"state":"copy"}}))
            .unwrap();
    let root = app.engine.root();
    let editor = app.engine.append_child(root, field).unwrap();
    app.sync_views(400.0, 240.0).unwrap();
    app.view.set_focus(&app.engine, Some(editor), true);
    // A no-op caret Home still belongs to the editor, not the document.
    app.scroll_document(f64::MAX);
    let offset = app.view.scroll_y();
    key(&mut app, NamedKey::Home);
    assert_eq!(app.view.scroll_y(), offset);
    assert_eq!(app.view.input.focused, Some(editor));
    // The address editor likewise owns End, while PageUp remains document navigation.
    app.bar_focus = true;
    let address = app.bar.engine.find("address").unwrap();
    app.bar.view.set_focus(&app.bar.engine, Some(address), true);
    key(&mut app, NamedKey::End);
    assert_eq!(app.view.scroll_y(), offset);
    assert!(key(&mut app, NamedKey::PageUp));
}

#[test]
fn select_boundary_and_popup_keys_never_fall_through_to_document_navigation() {
    let file = DocumentFile::new(
        &serde_json::from_str(include_str!("../../../examples/controls.json")).unwrap(),
    );
    let mut app = reload_tests::app(Some(file.0.clone()));
    app.sync_views(400.0, 240.0).unwrap();
    let select = app.engine.find("priority").unwrap();
    app.view.set_focus(&app.engine, Some(select), true);
    app.view.reveal_control(select);
    let offset = app.view.scroll_y();
    key(&mut app, NamedKey::Home);
    assert_eq!(app.engine.state("priority"), Some(&json!("low")));
    assert_eq!(app.view.scroll_y(), offset);
    key(&mut app, NamedKey::End);
    assert_eq!(app.engine.state("priority"), Some(&json!("high")));
    assert_eq!(app.view.scroll_y(), offset);
    app.view.activate_control(&mut app.engine, select).unwrap();
    assert!(app.view.select_popup.is_some());
    assert!(!key(&mut app, NamedKey::PageDown));
    assert_eq!(app.view.scroll_y(), offset);
    assert!(app.view.select_popup.is_some());
}

#[test]
fn scrollbar_paints_in_viewport_space_after_document_clipping_at_two_scales() {
    let mut app = app();
    for scale in [1.0, 2.0] {
        let (track, thumb) = app.view.scrollbar_geometry().unwrap();
        let pixmap = app
            .renderer
            .render(
                &app.view,
                &app.engine,
                ((400.0 * scale) as u32, (240.0 * scale) as u32),
                scale,
                None,
                None,
            )
            .unwrap();
        let p = pixmap.sample(
            (thumb.center().x * scale) as u16,
            (thumb.center().y * scale) as u16,
        );
        assert_eq!((p.r, p.g, p.b), (91, 104, 125));
        let p = pixmap.sample(
            ((track.x0 + 1.0) * scale) as u16,
            ((track.y0 + 1.0) * scale) as u16,
        );
        assert_eq!((p.r, p.g, p.b), (228, 232, 239));
    }
}
