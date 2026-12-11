use super::*;
use crate::{
    ex2_tests::{activate, completion, configured},
    render::CpuBackend,
};
use serde_json::json;
use std::sync::Arc;

fn drawing(target: &str) -> Arc<json_browser_ex4_host::Drawing> {
    Arc::new(json_browser_ex4_host::Drawing::parse(&json!({"target":target,"width":180,"height":140,"frames":[
        {"name":"Complete task","commands":[{"op":"rect","bounds":[-100,-100,500,500],"color":[180,40,20]}]},
        {"name":"Reopen task","commands":[{"op":"rect","bounds":[-100,-100,500,500],"color":[20,160,40]}]}
    ]}).to_string()).unwrap())
}

#[test]
fn custom_paint_keeps_ids_exact_updates_and_native_hit_focus_semantics_then_cleans_up() {
    let (mut app, _doc, _module, events) = configured();
    app.view
        .attach_drawing(&app.engine, drawing("toggle"))
        .unwrap();
    check_custom_paint(app, &events);
}

#[test]
fn packaged_custom_paint_keeps_ids_clips_scaled_input_and_cleans_up() {
    let (app, _doc, _package, events) = crate::ex4_package_tests::configured();
    check_custom_paint(app, &events);
}

fn check_custom_paint(mut app: crate::App, events: &std::sync::mpsc::Receiver<crate::AppEvent>) {
    app.sync_views(320.0, 260.0).unwrap();
    let button = app.engine.find("ex2/status/toggle").unwrap();
    let sibling = app.engine.find("counter").unwrap();
    let ids = app.view.ids.clone();
    let shapes = app.view.text(sibling).unwrap().shape_count;
    let before = app.engine.metrics().nodes_created;
    app.view.reveal_control(button);
    let rect = app.view.rects[&button];
    assert_eq!(rect.height(), 140.0);
    let y = rect.center().y + app.view.origin_y - app.view.scroll_y();
    assert_eq!(
        app.view
            .hit_test(&app.engine, (rect.center().x * 2.0, y * 2.0), 2.0),
        Some(button)
    );
    assert_eq!(app.view.hit_test(&app.engine, (-2.0, y), 1.0), None);
    app.view.set_focus(&app.engine, Some(button), true);
    let render = |app: &crate::App| {
        let mut renderer = CpuBackend::new();
        renderer
            .render(&app.view, &app.engine, (640, 520), 2.0, None, None)
            .unwrap()
            .data()
            .iter()
            .map(|p| [p.r, p.g, p.b, p.a])
            .collect::<Vec<_>>()
    };
    let open = render(&app);
    assert!(open.iter().any(|p| p[..3] == [180, 40, 20]));
    // Deliberate guest overdraw remains inside the host surface and viewport.
    let viewport = app.view.viewport_rect();
    for (index, pixel) in open
        .iter()
        .enumerate()
        .filter(|(_, p)| p[..3] == [180, 40, 20])
    {
        let x = (index % 640) as f64 / 2.0;
        let y = (index / 640) as f64 / 2.0;
        assert!(rect.contains((x, y - app.view.origin_y + app.view.scroll_y())));
        assert!(viewport.contains((x, y)));
        assert_eq!(pixel[3], 255);
    }
    activate(&mut app);
    assert!(app.finish_component(completion(events)));
    app.sync_views(320.0, 260.0).unwrap();
    let completed = render(&app);
    assert_ne!(open, completed);
    assert!(completed.iter().any(|p| p[..3] == [20, 160, 40]));
    assert_eq!(app.view.ids, ids);
    assert_eq!(app.view.text(sibling).unwrap().shape_count, shapes);
    assert_eq!(app.view.input.focused, Some(button));
    assert_eq!(app.engine.metrics().nodes_created, before);
    let evaluations = app.engine.metrics().binding_evaluation_count;
    app.engine.write_state("taskDone", json!(true)).unwrap();
    assert_eq!(app.engine.metrics().binding_evaluation_count, evaluations);
    app.engine.write_state("taskLabel", json!("")).unwrap();
    app.sync_views(320.0, 260.0).unwrap();
    assert_eq!(app.view.input.focused, None);
    assert_ne!(
        app.view.hit_test(&app.engine, (rect.center().x, y), 1.0),
        Some(button)
    );
    app.engine
        .write_state("taskLabel", json!("Restored"))
        .unwrap();
    app.engine
        .write_state("showComponent", json!(false))
        .unwrap();
    app.sync_views(320.0, 260.0).unwrap();
    assert!(!app.view.rects.contains_key(&button));
    app.engine
        .write_state("showComponent", json!(true))
        .unwrap();
    app.sync_views(320.0, 260.0).unwrap();
    app.view.set_focus(&app.engine, Some(button), true);
    let instance = app.ex2.as_ref().unwrap().instance.clone().unwrap();
    app.engine.remove_component(&instance).unwrap();
    app.handle_component();
    app.sync_views(320.0, 260.0).unwrap();
    assert!(app.view.drawing.is_none());
    assert_eq!(app.view.input.focused, None);
    assert!(!app.view.ids.contains_key(&button));
    assert_eq!(app.view.ids[&sibling], ids[&sibling]);
}

#[test]
fn invalid_drawing_target_does_not_commit_candidate_or_discard_live_paint() {
    let (mut app, _doc, _module, _events) = configured();
    app.view
        .attach_drawing(&app.engine, drawing("toggle"))
        .unwrap();
    let live = app.view.drawing.as_ref().unwrap().1.clone();
    let instance = app.ex2.as_ref().unwrap().instance.clone();
    let ids = app.view.ids.clone();
    let document = json_browser_protocol::parse(
        include_str!("../../../examples/task-status-ex4.json"),
        "candidate",
    )
    .unwrap();
    let result = app.commit_document_view(
        Engine::new(document).unwrap(),
        app.source.clone(),
        "bad drawing",
        crate::browser::NavigationKind::Reload,
        Default::default(),
        |view, engine| view.attach_drawing(engine, drawing("missing")),
    );
    assert!(result.is_err());
    assert_eq!(app.view.ids, ids);
    assert_eq!(app.ex2.as_ref().unwrap().instance, instance);
    assert!(Arc::ptr_eq(&live, &app.view.drawing.as_ref().unwrap().1));
}
