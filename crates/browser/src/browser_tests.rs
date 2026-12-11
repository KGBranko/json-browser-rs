use super::*;
use crate::reload_tests::{DocumentFile, app};
use serde_json::json;

fn document(title: &str) -> serde_json::Value {
    json!({"version":1,"title":title,"state":{"count":0},"root":{"type":"container","style":{"background":"#FFF0CC"},"layout":{"padding":20,"gap":12},"children":[{"id":"button","type":"button","text":"Increment","onClick":{"action":"add","path":"count","value":1}},{"id":"counter","type":"text","text":{"state":"count"}},{"type":"text","text":"Long content. ".repeat(150)}]}})
}
fn press(app: &mut App, key: Key) -> bool {
    app.keyboard_input(&key, None, ElementState::Pressed, false)
}
fn address(app: &App) -> &str {
    app.bar.engine.state("address").unwrap().as_str().unwrap()
}

#[test]
fn document_zoom_matches_rendered_pixels_and_hits_at_fractional_display_scale() {
    let file = DocumentFile::new(&document("Zoom"));
    let mut app = app(Some(file.0.clone()));
    app.sync_views(720.0, 420.0).unwrap();
    let button = app.engine.find("button").unwrap();
    let bar = app.bar.view.rects.clone();
    let bar_height = app.bar.view.outer_rect().height();
    let generation = app.document_generation;
    app.view.input.modifiers = ModifiersState::CONTROL;
    assert!(press(&mut app, Key::Character("+".into())));
    assert!(press(&mut app, Key::Character("=".into())));
    app.sync_views(720.0, 420.0).unwrap();
    assert_eq!(app.view.zoom_percent, 150);
    assert_eq!(app.bar.view.rects, bar);
    assert_eq!(app.view.outer_rect().width(), 480.0);
    assert_eq!(app.view.origin_y * app.view.zoom(), bar_height);
    assert_eq!(app.engine.find("button"), Some(button));
    assert_eq!(app.document_generation, generation);

    let dpi = 1.25;
    let rect = app.view.rects[&button];
    let point = (
        (rect.x0 + 8.0) * 1.5 * dpi,
        (bar_height + rect.center().y * 1.5) * dpi,
    );
    assert_eq!(app.view.hit_test(&app.engine, point, dpi), Some(button));
    let frame = app
        .renderer
        .render(&app.view, &app.engine, (900, 525), dpi, None, None)
        .unwrap();
    let pixel = frame.data()[point.1 as usize * 900 + point.0 as usize];
    assert_eq!([pixel.r, pixel.g, pixel.b], [47, 94, 210]);
    app.reload().unwrap();
    assert_eq!(app.view.zoom_percent, 150);
    assert!(press(&mut app, Key::Character("0".into())));
    assert_eq!(app.view.zoom_percent, 100);
}

#[test]
fn history_commits_only_success_refresh_keeps_entries_and_new_navigation_clears_forward() {
    let first = DocumentFile::new(&document("First"));
    let second = DocumentFile::new(&document("Second"));
    let third = DocumentFile::new(&document("Third"));
    let mut app = app(Some(first.0.clone()));
    app.bar.update(app.source.as_ref(), &app.history);
    app.sync_views(720.0, 420.0).unwrap();
    let bar_ids: Vec<_> = app.bar.engine.nodes().map(|(id, _)| id).collect();
    app.navigate(second.0.to_str().unwrap()).unwrap();
    app.engine.write_state("count", json!(5)).unwrap();
    assert_eq!(app.history.position, 1);
    assert_eq!(app.history.entries.len(), 2);
    assert_eq!(address(&app), second.0.to_str().unwrap());
    first.write("{broken");
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    assert!(app.history_step(true).is_err());
    assert_eq!(app.history.position, 1);
    assert_eq!(app.engine.state("count"), Some(&json!(5)));
    assert_eq!(
        app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        ids
    );
    assert_eq!(address(&app), second.0.to_str().unwrap());
    first.write(&document("First").to_string());
    app.history_step(true).unwrap();
    assert_eq!(app.history.position, 0);
    assert_eq!(app.engine.title, "First");
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
    app.history_step(false).unwrap();
    assert_eq!(app.engine.title, "Second");
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
    app.reload().unwrap();
    assert_eq!(app.history.entries.len(), 2);
    assert_eq!(app.history.position, 1);
    app.history_step(true).unwrap();
    app.navigate(third.0.to_str().unwrap()).unwrap();
    assert_eq!(
        app.history
            .entries
            .iter()
            .map(|entry| entry.source.clone())
            .collect::<Vec<_>>(),
        vec![
            Some(Source::File(first.0.clone())),
            Some(Source::File(third.0.clone()))
        ]
    );
    assert_eq!(app.history.position, 1);
    app.navigate(third.0.to_str().unwrap()).unwrap();
    assert_eq!(app.history.entries.len(), 2); // Reloading the same source creates no duplicate entry.
    assert_eq!(app.bar.engine.state("canForward"), Some(&json!(false)));
    assert_eq!(
        app.bar.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        bar_ids
    );
}

