use super::*;
use crate::render::CpuBackend;
use json_browser_protocol::parse;
use serde_json::json;
use winit::{
    event::ElementState,
    keyboard::{Key, NamedKey},
};

fn demo() -> (Engine, View) {
    let mut engine = Engine::new(
        parse(
            include_str!("../../../examples/task-manager.json"),
            "task-manager.json",
        )
        .unwrap(),
    )
    .unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 720.0, 900.0).unwrap();
    (engine, view)
}
fn item(engine: &Engine, repeat: &str, key: &str, author: &str) -> NodeId {
    engine
        .find_repeated(engine.find(repeat).unwrap(), key, author)
        .unwrap()
}
fn sync(engine: &mut Engine, view: &mut View) {
    view.sync(engine, 720.0, 900.0).unwrap();
}

#[cfg(feature = "ex1")]
#[test]
fn calculation_variant_counts_all_keyed_tasks_and_keeps_an_explicit_snapshot() {
    let document = parse(
        include_str!("../../../examples/task-manager-ex1.json"),
        "task-manager-ex1.json",
    )
    .unwrap();
    assert!(Engine::new(document.clone()).is_err());
    let mut engine = Engine::new_with_calculation_authority(
        document,
        json_browser_engine::CalculationAuthority {
            document_generation: 1,
            grant_id: 1,
            module_snapshot_id: 1,
            module: "task-summary".into(),
        },
    )
    .unwrap();
    let mut view = View::new(&mut engine).unwrap();
    sync(&mut engine, &mut view);
    let original = view.ids.clone();
    let calculate = engine.find("calculate").unwrap();
    engine.click(calculate).unwrap();
    let request = engine.take_calculation_request().unwrap();
    assert_eq!(request.inputs, [2, 0]);
    engine
        .complete_calculation(
            &request.identity,
            Ok("0% complete; 2 tasks remaining.".into()),
        )
        .unwrap();
    sync(&mut engine, &mut view);
    assert_eq!(view.ids, original);
    let summary = engine.state("summary").unwrap().clone();
    engine
        .click(item(&engine, "task-cards", "plan", "complete"))
        .unwrap();
    engine
        .click(engine.find("filter-completed").unwrap())
        .unwrap();
    sync(&mut engine, &mut view);
    assert!(
        !view
            .rects
            .contains_key(&item(&engine, "task-cards", "plan", "title"))
    );
    assert_eq!(engine.state("summary"), Some(&summary));
    engine.click(calculate).unwrap();
    let request = engine.take_calculation_request().unwrap();
    assert_eq!(request.inputs, [2, 1]); // Filtering does not change the guest input.
    engine
        .complete_calculation(
            &request.identity,
            Ok("50% complete; 1 task remaining.".into()),
        )
        .unwrap();
    engine
        .edit_text(engine.find("draft").unwrap(), "New task".into())
        .unwrap();
    engine.click(engine.find("add-task").unwrap()).unwrap();
    sync(&mut engine, &mut view);
    for (id, taffy) in &original {
        assert_eq!(view.ids[id], *taffy);
    }
    let summary = engine.state("summary").unwrap().clone();
    engine.click(calculate).unwrap();
    let request = engine.take_calculation_request().unwrap();
    assert_eq!(request.inputs, [3, 1]);
    assert!(
        engine
            .complete_calculation(&request.identity, Err("guest failed".into()))
            .is_err()
    );
    assert_eq!(engine.state("summary"), Some(&summary));
    engine.remove_item("tasks", "release").unwrap();
    engine.click(calculate).unwrap();
    let request = engine.take_calculation_request().unwrap();
    assert_eq!(request.inputs, [2, 1]);
    let writes = engine.metrics().state_write_count;
    let evaluations = engine.metrics().binding_evaluation_count;
    assert_eq!(
        engine
            .complete_calculation(&request.identity, Ok(summary.as_str().unwrap().into()))
            .unwrap(),
        json_browser_engine::MutationResult::default()
    );
    assert_eq!(engine.metrics().state_write_count, writes);
    assert_eq!(engine.metrics().binding_evaluation_count, evaluations);
}

