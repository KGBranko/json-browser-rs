use json_browser_engine::Engine;
use json_browser_protocol::{Action, parse};
use serde_json::{Value, json};

fn document() -> Value {
    json!({"version":1,"title":"Persistent tasks","persist":["tasks","name"],
    "collections":{"tasks":{"key":"id","fields":{"title":"","done":false}}},
    "state":{"tasks":[{"id":"a","title":"Authored","done":false}],"name":"Ada","ephemeral":"local","busy":false,"error":""},
    "root":{"type":"container","children":[
        {"type":"input","id":"name","value":{"state":"name"}},
        {"type":"text","id":"ephemeral","text":{"state":"ephemeral"}},
        {"type":"repeat","id":"rows","collection":"tasks","template":{"type":"text","id":"title","text":{"item":"title"}}},
        {"type":"button","id":"reset","text":"Reset","onClick":{"action":"resetpersisted"}}
    ]}})
}
fn engine() -> Engine {
    Engine::new(parse(&document().to_string(), "persistent").unwrap()).unwrap()
}

#[test]
fn persistence_declaration_and_nested_feedback_validate_before_allocation() {
    for persist in [
        json!(null),
        json!(["missing"]),
        json!(["tasks", "tasks"]),
        json!([]),
    ] {
        let mut value = document();
        value["persist"] = persist;
        assert!(parse(&value.to_string(), "bad persist").is_err());
    }
    let mut value = document();
    value["persist"] = json!(["busy"]);
    value["root"]["children"][0] = json!({"type":"button","text":"Hidden request","bindings":{"visible":false},"onClick":{
        "action":"request","method":"GET","url":"api","response":{},"loading":"busy","error":"error"
    }});
    assert!(parse(&value.to_string(), "feedback").is_err());
    let mut engine = engine();
    let before = engine.metrics().nodes_created;
    let node = serde_json::from_value(json!({"type":"button","text":"Invalid feedback","onClick":{
        "action":"request","method":"GET","url":"api","response":{},"loading":"busy","error":"name"
    }}))
    .unwrap();
    assert!(engine.append_child(engine.root(), node).is_err());
    assert_eq!(engine.metrics().nodes_created, before);
}

#[test]
fn restore_is_atomic_validates_all_types_and_preserves_surviving_ids() {
    let mut engine = engine();
    let repeat = engine.find("rows").unwrap();
    let row = engine.find_repeated(repeat, "a", "title").unwrap();
    let unrelated = engine
        .node(engine.find("ephemeral").unwrap())
        .unwrap()
        .text_binding
        .unwrap();
    let count = engine.binding(unrelated).unwrap().evaluation_count;
    for values in [
        json!({"tasks":[]}),
        json!({"tasks":[],"name":7}),
        json!({"tasks":[],"name":"bad\ninput"}),
        json!({"tasks":[{"id":"x","title":"Bad","done":"wrong"}],"name":"Grace"}),
        json!({"tasks":[],"name":"Grace","busy":true}),
    ] {
        let before = engine.metrics().nodes_created;
        assert!(
            engine
                .restore_persistent_state(values.as_object().unwrap().clone())
                .is_err()
        );
        assert_eq!(engine.state("name"), Some(&json!("Ada")));
        assert_eq!(engine.metrics().nodes_created, before);
        assert_eq!(engine.persistent_revision(), 0);
    }
    let values = json!({"tasks":[{"id":"a","title":"Saved","done":true},{"id":"b","title":"Added","done":false}],"name":"Grace"});
    engine
        .restore_persistent_state(values.as_object().unwrap().clone())
        .unwrap();
    assert_eq!(engine.find_repeated(repeat, "a", "title"), Some(row));
    assert_eq!(engine.node(row).unwrap().text.as_deref(), Some("Saved"));
    assert_eq!(engine.binding(unrelated).unwrap().evaluation_count, count);
    assert_eq!(engine.persistent_defaults()["name"], json!("Ada"));
    assert_eq!(
        engine.persistent_defaults()["tasks"][0]["title"],
        json!("Authored")
    );
    let revision = engine.persistent_revision();
    engine
        .restore_persistent_state(values.as_object().unwrap().clone())
        .unwrap();
    engine.write_state("ephemeral", json!("changed")).unwrap();
    assert_eq!(engine.persistent_revision(), revision);
    engine
        .write_item("tasks", "a", "title", json!("Field edit"))
        .unwrap();
    assert_eq!(engine.persistent_revision(), revision + 1);
    engine
        .write_item("tasks", "a", "title", json!("Field edit"))
        .unwrap();
    assert_eq!(engine.persistent_revision(), revision + 1);
}

#[test]
fn reset_is_an_explicit_host_request_and_rejects_active_application_work() {
    let mut engine = engine();
    engine.execute(Action::ResetPersisted).unwrap();
    assert!(engine.take_persistent_reset_request());
    assert!(!engine.take_persistent_reset_request());
    assert_eq!(engine.persistent_revision(), 0);
    engine.execute(serde_json::from_value(json!({"action":"request","method":"GET","url":"api","response":{},"loading":"busy","error":"error"})).unwrap()).unwrap();
    assert!(engine.execute(Action::ResetPersisted).is_err());
    assert!(!engine.take_persistent_reset_request());
}
