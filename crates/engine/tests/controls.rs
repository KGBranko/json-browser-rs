use json_browser_engine::{Dependency, Engine, MutationResult};
use json_browser_protocol::{Node, parse};
use serde_json::{Value, json};

fn fixture() -> Value {
    json!({"version":1,"title":"Controls","state":{"done":false,"priority":"normal","enabled":true,"tasks":[{"id":"a","done":false,"priority":"normal"}]},
    "persist":["tasks","priority"],"collections":{"tasks":{"key":"id","fields":{"done":false,"priority":"normal"}}},
    "root":{"type":"container","children":[
        {"type":"checkbox","id":"done","label":"Completed","value":{"state":"done"}},
        {"type":"select","id":"priority","label":"Priority","value":{"state":"priority"},"options":[{"value":"normal","label":"Normal"},{"value":"high","label":"High"}],"bindings":{"enabled":{"state":"enabled"}}},
        {"type":"text","id":"unrelated","text":{"state":"enabled"}},
        {"type":"repeat","id":"rows","collection":"tasks","template":{"type":"container","children":[
            {"type":"checkbox","id":"done","label":"Completed","value":{"item":"done"}},
            {"type":"select","id":"priority","label":"Priority","value":{"item":"priority"},"options":[{"value":"normal","label":"Normal"},{"value":"high","label":"High"}]}
        ]}}
    ]}})
}
fn engine() -> Engine {
    Engine::new(parse(&fixture().to_string(), "controls").unwrap()).unwrap()
}

#[test]
fn strict_controls_validate_hidden_append_and_empty_repeat_values_before_allocation() {
    let base = fixture();
    for bad in [
        json!({"type":"checkbox","label":"Done","value":true}),
        json!({"type":"checkbox","label":"Done","value":{"state":"priority"}}),
        json!({"type":"checkbox","label":"","value":{"state":"done"}}),
        json!({"type":"checkbox","label":"Done","value":{"state":"done"},"onClick":{"action":"toggle","path":"done"}}),
        json!({"type":"select","label":"Priority","value":{"state":"priority"},"options":[]}),
        json!({"type":"select","label":"Priority","value":{"state":"priority"},"options":[{"value":"high","label":"High"}]}),
        json!({"type":"select","label":"Priority","value":{"state":"priority"},"options":[{"value":"normal","label":"A"},{"value":"normal","label":"B"}]}),
    ] {
        let mut doc = base.clone();
        doc["root"]["children"][0] = bad.clone();
        assert!(parse(&doc.to_string(), "bad").is_err());
        doc["root"]["children"][0] = json!({"type":"button","text":"Append","onClick":{"action":"append","parent":"rows","node":bad}});
        assert!(parse(&doc.to_string(), "bad append").is_err());
    }
    let mut empty = base.clone();
    empty["state"]["tasks"] = json!([]);
    empty["root"]["children"][3]["template"]["children"][1]["value"] = json!({"item":"id"});
    assert!(parse(&empty.to_string(), "immutable key").is_err());
    let mut invalid = base.clone();
    invalid["state"]["tasks"][0]["priority"] = json!("unknown");
    assert!(parse(&invalid.to_string(), "bad record").is_err());
    let mut runtime = engine();
    let nodes = runtime.metrics().nodes_created;
    let candidate:Node=serde_json::from_value(json!({"type":"select","label":"Bad","value":{"state":"priority"},"options":[{"value":"other","label":"Other"}]})).unwrap();
    assert!(runtime.append_child(runtime.root(), candidate).is_err());
    assert_eq!(runtime.metrics().nodes_created, nodes);
}

#[test]
fn controls_use_exact_subscriptions_noops_and_checked_writes_with_stable_keyed_ids() {
    let mut engine = engine();
    let nodes: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let select = engine.find("priority").unwrap();
    let unrelated = engine
        .node(engine.find("unrelated").unwrap())
        .unwrap()
        .text_binding
        .unwrap();
    let evaluations = engine.binding(unrelated).unwrap().evaluation_count;
    engine.click(engine.find("done").unwrap()).unwrap();
    assert_eq!(engine.state("done"), Some(&json!(true)));
    engine.select_value(select, "high").unwrap();
    assert_eq!(
        engine.node(select).unwrap().text.as_deref(),
        Some("Priority: High")
    );
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        1
    );
    assert_eq!(
        engine.binding(unrelated).unwrap().evaluation_count,
        evaluations
    );
    assert_eq!(
        engine.select_value(select, "high").unwrap(),
        MutationResult::default()
    );
    assert!(engine.write_state("priority", json!("unknown")).is_err());
    engine.write_state("enabled", json!(false)).unwrap();
    assert_eq!(
        engine.select_value(select, "normal").unwrap(),
        MutationResult::default()
    );
    let repeat = engine.find("rows").unwrap();
    let row_select = engine.find_repeated(repeat, "a", "priority").unwrap();
    let row_check = engine.find_repeated(repeat, "a", "done").unwrap();
    engine.click(row_check).unwrap();
    engine.select_value(row_select, "high").unwrap();
    assert_eq!(
        engine.item_value("tasks", "a", "priority"),
        Some(&json!("high"))
    );
    let values = engine.state("tasks").unwrap().clone();
    let mut bad = values.clone();
    bad[0]["priority"] = json!("unknown");
    let revision = engine.persistent_revision();
    assert!(
        engine
            .write_item("tasks", "a", "priority", json!("unknown"))
            .is_err()
    );
    assert!(engine.write_state("tasks", bad.clone()).is_err());
    assert!(
        engine
            .restore_persistent_state(
                json!({"tasks":bad,"priority":"normal"})
                    .as_object()
                    .unwrap()
                    .clone()
            )
            .is_err()
    );
    assert_eq!(engine.state("tasks"), Some(&values));
    assert_eq!(engine.persistent_revision(), revision);
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), nodes);
    engine.remove_item("tasks", "a").unwrap();
    assert!(
        engine
            .subscribers_for(&Dependency::Item {
                collection: "tasks".into(),
                key: "a".into(),
                field: "priority".into()
            })
            .is_empty()
    );
    assert!(
        engine
            .insert_item(
                "tasks",
                json!({"priority":"unknown"}).as_object().unwrap().clone()
            )
            .is_err()
    );
    engine.insert_item("tasks", Default::default()).unwrap();
    assert_eq!(
        engine.item_value("tasks", "item-1", "priority"),
        Some(&json!("normal"))
    );
}