#[test]
fn history_scroll_is_per_visit_and_clamped_after_layout() {
    let first = DocumentFile::new(&document("First"));
    let second = DocumentFile::new(&document("Second"));
    let mut app = app(Some(first.0.clone()));
    app.sync_views(420.0, 300.0).unwrap();
    assert!(app.view.scroll_by(31.5));
    app.navigate(second.0.to_str().unwrap()).unwrap();
    app.sync_views(420.0, 300.0).unwrap();
    assert_eq!(app.view.scroll_y(), 0.0);
    assert!(app.view.scroll_by(82.25));
    app.navigate(first.0.to_str().unwrap()).unwrap();
    app.sync_views(420.0, 300.0).unwrap();
    assert_eq!(app.view.scroll_y(), 0.0);
    assert!(app.view.scroll_by(147.75));

    for (back, expected) in [(true, 82.25), (true, 31.5), (false, 82.25), (false, 147.75)] {
        app.history_step(back).unwrap();
        app.sync_views(420.0, 300.0).unwrap();
        assert_eq!(app.view.scroll_y(), expected);
    }

    second.write("{broken");
    assert!(app.history_step(true).is_err());
    app.sync_views(420.0, 300.0).unwrap();
    assert_eq!(app.view.scroll_y(), 147.75);
    second.write(r#"{"version":1,"title":"Short","root":{"type":"text","text":"One line"}}"#);
    app.history_step(true).unwrap();
    app.sync_views(420.0, 300.0).unwrap();
    assert_eq!(app.view.scroll_y(), 0.0);
    app.history_step(false).unwrap();
    app.sync_views(420.0, 300.0).unwrap();
    assert_eq!(app.view.scroll_y(), 147.75);
    app.reload().unwrap();
    app.sync_views(420.0, 300.0).unwrap();
    assert_eq!(app.view.scroll_y(), 0.0);
}

#[test]
fn remote_history_failure_and_superseded_results_cannot_commit_source_address_or_history() {
    let mut app = app(None);
    for (id, name) in [(1, "first"), (2, "second")] {
        let source = Source::https(&format!("https://example.com/{name}.json")).unwrap();
        app.pending_load = Some(PendingLoad {
            id,
            source,
            kind: NavigationKind::Push,
        });
        assert!(app.finish_load(LoadEvent {
            font_files: Default::default(),
            id,
            result: Ok(json_browser_protocol::parse(DEMO, "remote").unwrap())
        }));
    }
    let entries = app.history.entries.clone();
    let source = app.source.clone();
    let committed_address = address(&app).to_owned();
    app.engine.write_state("count", json!(8)).unwrap();
    app.pending_load = Some(PendingLoad {
        id: 3,
        source: entries[1].source.clone().unwrap(),
        kind: NavigationKind::History(1),
    });
    assert!(!app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 3,
        result: Err("HTTP error".into())
    }));
    assert_eq!(app.history.entries, entries);
    assert_eq!(app.history.position, 2);
    assert_eq!(app.source, source);
    assert_eq!(address(&app), committed_address);
    assert_eq!(app.engine.state("count"), Some(&json!(8)));
    app.pending_load = Some(PendingLoad {
        id: 4,
        source: entries[1].source.clone().unwrap(),
        kind: NavigationKind::History(1),
    });
    app.pending_load = Some(PendingLoad {
        id: 5,
        source: entries[1].source.clone().unwrap(),
        kind: NavigationKind::History(1),
    });
    assert!(!app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 4,
        result: Ok(json_browser_protocol::parse(DEMO, "stale").unwrap())
    }));
    assert_eq!(app.history.position, 2);
    assert!(app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 5,
        result: Ok(json_browser_protocol::parse(DEMO, "remote").unwrap())
    }));
    assert_eq!(app.history.position, 1);
    assert_eq!(app.history.entries, entries);
    let local = DocumentFile::new(&document("Local"));
    assert!(app.navigate(local.0.to_str().unwrap()).is_err());
    // Only an explicit browser address entry may cross from a remote page to a local file.
    app.bar
        .engine
        .write_state("address", local.0.to_str().unwrap().into())
        .unwrap();
    app.submit_address().unwrap();
    assert_eq!(app.engine.title, "Local");
    assert_eq!(app.history.position, 2);
    assert_eq!(
        app.history.entries[2].source,
        Some(Source::File(local.0.clone()))
    );
    let committed_address = address(&app).to_owned();
    app.bar
        .engine
        .write_state("address", "https://127.0.0.1/blocked.json".into())
        .unwrap();
    assert!(app.submit_address().is_err());
    assert_eq!(address(&app), committed_address);
    assert_eq!(app.history.position, 2);
}

