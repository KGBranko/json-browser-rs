use json_browser_engine::{Engine, MAX_REQUEST_BYTES};
use json_browser_protocol::{Action, parse};
use serde_json::{Value, json};

fn action(method: &str) -> Value {
    let mut value = json!({"action":"request","method":method,"url":"api/tasks","response":{"tasks":"tasks","message":"message"},"loading":"busy","error":"error"});
    if method == "POST" {
        value["body"] = json!({"tasks":{"state":"tasks"},"nested":[{"state":"message"},true,null]});
    }
    value
}
fn document() -> Value {
    json!({"version":1,"title":"Requests","collections":{"tasks":{"key":"id","fields":{"title":"","done":false}}},
    "state":{"tasks":[{"id":"a","title":"Before","done":false}],"busy":false,"error":"old error","message":"old","unrelated":"untouched"},
    "root":{"type":"container","children":[
        {"type":"button","id":"load","text":"Load","onClick":action("GET")},
        {"type":"text","id":"summary","text":["concat",{"state":"message"},":",["count","tasks"],":",{"state":"busy"}]},
        {"type":"text","id":"unrelated","text":{"state":"unrelated"}},
        {"type":"repeat","id":"rows","collection":"tasks","template":{"type":"text","id":"title","text":["concat",{"item":"title"},"-",{"state":"message"}]}}
    ]}})
}
fn engine() -> Engine {
    Engine::new(parse(&document().to_string(), "requests").unwrap()).unwrap()
}

#[test]
fn strict_request_actions_validate_hidden_and_appended_payloads_before_allocation() {
    for (key, value) in [
        ("method", json!("PUT")),
        ("url", json!("http://example.com/api")),
        ("loading", json!("message")),
        ("error", json!("missing")),
        ("response", json!({"busy":"busy"})),
        ("response", json!({"missing":"x"})),
        ("body", json!({"state":"missing"})),
        ("headers", json!({})),
        ("body", json!({"x":1})),
    ] {
        let mut doc = document();
        doc["root"]["children"][0]["onClick"][key] = value;
        assert!(parse(&doc.to_string(), "invalid").is_err(), "{key}");
    }
    let mut doc = document();
    doc["root"]["children"][0]["onClick"] = action("POST");
    assert!(parse(&doc.to_string(), "POST").is_ok());
    let mut engine = engine();
    let before = engine.metrics().nodes_created;
    let node=serde_json::from_value(json!({"type":"button","text":"bad","onClick":{"action":"request","method":"GET","url":"api","loading":"busy","error":"error","response":{"missing":"x"}}})).unwrap();
    assert!(engine.append_child(engine.root(), node).is_err());
    assert_eq!(engine.metrics().nodes_created, before);
}

