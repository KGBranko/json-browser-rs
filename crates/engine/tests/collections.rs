use json_browser_engine::{Dependency, Engine, MutationResult, NodeId};
use json_browser_protocol::{Node, parse};
use serde_json::{Value, json};

fn fixture() -> Engine {
    Engine::new(parse(r#"{"version":1,"title":"Keys","collections":{"tasks":{"key":"id","fields":{"title":"","done":false}}},"state":{"flag":true,"tasks":[{"id":"a","title":"A","done":false},{"id":"b","title":"B","done":true}]},"root":{"type":"container","children":[{"id":"count","type":"text","text":["count","tasks","done"]},{"id":"rows","type":"repeat","collection":"tasks","template":{"id":"row","type":"container","children":[{"id":"title","type":"input","value":{"item":"title"}},{"id":"lazy","type":"text","text":["if",{"state":"flag"},{"item":"title"},"inactive"]},{"id":"toggle","type":"button","text":"Toggle","onClick":{"action":"toggleitem","path":"done"}},{"id":"remove","type":"button","text":"Remove","onClick":{"action":"removeitem"}}]}}]}}"#, "keys.json").unwrap()).unwrap()
}
fn row(engine: &Engine, key: &str, id: &str) -> NodeId {
    engine
        .find_repeated(engine.find("rows").unwrap(), key, id)
        .unwrap()
}
fn dependency(key: &str, field: &str) -> Dependency {
    Dependency::Item {
        collection: "tasks".into(),
        key: key.into(),
        field: field.into(),
    }
}

#[test]
fn insert_and_draft_resets_share_one_checked_write() {
    let doc = json!({
        "version":1, "title":"Task draft", "persist":["minutes"],
        "state":{"draft":"", "minutes":10, "category":"general", "tasks":[]},
        "collections":{"tasks":{"key":"id","fields":{"title":"","minutes":0}}},
        "root":{"type":"container","children":[
            {"type":"button","id":"add","text":"Add","bindings":{"enabled":["nonblank",{"state":"draft"}]},"onClick":{"action":"insert",
                "collection":"tasks","value":{"title":{"state":"draft"},"minutes":{"state":"minutes"}},
                "resetState":["draft","minutes"]}},
            {"type":"repeat","collection":"tasks","template":{"type":"input","value":{"item":"title"}}},
            {"type":"text","id":"status","text":["concat",{"state":"draft"},["count","tasks"]]}
        ]}
    });
    let mut engine = Engine::new(parse(&doc.to_string(), "draft.json").unwrap()).unwrap();
    let add = engine.find("add").unwrap();
    assert!(!engine.node(add).unwrap().enabled);
    engine.write_state("draft", json!("  \n\u{a0}")).unwrap();
    assert!(!engine.node(add).unwrap().enabled);
    engine
        .restore_persistent_state([("minutes".into(), json!(25))].into_iter().collect())
        .unwrap();
    engine.write_state("category", json!("travel")).unwrap();
    engine.write_state("draft", json!("Two\nlines")).unwrap();
    assert!(engine.click(add).is_err());
    assert_eq!(engine.state("tasks"), Some(&json!([])));
    assert_eq!(engine.state("draft"), Some(&json!("Two\nlines")));
    assert_eq!(engine.state("minutes"), Some(&json!(25)));

    engine.write_state("draft", json!("Plan route")).unwrap();
    assert!(engine.node(add).unwrap().enabled);
    // A control added after editing can make the original default invalid.
    let select: Node = serde_json::from_value(json!({"type":"select","label":"Task",
        "value":{"state":"draft"},"options":[{"value":"Plan route","label":"Plan route"}]}))
    .unwrap();
    let guard = engine.append_child(engine.root(), select).unwrap();
    assert!(engine.click(add).is_err());
    assert_eq!(engine.state("tasks"), Some(&json!([])));
    assert_eq!(engine.state("draft"), Some(&json!("Plan route")));
    assert_eq!(engine.state("minutes"), Some(&json!(25)));
    engine.remove_subtree(guard).unwrap();

    let status = engine
        .node(engine.find("status").unwrap())
        .unwrap()
        .text_binding
        .unwrap();
    let evaluations = engine.binding(status).unwrap().evaluation_count;
    engine.click(add).unwrap();
    assert_eq!(
        engine.state("tasks"),
        Some(&json!([{"id":"item-1","title":"Plan route","minutes":25}]))
    );
    assert_eq!(engine.state("draft"), Some(&json!("")));
    assert!(!engine.node(add).unwrap().enabled);
    assert_eq!(engine.state("minutes"), Some(&json!(10)));
    assert_eq!(engine.state("category"), Some(&json!("travel")));
    assert_eq!(
        engine.binding(status).unwrap().evaluation_count,
        evaluations + 1
    );
}
#[test]
fn field_writes_are_selective_lazy_and_noop_and_keys_survive_reordering() {
    let mut engine = fixture();
    engine.take_dirty();
    let a = row(&engine, "a", "title");
    let b = row(&engine, "b", "title");
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    engine.edit_text(a, "Changed".into()).unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        2
    );
    assert_eq!(
        engine.item_value("tasks", "a", "title"),
        Some(&json!("Changed"))
    );
    assert_eq!(engine.node(b).unwrap().text.as_deref(), Some("B"));
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    assert_eq!(
        engine
            .write_item("tasks", "a", "title", json!("Changed"))
            .unwrap(),
        MutationResult::default()
    );
    engine.write_state("flag", json!(false)).unwrap();
    assert_eq!(engine.subscribers_for(&dependency("a", "title")).len(), 1);
    engine
        .write_item("tasks", "a", "title", json!("Hidden branch"))
        .unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        1
    );
    let mut items = engine.state("tasks").unwrap().clone();
    items.as_array_mut().unwrap().reverse();
    engine.write_state("tasks", items).unwrap();
    assert_eq!(
        engine.find_repeated(engine.find("rows").unwrap(), "a", "title"),
        Some(a)
    );
    assert_eq!(
        engine.node(engine.find("rows").unwrap()).unwrap().children,
        vec![row(&engine, "b", "row"), row(&engine, "a", "row")]
    );
    assert!(engine.metrics().nodes_created_for_last_change.is_empty());
    assert!(engine.metrics().nodes_removed_for_last_change.is_empty());
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        1
    );
    engine.click(row(&engine, "a", "toggle")).unwrap();
    assert_eq!(
        engine
            .node(engine.find("count").unwrap())
            .unwrap()
            .text
            .as_deref(),
        Some("2")
    );
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        1
    );
}
#[test]
fn insert_remove_empty_reinsert_and_validation_are_atomic_with_complete_cleanup() {
    let mut engine = fixture();
    engine.take_dirty();
    let a = row(&engine, "a", "title");
    let old_b = row(&engine, "b", "title");
    let bindings = engine.node(old_b).unwrap().bindings.clone();
    engine.click(row(&engine, "b", "remove")).unwrap();
    assert!(engine.node(old_b).is_none());
    assert!(bindings.iter().all(|id| engine.binding(*id).is_none()));
    for field in ["title", "done"] {
        assert!(engine.subscribers_for(&dependency("b", field)).is_empty());
    }
    assert_eq!(row(&engine, "a", "title"), a);
    engine.click(row(&engine, "a", "remove")).unwrap();
    assert_eq!(engine.state("tasks"), Some(&json!([])));
    engine
        .insert_item(
            "tasks",
            serde_json::Map::from_iter([("title".into(), json!("New"))]),
        )
        .unwrap();
    let new = row(&engine, "item-1", "title");
    assert_ne!(new, a);
    assert_ne!(new, old_b);
    assert_eq!(
        engine.item_value("tasks", "item-1", "done"),
        Some(&json!(false))
    );
    let current = engine.state("tasks").unwrap().clone();
    let nodes = engine.metrics().nodes_created;
    for bad in [
        json!([{"id":"x","title":"Good","done":false},{"id":"x","title":"Other","done":false}]),
        json!([{"id":"x","title":0,"done":false}]),
        json!([{"id":"x","title":"line\nbreak","done":false}]),
    ] {
        assert!(engine.write_state("tasks", bad).is_err());
        assert_eq!(engine.state("tasks"), Some(&current));
        assert_eq!(engine.metrics().nodes_created, nodes);
    }
    assert!(
        engine
            .write_item("tasks", "item-1", "id", json!("new-key"))
            .is_err()
    );
    assert!(
        engine
            .write_item("tasks", "missing", "title", json!("x"))
            .is_err()
    );
    assert!(engine.edit_text(old_b, "stale".into()).is_err());
    assert!(engine.remove_subtree(new).is_err());
    let candidate: Node = serde_json::from_value(json!({"type":"text","text":"outside"})).unwrap();
    assert!(
        engine
            .append_child(engine.find("rows").unwrap(), candidate)
            .is_err()
    );
    let bad:Node=serde_json::from_value(json!({"type":"repeat","collection":"tasks","template":{"type":"text","text":{"item":"missing"}}})).unwrap();
    assert!(engine.append_child(engine.root(), bad).is_err());
    assert_eq!(engine.metrics().nodes_created, nodes);
    engine.remove_subtree(engine.find("rows").unwrap()).unwrap();
    assert!(
        engine
            .find_repeated(engine.root(), "item-1", "title")
            .is_none()
    );
    assert!(
        engine
            .subscribers_for(&dependency("item-1", "title"))
            .is_empty()
    );
    engine
        .write_item("tasks", "item-1", "title", json!("No view"))
        .unwrap();
    assert!(
        engine
            .metrics()
            .bindings_recomputed_for_last_change
            .is_empty()
    );
}
#[test]
fn ten_thousand_record_fields_do_not_reconcile_or_reevaluate_other_rows() {
    let items: Vec<Value> = (0..10_000)
        .map(|i| json!({"id":format!("key-{i}"),"title":"Original"}))
        .collect();
    let doc = json!({"version":1,"title":"Field scale","collections":{"tasks":{"key":"id","fields":{"title":""}}},"state":{"tasks":items},"root":{"type":"repeat","collection":"tasks","template":{"type":"container","children":[{"id":"title","type":"input","value":{"item":"title"}},{"type":"text","text":{"item":"title"}}]}}});
    let mut engine = Engine::new(parse(&doc.to_string(), "large.json").unwrap()).unwrap();
    engine.take_dirty();
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let unchanged = engine
        .find_repeated(engine.root(), "key-1", "title")
        .unwrap();
    let allocation = engine
        .node(unchanged)
        .unwrap()
        .text
        .as_ref()
        .unwrap()
        .as_ptr();
    engine
        .write_item("tasks", "key-0", "title", json!("Changed"))
        .unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        2
    );
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    assert_eq!(
        engine
            .node(unchanged)
            .unwrap()
            .text
            .as_ref()
            .unwrap()
            .as_ptr(),
        allocation
    );
    let dirty = engine.take_dirty();
    assert!(dirty.structural.is_empty());
    assert_eq!(dirty.text_measure.len(), 2);
    assert_eq!(dirty.layout.len(), 4);
    assert!(engine.metrics().nodes_created_for_last_change.is_empty());
    assert_eq!(engine.metrics().nodes_removed, 0);
}

