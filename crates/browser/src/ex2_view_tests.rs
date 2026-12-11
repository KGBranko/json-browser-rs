use crate::{
    accessibility::{Part, Sources, Target},
    ex2_tests::{completion, configured},
};
use serde_json::json;
use winit::{
    event::ElementState,
    keyboard::{Key, NamedKey},
};

#[test]
fn native_primitives_keep_taffy_ids_keyboard_semantics_and_release_focused_presentation() {
    let (app, _doc, _module, events) = configured();
    check_native_primitives(app, &events);
}

#[test]
fn packaged_primitives_keep_taffy_ids_keyboard_semantics_and_release_focused_presentation() {
    let (app, _doc, _package, events) = crate::ex2_package_tests::configured();
    check_native_primitives(app, &events);
}

fn check_native_primitives(
    mut app: crate::App,
    events: &std::sync::mpsc::Receiver<crate::AppEvent>,
) {
    app.sync_views(720.0, 420.0).unwrap();
    let button = app.engine.find("ex2/status/toggle").unwrap();
    let sibling = app.engine.find("counter").unwrap();
    let ids = app.view.ids.clone();
    let shapes = app.view.text(sibling).unwrap().shape_count;
    app.view.set_focus(&app.engine, Some(button), true);
    app.keyboard_input(
        &Key::Named(NamedKey::Enter),
        None,
        ElementState::Pressed,
        false,
    );
    app.keyboard_input(
        &Key::Named(NamedKey::Enter),
        None,
        ElementState::Released,
        false,
    );
    assert!(app.finish_component(completion(events)));
    app.sync_views(720.0, 420.0).unwrap();
    assert_eq!(app.view.ids, ids);
    assert_eq!(app.view.text(sibling).unwrap().shape_count, shapes);
    assert_eq!(app.view.input.focused, Some(button));
    assert_eq!(
        app.engine.node(button).unwrap().text.as_deref(),
        Some("Reopen task")
    );
    app.accessibility.tree.update(Sources {
        bar: (&app.bar.engine, &app.bar.view),
        document: (&app.engine, &app.view),
        generation: app.document_generation,
        bar_focus: false,
        scale: 1.0,
    });
    let target = Target {
        bar: false,
        generation: app.document_generation,
        runtime: button,
        part: Part::Control,
    };
    let a11y = app.accessibility.tree.ids[&target];
    assert_eq!(
        app.accessibility.tree.nodes[&a11y].role(),
        accesskit::Role::Button
    );
    assert_eq!(
        app.accessibility.tree.nodes[&a11y].label(),
        Some("Reopen task")
    );
    app.engine.write_state("taskLabel", json!("")).unwrap();
    app.sync_views(320.0, 180.0).unwrap();
    assert!(!app.engine.is_interactive(button));
    assert_eq!(app.view.input.focused, None);
    app.engine
        .write_state("taskLabel", json!("Restored"))
        .unwrap();
    app.sync_views(320.0, 180.0).unwrap();
    app.engine
        .write_state("showComponent", json!(false))
        .unwrap();
    app.sync_views(320.0, 180.0).unwrap();
    assert!(!app.engine.is_visible(button));
    app.engine
        .write_state("showComponent", json!(true))
        .unwrap();
    app.sync_views(320.0, 180.0).unwrap();
    assert_eq!(app.view.ids, ids);
    app.view.set_focus(&app.engine, Some(button), true);
    let root = app.engine.find("ex2/status").unwrap();
    let removed = app.engine.node(root).unwrap().children.clone();
    app.engine.remove_subtree(root).unwrap();
    app.handle_component();
    app.sync_views(320.0, 180.0).unwrap();
    assert_eq!(app.view.input.focused, None);
    assert!(!app.view.ids.contains_key(&root));
    for node in removed {
        assert!(!app.view.ids.contains_key(&node));
        assert!(!app.view.rects.contains_key(&node));
    }
    app.accessibility.tree.update(Sources {
        bar: (&app.bar.engine, &app.bar.view),
        document: (&app.engine, &app.view),
        generation: app.document_generation,
        bar_focus: false,
        scale: 1.0,
    });
    assert!(!app.accessibility.tree.nodes.contains_key(&a11y));
    assert!(!app.accessibility.tree.ids.contains_key(&target));
    assert_eq!(app.view.ids[&sibling], ids[&sibling]);
}