#[test]
fn reference_app_creates_edits_filters_removes_and_preserves_surviving_layout_nodes() {
    let (mut engine, mut view) = demo();
    let original = view.ids.clone();
    let plan_title = item(&engine, "task-cards", "plan", "title");
    let plan_preview = item(&engine, "task-preview", "plan", "selected-title");
    let preview_shapes = view.text(plan_preview).unwrap().shape_count;
    engine
        .edit_text(
            item(&engine, "task-cards", "release", "title"),
            "Inactive changed".into(),
        )
        .unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        3
    );
    sync(&mut engine, &mut view);
    assert_eq!(view.ids, original);
    assert_eq!(view.text(plan_preview).unwrap().shape_count, preview_shapes);
    engine
        .edit_text(plan_title, "Selected changed".into())
        .unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        4
    );
    sync(&mut engine, &mut view);
    assert_eq!(
        engine.node(plan_preview).unwrap().text.as_deref(),
        Some("Selected changed")
    );
    engine
        .edit_text(engine.find("draft").unwrap(), "Created in JSON".into())
        .unwrap();
    sync(&mut engine, &mut view);
    let shapes: Vec<_> = view
        .order
        .iter()
        .filter_map(|id| view.text(*id).map(|text| (*id, text.shape_count)))
        .collect();
    engine.click(engine.find("add-task").unwrap()).unwrap();
    assert_eq!(engine.state("tasks").unwrap().as_array().unwrap().len(), 3);
    assert_eq!(engine.metrics().nodes_created_for_last_change.len(), 18);
    sync(&mut engine, &mut view);
    for (id, taffy) in &original {
        assert_eq!(view.ids[id], *taffy);
    }
    for (id, count) in shapes {
        if id != engine.find("progress").unwrap() {
            assert_eq!(view.text(id).unwrap().shape_count, count);
        }
    }
    let new_title = item(&engine, "task-cards", "item-1", "title");
    engine
        .click(item(&engine, "task-menu", "item-1", "select"))
        .unwrap();
    sync(&mut engine, &mut view);
    assert_eq!(engine.state("selected"), Some(&json!("item-1")));
    engine.click(engine.find("toggle-notes").unwrap()).unwrap();
    sync(&mut engine, &mut view);
    engine
        .edit_text(
            item(&engine, "task-cards", "item-1", "notes"),
            "Notes for the new task".into(),
        )
        .unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        2
    );
    sync(&mut engine, &mut view);
    engine
        .click(item(&engine, "task-preview", "item-1", "copy-selected"))
        .unwrap();
    sync(&mut engine, &mut view);
    assert_eq!(engine.state("draft"), Some(&json!("Created in JSON")));
    let passes = view.metrics.layout_pass_count;
    assert_eq!(
        engine
            .click(item(&engine, "task-cards", "item-1", "apply"))
            .unwrap(),
        json_browser_engine::MutationResult::default()
    );
    sync(&mut engine, &mut view);
    assert_eq!(view.metrics.layout_pass_count, passes);
    engine
        .edit_text(engine.find("draft").unwrap(), "Applied draft".into())
        .unwrap();
    engine
        .click(item(&engine, "task-cards", "item-1", "apply"))
        .unwrap();
    sync(&mut engine, &mut view);
    assert_eq!(
        engine.item_value("tasks", "item-1", "title"),
        Some(&json!("Applied draft"))
    );
    engine
        .click(item(&engine, "task-cards", "item-1", "complete"))
        .unwrap();
    sync(&mut engine, &mut view);
    assert!(!engine.is_interactive(new_title));
    engine
        .click(engine.find("filter-completed").unwrap())
        .unwrap();
    sync(&mut engine, &mut view);
    assert!(!view.rects.contains_key(&new_title));
    assert!(view.ids.contains_key(&new_title));
    engine
        .click(engine.find("filter-completed").unwrap())
        .unwrap();
    sync(&mut engine, &mut view);
    let remove = item(&engine, "task-cards", "item-1", "remove");
    view.set_focus(&engine, Some(remove), true);
    engine.click(remove).unwrap();
    sync(&mut engine, &mut view);
    assert!(view.input.focused.is_none());
    assert!(!view.ids.contains_key(&new_title));
    assert!(
        view.rects
            .contains_key(&engine.find("no-selection").unwrap())
    );
    for (id, taffy) in &original {
        assert_eq!(view.ids[id], *taffy);
    }
    let mut records = engine.state("tasks").unwrap().clone();
    records.as_array_mut().unwrap().reverse();
    let ids = view.ids.clone();
    let evaluations = engine.metrics().binding_evaluation_count;
    engine.write_state("tasks", records).unwrap();
    sync(&mut engine, &mut view);
    assert_eq!(view.ids, ids);
    assert!(engine.metrics().nodes_created_for_last_change.is_empty());
    assert!(engine.metrics().nodes_removed_for_last_change.is_empty());
    assert!(engine.metrics().binding_evaluation_count > evaluations); // Membership readers only.
    let repeat = engine.find("task-cards").unwrap();
    assert_eq!(
        engine.node(repeat).unwrap().children[0],
        item(&engine, "task-cards", "release", "card")
    );
    for width in [240.0, 320.0, 720.0] {
        view.sync(&mut engine, width, 420.0).unwrap();
        assert_eq!(view.ids, ids);
        for rect in view.rects.values() {
            assert!(
                rect.x0 >= -0.01 && rect.x1 <= f64::from(width) + 0.01,
                "{width}: {rect:?}"
            );
        }
    }
}