#[test]
fn chrome_editing_focus_scrolling_hits_and_painting_are_isolated_from_document_state() {
    let file = DocumentFile::new(&document("Input"));
    let mut app = app(Some(file.0.clone()));
    app.bar.update(app.source.as_ref(), &app.history);
    app.sync_views(720.0, 420.0).unwrap();
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    let metrics = format!("{:?}", app.engine.metrics());
    let view_metrics = app.view.metrics;
    app.view.input.modifiers = ModifiersState::CONTROL;
    assert!(press(&mut app, Key::Character("l".into())));
    assert!(app.bar_focus);
    assert_eq!(app.bar.view.input.focused, app.bar.engine.find("address"));
    app.view.input.modifiers = ModifiersState::empty();
    assert!(app.keyboard_input(
        &Key::Character("x".into()),
        Some("x"),
        ElementState::Pressed,
        false
    ));
    assert_eq!(address(&app), "x");
    app.sync_views(720.0, 420.0).unwrap();
    assert_eq!(app.view.metrics, view_metrics);
    assert_eq!(format!("{:?}", app.engine.metrics()), metrics);
    assert_eq!(
        app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        ids
    );
    press(&mut app, Key::Named(NamedKey::Escape));
    app.sync_views(720.0, 420.0).unwrap();
    assert_eq!(address(&app), file.0.to_str().unwrap());
    assert!(press(&mut app, Key::Named(NamedKey::Tab)));
    assert_eq!(app.bar.view.input.focused, app.bar.engine.find("open"));
    press(&mut app, Key::Named(NamedKey::Tab));
    assert_eq!(app.bar.view.input.focused, app.bar.engine.find("refresh"));
    press(&mut app, Key::Named(NamedKey::Tab));
    assert_eq!(app.bar.view.input.focused, app.bar.engine.find("address"));
    press(&mut app, Key::Named(NamedKey::Tab));
    assert_eq!(app.bar.view.input.focused, app.bar.engine.find("bookmarks"));
    press(&mut app, Key::Named(NamedKey::Tab));
    assert!(!app.bar_focus);
    assert_eq!(app.view.input.focused, app.engine.find("button"));
    app.view.input.modifiers = ModifiersState::SHIFT;
    press(&mut app, Key::Named(NamedKey::Tab));
    assert_eq!(app.bar.view.input.focused, app.bar.engine.find("bookmarks"));
    app.view.input.modifiers = ModifiersState::empty();
    for width in [240.0, 320.0, 720.0] {
        app.sync_views(width, 420.0).unwrap();
        assert_eq!(
            app.view.viewport_rect().y0,
            app.bar.view.viewport_rect().height()
        );
        assert!((app.view.viewport_rect().y1 - 420.0).abs() < 0.01);
        let bar_rect = app.bar.view.rects[&app.bar.engine.find("address").unwrap()];
        assert!(bar_rect.width() > 0.0 && bar_rect.x1 <= f64::from(width));
        let button = app.engine.find("button").unwrap();
        let center = app.view.rects[&button].center();
        let scale = 1.25;
        let point = (
            center.x * scale,
            (center.y + app.view.origin_y - app.view.scroll_y()) * scale,
        );
        assert_eq!(app.view.hit_test(&app.engine, point, scale), Some(button));
        assert!(
            app.view
                .hit_test(&app.engine, (20.0, 20.0), scale)
                .is_none()
        );
    }
    app.sync_views(720.0, 420.0).unwrap();
    // A document press released over chrome must not remain armed.
    let button = app.engine.find("button").unwrap();
    let center = app.view.rects[&button].center();
    app.pointer.position = Some((center.x, center.y + app.view.origin_y));
    app.pointer.update_hit(&app.view, &app.engine, 1.0);
    app.mouse_input(ElementState::Pressed);
    app.pointer.position = Some((400.0, 20.0));
    app.pointer.update_hit(&app.view, &app.engine, 1.0);
    app.bar.pointer.position = app.pointer.position;
    app.bar
        .pointer
        .update_hit(&app.bar.view, &app.bar.engine, 1.0);
    app.mouse_input(ElementState::Released);
    app.pointer.position = Some((center.x, center.y + app.view.origin_y));
    app.pointer.update_hit(&app.view, &app.engine, 1.0);
    app.mouse_input(ElementState::Released);
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
    let bar_rects = app.bar.view.rects.clone();
    let bar_metrics = app.bar.view.metrics;
    app.pointer.position = Some((400.0, 20.0));
    assert!(!app.mouse_wheel(MouseScrollDelta::LineDelta(0.0, -1.0), 1.0));
    app.pointer.position = Some((400.0, 250.0));
    assert!(app.mouse_wheel(MouseScrollDelta::LineDelta(0.0, -1.0), 1.0));
    assert_eq!(app.bar.view.rects, bar_rects);
    assert_eq!(app.bar.view.metrics, bar_metrics);
    let pixmap = app
        .renderer
        .render_layers(
            &[
                Layer {
                    view: &app.view,
                    engine: &app.engine,
                    hover: None,
                    pressed: None,
                },
                Layer {
                    view: &app.bar.view,
                    engine: &app.bar.engine,
                    hover: None,
                    pressed: None,
                },
            ],
            (720, 420),
            1.0,
        )
        .unwrap();
    let top = pixmap.data()[2 * 720 + 2];
    assert_eq!([top.r, top.g, top.b], [232, 236, 244]);
    let below = pixmap.data()[(app.view.origin_y as usize + 2) * 720 + 2];
    assert_eq!([below.r, below.g, below.b], [255, 240, 204]);
}
