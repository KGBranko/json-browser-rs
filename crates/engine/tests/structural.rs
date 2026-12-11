use json_browser_engine::{Engine, MutationResult, NodeId};
use json_browser_protocol::{Action, Node, parse};
use serde_json::{Value, json};

fn demo() -> Engine {
    Engine::new(
        parse(
            include_str!("../../../examples/dynamic.json"),
            "dynamic.json",
        )
        .unwrap(),
    )
    .unwrap()
}
fn node(value: Value) -> Node {
    serde_json::from_value(value).unwrap()
}
fn snapshot(engine: &Engine) -> Vec<(NodeId, Option<String>, Option<*const u8>)> {
    engine
        .nodes()
        .map(|(id, n)| (id, n.text.clone(), n.text.as_ref().map(|s| s.as_ptr())))
        .collect()
}
fn unchanged(engine: &Engine, before: &[(NodeId, Option<String>, Option<*const u8>)]) {
    for (id, text, allocation) in before {
        let node = engine.node(*id).expect("surviving ID");
        assert_eq!(&node.text, text);
        assert_eq!(&node.text.as_ref().map(|s| s.as_ptr()), allocation);
    }
}

#[test]
fn append_remove_reappend_preserves_siblings_and_cleans_bindings() {
    let mut engine = demo();
    engine.take_dirty();
    let before = snapshot(&engine);
    let initial_created = engine.metrics().nodes_created;
    let initial_evaluations = engine.metrics().binding_evaluation_count;
    assert_eq!(
        engine.click(engine.find("append-button").unwrap()).unwrap(),
        MutationResult {
            state_changed: false,
            view_changed: true
        }
    );
    let card = engine.find("dynamic-card").unwrap();
    let label = engine.find("dynamic-label").unwrap();
    let remove = engine.find("remove-button").unwrap();
    let binding = engine.node(label).unwrap().text_binding.unwrap();
    assert_eq!(engine.node(card).unwrap().parent, engine.find("cards"));
    assert_eq!(
        engine.node(label).unwrap().text.as_deref(),
        Some("This new card reads count: 0")
    );
    assert_eq!(engine.metrics().nodes_created, initial_created + 3);
    assert_eq!(
        engine.metrics().binding_evaluation_count,
        initial_evaluations + 1
    );
    assert!(
        engine
            .metrics()
            .bindings_recomputed_for_last_change
            .is_empty()
    );
    unchanged(&engine, &before);
    assert_eq!(engine.subscribers("count").len(), 2);
    let dirty = engine.take_dirty();
    assert!(dirty.text_measure.contains(&label));
    assert!(
        !dirty
            .text_measure
            .contains(&engine.find("static-label").unwrap())
    );
    engine
        .click(engine.find("increment-button").unwrap())
        .unwrap();
    assert_eq!(
        engine.binding(binding).unwrap().cached_value,
        "This new card reads count: 1"
    );
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        2
    );
    let before_remove = snapshot(&engine)
        .into_iter()
        .filter(|(id, _, _)| ![card, label, remove].contains(id))
        .collect::<Vec<_>>();
    let evaluations = engine.metrics().binding_evaluation_count;
    // Action can remove the button executing it without changing document state.
    assert_eq!(
        engine.click(remove).unwrap(),
        MutationResult {
            state_changed: false,
            view_changed: true
        }
    );
    assert_eq!(engine.metrics().binding_evaluation_count, evaluations);
    assert_eq!(engine.metrics().nodes_removed, 3);
    assert_eq!(engine.metrics().nodes_removed_for_last_change.len(), 3);
    assert!(engine.binding(binding).is_none());
    assert!(!engine.subscribers("count").contains(&binding));
    assert_eq!(engine.subscribers("count").len(), 1);
    for id in [card, label, remove] {
        assert!(engine.node(id).is_none());
    }
    for id in ["dynamic-card", "dynamic-label", "remove-button"] {
        assert!(engine.find(id).is_none());
    }
    unchanged(&engine, &before_remove);
    let dirty = engine.take_dirty();
    for id in [card, label, remove] {
        assert!(!dirty.text_measure.contains(&id));
        assert!(!dirty.layout.contains(&id));
        assert!(!dirty.paint.contains(&id));
        assert!(!dirty.hit_test.contains(&id));
    }
    engine.write_state("count", json!(2)).unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        1
    );
    engine.click(engine.find("append-button").unwrap()).unwrap();
    let replacement = engine.find("dynamic-label").unwrap();
    assert_ne!(
        replacement, label,
        "generational ID must not alias the deleted node"
    );
    assert_ne!(
        engine.node(replacement).unwrap().text_binding.unwrap(),
        binding
    );
    assert!(engine.node(label).is_none());
    assert_eq!(
        engine.node(replacement).unwrap().text.as_deref(),
        Some("This new card reads count: 2")
    );
}