#[test]
fn reordered_rows_keep_focus_geometry_and_pixels_and_removal_releases_contexts() {
    let (mut engine, mut view) = demo();
    let title = item(&engine, "task-cards", "plan", "title");
    let context = view.ids[&title];
    let shapes = view.text(title).unwrap().shape_count;
    view.set_focus(&engine, Some(title), true);
    let mut records = engine.state("tasks").unwrap().clone();
    records.as_array_mut().unwrap().reverse();
    engine.write_state("tasks", records).unwrap();
    sync(&mut engine, &mut view);
    assert_eq!(view.input.focused, Some(title));
    assert_eq!(view.ids[&title], context);
    assert_eq!(view.text(title).unwrap().shape_count, shapes);
    view.reveal_control(title);
    let center = view.rects[&title].center();
    assert_eq!(
        view.hit_test(
            &engine,
            (center.x * 1.25, (center.y - view.scroll_y()) * 1.25),
            1.25
        ),
        Some(title)
    );
    let mut renderer = CpuBackend::new();
    let before = renderer
        .render(&view, &engine, (720, 900), 1.0, None, None)
        .unwrap()
        .clone();
    let complete = item(&engine, "task-cards", "plan", "complete");
    view.set_focus(&engine, Some(complete), true);
    view.keyboard_input(
        &mut engine,
        &Key::Named(NamedKey::Space),
        None,
        ElementState::Pressed,
        false,
    )
    .unwrap();
    engine.remove_item("tasks", "plan").unwrap();
    engine.remove_item("tasks", "release").unwrap();
    sync(&mut engine, &mut view);
    assert!(view.input.focused.is_none() && view.input.held.is_none());
    assert!(view.tree.get_node_context(context).is_none());
    assert!(!view.rects.contains_key(&title));
    assert!(
        view.rects
            .contains_key(&engine.find("empty-tasks").unwrap())
    );
    let after = renderer
        .render(&view, &engine, (720, 900), 1.0, None, None)
        .unwrap()
        .clone();
    assert_ne!(before.data_as_u8_slice(), after.data_as_u8_slice());
    let base = view.ids.clone();
    engine.insert_item("tasks", serde_json::Map::new()).unwrap();
    engine.remove_item("tasks", "item-1").unwrap();
    engine
        .insert_item(
            "tasks",
            serde_json::Map::from_iter([("title".into(), json!("Survives batch"))]),
        )
        .unwrap();
    sync(&mut engine, &mut view);
    assert!(
        engine
            .find_repeated(engine.find("task-cards").unwrap(), "item-1", "title")
            .is_none()
    );
    assert!(
        view.rects
            .contains_key(&item(&engine, "task-cards", "item-2", "title"))
    );
    for (id, taffy) in base {
        assert_eq!(view.ids[&id], taffy);
    }
    if let Some(directory) = std::env::var_os("JSON_BROWSER_TEST_ARTIFACTS") {
        let directory = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(
            directory.join("collections-before.png"),
            before.into_png().unwrap(),
        )
        .unwrap();
        std::fs::write(
            directory.join("collections-empty.png"),
            after.into_png().unwrap(),
        )
        .unwrap();
    }
}
