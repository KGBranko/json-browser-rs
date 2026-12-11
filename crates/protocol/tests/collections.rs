use json_browser_protocol::parse;
use serde_json::{Value, json};

fn document() -> Value {
    json!({"version":1,"title":"Collection validation","collections":{"tasks":{"key":"id","fields":{"title":"","done":false}}},"state":{"tasks":[]},"root":{"type":"repeat","collection":"tasks","template":{"id":"row","type":"container","children":[{"id":"title","type":"input","value":{"item":"title"}},{"type":"button","text":"Remove","onClick":{"action":"removeitem"}}]}}})
}
fn rejects(doc: &Value, path: &str) {
    let error = parse(&doc.to_string(), "collections.json")
        .unwrap_err()
        .to_string();
    assert!(error.contains(path), "{error}");
}

#[test]
fn insert_reset_targets_are_unique_scalar_state_keys() {
    let mut doc = document();
    doc["state"]["draft"] = json!("");
    doc["root"] = json!({"type":"button","text":"Add","onClick":{
        "action":"insert","collection":"tasks","value":{},"resetState":["draft"]}});
    parse(&doc.to_string(), "draft.json").unwrap();
    for (keys, path) in [
        (json!(["absent"]), "resetState[0]"),
        (json!(["tasks"]), "resetState[0]"),
        (json!(["draft", "draft"]), "resetState[1]"),
    ] {
        doc["root"]["onClick"]["resetState"] = keys;
        rejects(&doc, path);
    }
}
#[test]
fn empty_arrays_still_validate_templates_and_records_match_fixed_schema() {
    parse(&document().to_string(), "empty.json").unwrap();
    for records in [
        json!([{"id":"a","title":"A","done":false},{"id":"a","title":"B","done":true}]),
        json!([{"id":1,"title":"A","done":false}]),
        json!([{"id":"","title":"A","done":false}]),
        json!([{"id":"a","title":"A"}]),
        json!([{"id":"a","title":"A","done":false,"extra":0}]),
        json!([{"id":"a","title":2,"done":false}]),
        json!([{"id":"a","title":"A\nB","done":false}]),
        json!([{"id":"a","title":"A","done":{}}]),
        json!({}),
    ] {
        let mut doc = document();
        doc["state"]["tasks"] = records;
        rejects(&doc, "state.tasks");
    }
    let mut doc = document();
    doc["root"]["template"]["children"][0]["value"] = json!({"item":"missing"});
    rejects(&doc, "template.children[0].value");
    doc["root"]["template"]["children"][0]["value"] = json!({"item":"id"});
    rejects(&doc, "value.item");
    doc = document();
    doc["collections"]["tasks"]["fields"]["id"] = json!("");
    rejects(&doc, "state.tasks");
    doc = document();
    doc["collections"]["tasks"]["fields"]["title"] = json!([]);
    rejects(&doc, "state.tasks");
}
#[test]
fn scoped_expressions_actions_and_repeats_reject_invalid_inactive_content() {
    for template in [
        json!({"type":"repeat","collection":"tasks","template":{"type":"text","text":"Nested"}}),
        json!({"type":"text","text":["if",true,"ok",{"item":"missing"}]}),
        json!({"type":"button","text":"Bad","onClick":{"action":"setitem","path":"id","value":"new"}}),
        json!({"type":"button","text":"Bad","onClick":{"action":"toggleitem","path":"title"}}),
        json!({"type":"button","text":"Bad","onClick":{"action":"setitem","path":"done","value":["if",true,false,"bad"]}}),
        json!({"type":"button","text":"Bad","onClick":{"action":"remove","target":"row"}}),
        json!({"type":"button","text":"Bad","onClick":{"action":"insert","collection":"tasks","value":{"id":"supplied"}}}),
        json!({"type":"text","text":["count","tasks","title"]}),
        json!({"type":"text","text":["eq",true,1]}),
        json!({"type":"text","text":["nonblank",{"item":"done"}]}),
        json!({"type":"text","text":["any","tasks","title"]}),
        json!({"type":"text","text":["any","absent"]}),
        json!({"type":"text","text":["has","tasks",1]}),
        json!({"type":"text","text":["count","missing"]}),
        json!({"type":"text","text":{"state":"tasks"}}),
    ] {
        let mut doc = document();
        doc["root"]["template"] = template;
        rejects(&doc, "root.template");
    }
    for root in [
        json!({"type":"text","text":{"item":"title"}}),
        json!({"type":"button","text":"Bad","onClick":{"action":"removeitem"}}),
        json!({"type":"button","text":"Bad","onClick":{"action":"setitem","path":"title","value":"x"}}),
    ] {
        let mut doc = document();
        doc["root"] = root;
        rejects(&doc, "root");
    }
}
#[test]
fn task_manager_is_a_valid_collection_reference_and_ids_are_local_to_templates() {
    parse(
        include_str!("../../../examples/task-manager.json"),
        "task-manager.json",
    )
    .unwrap();
    let mut doc = document();
    let template = doc["root"].clone();
    doc["root"] = json!({"type":"container","children":[template.clone(),template]});
    parse(&doc.to_string(), "two-views.json").unwrap();
    doc["root"]["children"][0]["template"]["children"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"title","type":"text","text":"duplicate"}));
    rejects(&doc, "template.children[2].id");
}