#[test]
fn replacement_notifies_surviving_field_reads_once_and_new_bindings_see_final_state() {
    let doc = json!({"version":1,"title":"Replacement","collections":{"tasks":{"key":"id","fields":{"title":"","done":false}}},"state":{"tasks.a.title":"literal key","tasks":[{"id":"a","title":"A","done":false}]},"root":{"type":"container","children":[{"id":"literal","type":"text","text":{"state":"tasks.a.title"}},{"id":"rows","type":"repeat","collection":"tasks","template":{"id":"label","type":"text","text":["concat",{"item":"title"}," / ",["count","tasks","done"]]}}]}});
    let mut engine = Engine::new(parse(&doc.to_string(), "replace.json").unwrap()).unwrap();
    engine.take_dirty();
    let repeat = engine.find("rows").unwrap();
    let a = engine.find_repeated(repeat, "a", "label").unwrap();
    engine
        .write_state(
            "tasks",
            json!([{"id":"a","title":"Changed","done":true},{"id":"b","title":"New","done":true}]),
        )
        .unwrap();
    let b = engine.find_repeated(repeat, "b", "label").unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        1
    );
    assert_eq!(
        engine
            .binding(engine.node(b).unwrap().text_binding.unwrap())
            .unwrap()
            .evaluation_count,
        1
    );
    assert_eq!(engine.node(a).unwrap().text.as_deref(), Some("Changed / 2"));
    assert_eq!(engine.node(b).unwrap().text.as_deref(), Some("New / 2"));
    assert_eq!(
        engine
            .node(engine.find("literal").unwrap())
            .unwrap()
            .text
            .as_deref(),
        Some("literal key")
    );
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    engine
        .write_state("tasks.a.title", json!("Separate"))
        .unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        1
    );
    assert_eq!(engine.node(a).unwrap().text.as_deref(), Some("Changed / 2"));
    let unchanged = engine.state("tasks").unwrap().clone();
    assert_eq!(
        engine.write_state("tasks", unchanged).unwrap(),
        MutationResult::default()
    );
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
}