#[test]
fn invalid_insertions_and_removals_are_atomic() {
    let mut engine = demo();
    engine.take_dirty();
    let before = snapshot(&engine);
    let initial_created = engine.metrics().nodes_created;
    let root = engine.root();
    let leaf = engine.find("heading").unwrap();
    let valid = || node(json!({"type":"text", "text":"new"}));
    assert!(engine.append_child(leaf, valid()).is_err());
    assert!(engine.append_child(NodeId::default(), valid()).is_err());
    assert!(
        engine
            .append_child(
                root,
                node(json!({"id":"heading", "type":"text", "text":"conflict"}))
            )
            .is_err()
    );
    assert!(engine.append_child(root, node(json!({"type":"container", "children":[{"id":"would-be-added", "type":"text", "text":"valid first"}, {"type":"text", "text":{"state":"missing"}}]}))).is_err());
    assert!(engine.append_child(root, node(json!({"type":"container", "children":[{"id":"duplicate", "type":"text", "text":"one"}, {"id":"duplicate", "type":"text", "text":"two"}]}))).is_err());
    assert!(
        engine
            .execute(Action::Remove {
                target: "missing".into()
            })
            .is_err()
    );
    assert!(
        engine
            .execute(Action::Append {
                parent: "missing".into(),
                node: Box::new(valid())
            })
            .is_err()
    );
    assert!(engine.remove_subtree(root).is_err());
    assert!(engine.remove_subtree(NodeId::default()).is_err());
    assert!(engine.find("would-be-added").is_none());
    assert_eq!(engine.metrics().nodes_created, initial_created);
    assert_eq!(engine.metrics().nodes_removed, 0);
    assert_eq!(engine.metrics().binding_evaluation_count, 1);
    unchanged(&engine, &before);
    let dirty = engine.take_dirty();
    assert!(dirty.structural.is_empty());
    assert!(dirty.layout.is_empty());
}

#[test]
fn removing_last_multi_key_and_constant_bindings_releases_every_edge() {
    let mut engine = Engine::new(parse(r#"{"version":1,"title":"cleanup","state":{"a":1,"b":2},"root":{"id":"root","type":"container","children":[]}}"#, "cleanup.json").unwrap()).unwrap();
    let root = engine.root();
    let subtree = engine.append_child(root, node(json!({"type":"container", "children":[
        {"id":"bound","type":"text","text":["concat",{"state":"a"},{"state":"b"},{"state":"a"}]},
        {"id":"constant","type":"text","text":["concat","fixed"]}
    ]}))).unwrap();
    let bound = engine
        .node(engine.find("bound").unwrap())
        .unwrap()
        .text_binding
        .unwrap();
    let constant = engine
        .node(engine.find("constant").unwrap())
        .unwrap()
        .text_binding
        .unwrap();
    assert_eq!(engine.subscribers("a").len(), 1);
    assert_eq!(engine.subscribers("b").len(), 1);
    engine.remove_subtree(subtree).unwrap();
    assert!(engine.subscribers("a").is_empty());
    assert!(engine.subscribers("b").is_empty());
    assert!(engine.binding(bound).is_none());
    assert!(engine.binding(constant).is_none());
    let evaluations = engine.metrics().binding_evaluation_count;
    assert_eq!(
        engine.write_state("a", json!(10)).unwrap(),
        MutationResult {
            state_changed: true,
            view_changed: false
        }
    );
    assert_eq!(
        engine.write_state("b", json!(20)).unwrap(),
        MutationResult {
            state_changed: true,
            view_changed: false
        }
    );
    assert_eq!(engine.metrics().binding_evaluation_count, evaluations);
    assert_eq!(engine.nodes().count(), 1);
}

#[test]
fn anonymous_nodes_can_be_appended_repeatedly_without_rebuilding() {
    let mut engine = demo();
    let before = snapshot(&engine);
    let parent = engine.find("cards").unwrap();
    let initial = engine.metrics().nodes_created;
    let ids: Vec<_> = (0..4)
        .map(|_| {
            engine
                .append_child(parent, node(json!({"type":"text","text":"item"})))
                .unwrap()
        })
        .collect();
    assert_eq!(engine.node(parent).unwrap().children, ids);
    assert_eq!(engine.metrics().nodes_created, initial + 4);
    engine.remove_subtree(ids[1]).unwrap();
    assert_eq!(
        engine.node(parent).unwrap().children,
        [ids[0], ids[2], ids[3]]
    );
    unchanged(&engine, &before);
}
