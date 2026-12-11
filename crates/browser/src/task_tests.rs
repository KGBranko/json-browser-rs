use super::*;
use crate::render::CpuBackend;
use json_browser_protocol::parse;
use serde_json::json;

#[test]
fn task_manager_workflow_keeps_layout_ids_and_shapes_only_changed_properties() {
    let mut engine = Engine::new(
        parse(
            include_str!("../tests/fixtures/task-manager-m62.json"),
            "task-manager.json",
        )
        .unwrap(),
    )
    .unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 720.0, 900.0).unwrap();
    let row = engine
        .node(engine.find("sidebar").unwrap())
        .unwrap()
        .parent
        .unwrap();
    let content_bottom = (view.rects[&engine.find("clear-draft").unwrap()].y1 + 16.0)
        .max(view.rects[&engine.find("second-task").unwrap()].y1);
    assert!(
        (view.rects[&row].y1 - content_bottom).abs() < 0.1,
        "row height must follow actual content, without intrinsic-measurement whitespace"
    );
    let ids = view.ids.clone();
    let selected = engine.find("selected-title").unwrap();
    let selected_notes = engine.find("selected-notes").unwrap();
    let selected_binding = engine.node(selected).unwrap().text_binding.unwrap();
    let mut renderer = CpuBackend::new();
    let before = renderer
        .render(&view, &engine, (720, 900), 1.0, None, None)
        .unwrap()
        .clone();

    // Notes are collapsed: only their input listens to their value.
    assert_eq!(engine.subscribers("firstNotes").len(), 1);
    engine.click(engine.find("select-second").unwrap()).unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        6
    );
    assert!(
        !engine
            .binding(selected_binding)
            .unwrap()
            .dependencies
            .contains(&"firstTitle".into())
    );
    sync_and_check(&mut engine, &mut view, &ids);
    let selected_shapes = view.text(selected).unwrap().shape_count;
    engine
        .write_state("firstTitle", json!("Inactive task title"))
        .unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        1
    );
    sync_and_check(&mut engine, &mut view, &ids);
    assert_eq!(view.text(selected).unwrap().shape_count, selected_shapes);
    engine
        .write_state("secondTitle", json!("Selected task title"))
        .unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        2
    );
    sync_and_check(&mut engine, &mut view, &ids);
    assert_eq!(
        engine.node(selected).unwrap().text.as_deref(),
        Some("Selected task title")
    );

    engine.click(engine.find("toggle-notes").unwrap()).unwrap();
    sync_and_check(&mut engine, &mut view, &ids);
    assert_eq!(engine.subscribers("secondNotes").len(), 2);
    let note_shapes = view.text(selected_notes).unwrap().shape_count;
    let rects_before_input_edit = view.rects.clone();
    engine
        .write_state("firstNotes", json!("Inactive notes"))
        .unwrap();
    sync_and_check(&mut engine, &mut view, &ids);
    assert_eq!(
        view.rects, rects_before_input_edit,
        "a clipped input value must not determine its column's intrinsic width/height"
    );
    assert_eq!(view.text(selected_notes).unwrap().shape_count, note_shapes);
    engine
        .write_state("secondNotes", json!("Selected notes"))
        .unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        2
    );
    sync_and_check(&mut engine, &mut view, &ids);
    engine.click(engine.find("toggle-notes").unwrap()).unwrap();
    sync_and_check(&mut engine, &mut view, &ids);
    assert_eq!(engine.subscribers("secondNotes").len(), 1);

    engine.click(engine.find("copy-selected").unwrap()).unwrap();
    assert_eq!(engine.state("draft"), Some(&json!("Selected task title")));
    sync_and_check(&mut engine, &mut view, &ids);
    engine
        .edit_text(engine.find("draft").unwrap(), "New title from draft".into())
        .unwrap();
    sync_and_check(&mut engine, &mut view, &ids);
    engine.click(engine.find("apply-second").unwrap()).unwrap();
    sync_and_check(&mut engine, &mut view, &ids);
    assert_eq!(
        engine.state("secondTitle"),
        Some(&json!("New title from draft"))
    );
    engine.click(engine.find("clear-draft").unwrap()).unwrap();
    sync_and_check(&mut engine, &mut view, &ids);
    let passes = view.metrics.layout_pass_count;
    assert_eq!(
        engine.click(engine.find("clear-draft").unwrap()).unwrap(),
        json_browser_engine::MutationResult::default()
    );
    sync_and_check(&mut engine, &mut view, &ids);
    assert_eq!(view.metrics.layout_pass_count, passes);
    engine.click(engine.find("toggle-first").unwrap()).unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        7
    );
    sync_and_check(&mut engine, &mut view, &ids);
    engine.click(engine.find("toggle-second").unwrap()).unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        8
    );
    sync_and_check(&mut engine, &mut view, &ids);
    assert_eq!(
        engine
            .node(engine.find("progress").unwrap())
            .unwrap()
            .text
            .as_deref(),
        Some("Completed: 2 / 2")
    );
    let after = renderer
        .render(&view, &engine, (720, 900), 1.0, None, None)
        .unwrap()
        .clone();
    assert_ne!(before.data_as_u8_slice(), after.data_as_u8_slice());
    assert_eq!(engine.metrics().nodes_created as usize, ids.len());
    assert_eq!(engine.metrics().nodes_removed, 0);
    let evaluations = engine.metrics().binding_evaluation_count;
    for width in [320.0, 240.0, 720.0] {
        view.sync(&mut engine, width, 420.0).unwrap();
        assert_eq!(view.ids, ids);
        assert_eq!(engine.metrics().binding_evaluation_count, evaluations);
        for rect in view.rects.values() {
            assert!(
                rect.x0 >= -0.01 && rect.x1 <= f64::from(width) + 0.01,
                "{width}: {rect:?}"
            );
        }
        let button = engine.find("toggle-second").unwrap();
        view.reveal_control(button);
        let center = view.rects[&button].center();
        for scale in [1.0, 1.25, 2.0] {
            assert_eq!(
                view.hit_test(
                    &engine,
                    (center.x * scale, (center.y - view.scroll_y()) * scale),
                    scale
                ),
                Some(button)
            );
        }
    }
    if let Some(directory) = std::env::var_os("JSON_BROWSER_TEST_ARTIFACTS") {
        let directory = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(
            directory.join("tasks-before.png"),
            before.into_png().unwrap(),
        )
        .unwrap();
        std::fs::write(directory.join("tasks-after.png"), after.into_png().unwrap()).unwrap();
    }
}

fn sync_and_check(engine: &mut Engine, view: &mut View, ids: &HashMap<NodeId, taffy::NodeId>) {
    let changed = engine.pending_work().text_measure.clone();
    let shapes: Vec<_> = view
        .order
        .iter()
        .filter_map(|id| view.text(*id).map(|t| (*id, t.shape_count)))
        .collect();
    view.sync(engine, 720.0, 900.0).unwrap();
    assert_eq!(&view.ids, ids);
    for (id, count) in shapes {
        assert_eq!(
            view.text(id).unwrap().shape_count,
            count + u64::from(changed.contains(&id))
        );
    }
}
