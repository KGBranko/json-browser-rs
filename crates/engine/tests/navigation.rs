use json_browser_engine::{Engine, MutationResult};
use json_browser_protocol::{Action, Node, parse};
use serde_json::json;

#[test]
fn links_validate_before_allocation_and_only_activate_when_interactive() {
    let doc = json!({"version":1,"title":"Link","state":{"active":false,"label":"Open"},"root":{
        "type":"link","href":"next.json","text":{"state":"label"},"bindings":{"enabled":{"state":"active"}}
    }});
    let mut engine = Engine::new(parse(&doc.to_string(), "link").unwrap()).unwrap();
    let id = engine.root();
    engine.click(id).unwrap();
    assert!(engine.take_navigation_request().is_none());
    engine.write_state("active", json!(true)).unwrap();
    engine.write_state("label", json!("Help")).unwrap();
    assert_eq!(engine.node(id).unwrap().text.as_deref(), Some("Help"));
    engine.click(id).unwrap();
    assert_eq!(
        engine.take_navigation_request().as_deref(),
        Some("next.json")
    );
    for href in [
        json!(""),
        json!("file:///private.json"),
        json!({"state":"label"}),
    ] {
        let mut invalid = doc.clone();
        invalid["root"]["href"] = href;
        assert!(parse(&invalid.to_string(), "bad link").is_err());
    }
}

#[test]
fn navigation_is_a_host_request_with_no_state_binding_layout_or_node_work() {
    let doc = json!({"version":1,"title":"Host request","state":{"shown":true,"active":true,"count":0},"root":{"type":"container","children":[{"id":"button","type":"button","text":"Open","bindings":{"visible":{"state":"shown"},"enabled":{"state":"active"}},"onClick":{"action":"navigate","path":"missing.json"}},{"type":"text","text":{"state":"count"}}]}});
    let mut engine = Engine::new(parse(&doc.to_string(), "request.json").unwrap()).unwrap();
    engine.take_dirty();
    let button = engine.find("button").unwrap();
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let evaluations = engine.metrics().binding_evaluation_count;
    assert_eq!(engine.click(button).unwrap(), MutationResult::default());
    assert_eq!(
        engine.take_navigation_request(),
        Some("missing.json".into())
    );
    assert_eq!(engine.take_navigation_request(), None);
    assert_eq!(engine.metrics().binding_evaluation_count, evaluations);
    assert_eq!(engine.metrics().state_write_count, 0);
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    assert!(engine.pending_work().layout.is_empty() && engine.pending_work().paint.is_empty());
    for key in ["active", "shown"] {
        engine.write_state(key, json!(false)).unwrap();
        engine.take_dirty();
        assert_eq!(engine.click(button).unwrap(), MutationResult::default());
        assert!(engine.take_navigation_request().is_none());
        engine.write_state(key, json!(true)).unwrap();
        engine.take_dirty();
    }
    // Action execution must preserve work already queued by an earlier mutation.
    engine.write_state("count", json!(1)).unwrap();
    let dirty = format!("{:?}", engine.pending_work());
    engine
        .execute(Action::Navigate {
            path: "one.json".into(),
        })
        .unwrap();
    assert!(
        engine
            .execute(Action::Navigate {
                path: "http://example.com".into()
            })
            .is_err()
    );
    assert_eq!(engine.take_navigation_request(), Some("one.json".into()));
    engine
        .execute(Action::Navigate {
            path: "https://example.com/app.json".into(),
        })
        .unwrap();
    assert_eq!(
        engine.take_navigation_request(),
        Some("https://example.com/app.json".into())
    );
    assert_eq!(format!("{:?}", engine.pending_work()), dirty);
    let before = engine.metrics().nodes_created;
    let bad:Node=serde_json::from_value(json!({"type":"button","text":"Bad","onClick":{"action":"navigate","path":"//server/page.json"}})).unwrap();
    assert!(engine.append_child(engine.root(), bad).is_err());
    assert_eq!(engine.metrics().nodes_created, before);
}
