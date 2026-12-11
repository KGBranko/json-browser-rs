use json_browser_engine::Engine;
use json_browser_protocol::{Node, parse};
use serde_json::json;

#[test]
fn input_edits_and_host_writes_share_exact_subscribers_and_stable_nodes() {
    let mut engine =
        Engine::new(parse(include_str!("../../../examples/inputs.json"), "inputs.json").unwrap())
            .unwrap();
    engine.take_dirty();
    let name = engine.find("name").unwrap();
    let mirror = engine.find("mirror").unwrap();
    let greeting = engine.find("greeting").unwrap();
    let counter = engine.find("counter").unwrap();
    let counter_binding = engine.node(counter).unwrap().text_binding.unwrap();
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let allocations: Vec<_> = engine
        .nodes()
        .filter(|(id, _)| ![name, mirror, greeting].contains(id))
        .map(|(id, n)| (id, n.text.as_ref().map(|s| s.as_ptr())))
        .collect();
    let before = engine.metrics().binding_evaluation_count;
    let result = engine.edit_text(name, "Zoë 🦀".into()).unwrap();
    assert!(result.state_changed && result.view_changed);
    assert_eq!(engine.state("name"), Some(&json!("Zoë 🦀")));
    for id in [name, mirror] {
        assert_eq!(engine.node(id).unwrap().text.as_deref(), Some("Zoë 🦀"));
    }
    assert_eq!(
        engine.node(greeting).unwrap().text.as_deref(),
        Some("Hello, Zoë 🦀!")
    );
    assert_eq!(engine.metrics().binding_evaluation_count, before + 3);
    assert_eq!(engine.binding(counter_binding).unwrap().evaluation_count, 1);
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    assert_eq!(engine.metrics().nodes_removed, 0);
    for (id, ptr) in allocations {
        assert_eq!(
            engine.node(id).unwrap().text.as_ref().map(|s| s.as_ptr()),
            ptr
        );
    }
    engine.take_dirty();
    assert!(
        !engine
            .edit_text(mirror, "Zoë 🦀".into())
            .unwrap()
            .view_changed
    );
    assert_eq!(engine.metrics().binding_evaluation_count, before + 3);
    assert!(engine.take_dirty().text_measure.is_empty());
    engine.write_state("name", json!("Host update")).unwrap();
    assert_eq!(
        engine.node(name).unwrap().text.as_deref(),
        Some("Host update")
    );
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        3
    );
    assert!(engine.edit_text(counter, "bad".into()).is_err());
    assert!(engine.edit_text(name, "new\nline".into()).is_err());
    assert!(engine.write_state("name", json!("new\tline")).is_err());
    assert_eq!(engine.state("name"), Some(&json!("Host update")));
    engine.remove_subtree(name).unwrap();
    assert!(engine.edit_text(name, "stale".into()).is_err());
    assert_eq!(engine.subscribers("name").len(), 2);
    let invalid: Node =
        serde_json::from_value(json!({"type":"input", "value":{"state":"count"}})).unwrap();
    let created = engine.metrics().nodes_created;
    assert!(engine.append_child(engine.root(), invalid).is_err());
    assert_eq!(engine.metrics().nodes_created, created);
}