#[test]
fn response_commit_is_atomic_preserves_keyed_ids_and_evaluates_each_subscriber_once() {
    let mut engine = engine();
    let repeat = engine.find("rows").unwrap();
    let row = engine.find_repeated(repeat, "a", "title").unwrap();
    let summary = engine
        .node(engine.find("summary").unwrap())
        .unwrap()
        .text_binding
        .unwrap();
    let unrelated = engine
        .node(engine.find("unrelated").unwrap())
        .unwrap()
        .text_binding
        .unwrap();
    let unrelated_count = engine.binding(unrelated).unwrap().evaluation_count;
    engine.click(engine.find("load").unwrap()).unwrap();
    assert_eq!(engine.state("busy"), Some(&json!(true)));
    let request = engine.take_application_request().unwrap();
    assert!(engine.take_application_request().is_none());
    let count = engine.binding(summary).unwrap().evaluation_count;
    assert!(
        engine
            .execute(serde_json::from_value::<Action>(action("GET")).unwrap())
            .is_err()
    );
    let changed=engine.complete_application_request(request.id,Ok(json!({"tasks":[{"id":"b","title":"New","done":false},{"id":"a","title":"After","done":true}],"message":"new"}))).unwrap();
    assert!(changed.view_changed);
    assert_eq!(engine.find_repeated(repeat, "a", "title"), Some(row));
    assert_eq!(engine.node(row).unwrap().text.as_deref(), Some("After-new"));
    let new = engine.find_repeated(repeat, "b", "title").unwrap();
    assert_eq!(engine.node(new).unwrap().text.as_deref(), Some("New-new"));
    assert_eq!(
        engine
            .binding(engine.node(new).unwrap().text_binding.unwrap())
            .unwrap()
            .evaluation_count,
        1
    );
    assert_eq!(engine.binding(summary).unwrap().evaluation_count, count + 1);
    assert_eq!(
        engine.binding(unrelated).unwrap().evaluation_count,
        unrelated_count
    );
    assert_eq!(engine.state("busy"), Some(&json!(false)));
    assert_eq!(engine.state("error"), Some(&json!("")));
    let writes = engine.metrics().state_write_count;
    let values = [
        ("tasks".to_owned(), engine.state("tasks").unwrap().clone()),
        ("message".to_owned(), json!("new")),
    ]
    .into_iter()
    .collect();
    assert!(!engine.write_states(values).unwrap().state_changed);
    assert_eq!(engine.metrics().state_write_count, writes);
    assert!(
        engine
            .metrics()
            .bindings_recomputed_for_last_change
            .is_empty()
    );
}

#[test]
fn bad_response_preserves_all_data_and_pending_request_rejects_stale_completions() {
    for result in [
        Err("network\nfailed".into()),
        Ok(json!({"tasks":[{"id":"a","title":"Bad","done":"wrong"}],"message":"changed"})),
        Ok(json!({"tasks":[],"message":4})),
        Ok(json!({"message":"missing tasks"})),
        Ok(json!([])),
    ] {
        let mut engine = engine();
        let data = engine.state("tasks").unwrap().clone();
        engine.click(engine.find("load").unwrap()).unwrap();
        let request = engine.take_application_request().unwrap();
        assert!(
            engine
                .complete_application_request(request.id + 1, Ok(json!({})))
                .is_err()
        );
        engine
            .complete_application_request(request.id, result)
            .unwrap();
        assert_eq!(engine.state("tasks"), Some(&data));
        assert_eq!(engine.state("message"), Some(&json!("old")));
        assert!(!engine.state("error").unwrap().as_str().unwrap().is_empty());
        assert_eq!(engine.state("busy"), Some(&json!(false)));
        assert!(
            engine
                .complete_application_request(request.id, Ok(json!({})))
                .is_err()
        );
    }
}

#[test]
fn post_snapshots_json_state_and_bounds_expansion_before_admission() {
    let mut engine = engine();
    engine
        .execute(serde_json::from_value(action("POST")).unwrap())
        .unwrap();
    let request = engine.take_application_request().unwrap();
    let body: Value = serde_json::from_slice(request.body.as_ref().unwrap()).unwrap();
    assert_eq!(body["tasks"], engine.state("tasks").unwrap().clone());
    engine.write_state("message", json!("edited")).unwrap();
    assert_eq!(body["nested"][0], "old");
    engine.cancel_application_request();
    assert!(
        engine
            .complete_application_request(request.id, Ok(json!({})))
            .is_err()
    );
    engine.write_state("busy", json!(false)).unwrap();
    engine
        .write_state("message", json!("x".repeat(MAX_REQUEST_BYTES / 2 + 1)))
        .unwrap();
    let mut post = action("POST");
    post["body"] = json!([{"state":"message"},{"state":"message"}]);
    engine
        .execute(serde_json::from_value(post).unwrap())
        .unwrap();
    assert!(
        engine
            .state("error")
            .unwrap()
            .as_str()
            .unwrap()
            .contains("2 MiB")
    );
    assert_eq!(engine.state("busy"), Some(&json!(false)));
    assert!(engine.take_application_request().is_none());
}
