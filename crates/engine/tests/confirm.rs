use json_browser_engine::Engine;
use json_browser_protocol::parse;
use serde_json::json;

#[test]
fn packed_preview_tracks_the_same_rows_as_removal_and_guards_against_stale_approval() {
    let doc = include_str!("../../../examples/packing-list.json");
    let mut engine = Engine::new(parse(doc, "packing list").unwrap()).unwrap();
    let button = engine.find("remove-packed").unwrap();
    engine.click(button).unwrap();
    assert!(engine.removal_preview().unwrap().items.is_empty());
    engine.finish_confirmation(false).unwrap();

    engine
        .write_item("items", "map", "packed", json!(true))
        .unwrap();
    engine
        .write_item("items", "map", "name", json!("Trail map"))
        .unwrap();
    let before = engine.state("items").unwrap().clone();
    engine.click(button).unwrap();
    let preview = engine.removal_preview().unwrap();
    assert_eq!((preview.items.len(), preview.total), (1, 2));
    assert_eq!(preview.items[0].position, 2);
    assert_eq!(preview.items[0].label, "Trail map");
    engine.finish_confirmation(false).unwrap();
    assert_eq!(engine.state("items"), Some(&before));

    engine.click(button).unwrap();
    engine
        .write_item("items", "water", "packed", json!(true))
        .unwrap();
    assert!(engine.finish_confirmation(true).is_err());
    assert_eq!(engine.state("items").unwrap().as_array().unwrap().len(), 2);
    assert!(engine.confirmation_message().is_none());
    engine
        .write_item("items", "water", "packed", json!(false))
        .unwrap();
    engine
        .write_item("items", "map", "name", json!(" "))
        .unwrap();
    engine.click(button).unwrap();
    assert_eq!(engine.removal_preview().unwrap().items[0].label, "map");
    engine.finish_confirmation(true).unwrap();
    assert_eq!(engine.state("items"), Some(&json!([before[0]])));
    assert!(!engine.finish_confirmation(true).unwrap().state_changed);
}

#[test]
fn preview_labels_validate_against_the_removal_collection() {
    let mut doc: serde_json::Value =
        serde_json::from_str(include_str!("../../../examples/packing-list.json")).unwrap();
    let mut action = json!({"action":"confirm","message":"Remove?","then":{
        "action":"removeby","collection":"items","field":"id","value":"water"
    }});
    doc["root"] = json!({"type":"button","id":"remove","text":"Remove","onClick":action});
    let mut engine = Engine::new(parse(&doc.to_string(), "list").unwrap()).unwrap();
    engine.click(engine.find("remove").unwrap()).unwrap();
    assert_eq!(engine.removal_preview().unwrap().items[0].label, "water");
    for label in ["missing", "packed"] {
        doc["root"]["onClick"]["previewLabel"] = json!(label);
        assert!(
            parse(&doc.to_string(), "list")
                .unwrap_err()
                .0
                .contains("previewLabel")
        );
    }
    action["then"] = json!({"action":"alert","message":"OK"});
    action["previewLabel"] = json!("name");
    doc["root"]["onClick"] = action;
    assert!(
        parse(&doc.to_string(), "list")
            .unwrap_err()
            .0
            .contains("previewLabel")
    );
}

#[test]
fn confirmed_actions_keep_their_source_and_execute_once() {
    let doc = json!({"version":1,"title":"Row confirmation",
        "state":{"active":true,"rows":[{"id":"a","label":"First"},{"id":"b","label":"Second"}]},
        "collections":{"rows":{"key":"id","fields":{"label":""}}},
        "root":{"type":"repeat","collection":"rows","template":{
            "type":"button","id":"remove","text":"Remove","bindings":{"enabled":{"state":"active"}},
            "onClick":{"action":"confirm","message":["concat","Remove ",{"item":"label"},"?"],
                       "then":{"action":"removeitem"}}}}});
    let mut engine = Engine::new(parse(&doc.to_string(), "rows").unwrap()).unwrap();
    let first = engine.find_repeated(engine.root(), "a", "remove").unwrap();
    let second = engine.find_repeated(engine.root(), "b", "remove").unwrap();
    engine.click(second).unwrap();
    assert_eq!(engine.confirmation_message(), Some("Remove Second?"));
    engine.finish_confirmation(false).unwrap();
    engine.finish_confirmation(true).unwrap();
    assert_eq!(engine.state("rows"), Some(&doc["state"]["rows"]));
    engine.click(second).unwrap();
    engine.write_state("active", json!(false)).unwrap();
    engine.finish_confirmation(true).unwrap();
    assert!(engine.node(second).is_some());
    engine.write_state("active", json!(true)).unwrap();
    engine.click(second).unwrap();
    engine.finish_confirmation(true).unwrap();
    assert!(engine.node(second).is_none());
    assert!(engine.node(first).is_some());
    assert!(engine.confirmation_message().is_none());
}

#[test]
fn wrapped_actions_keep_validation_and_host_authority_checks() {
    let mut doc = json!({"version":1,"title":"Preflight","root":{"type":"button","text":"Go",
        "onClick":{"action":"confirm","message":"Proceed?","then":{"action":"resetpersisted"}}}});
    assert!(
        parse(&doc.to_string(), "test")
            .unwrap_err()
            .0
            .contains("persist")
    );
    doc["root"]["onClick"]["then"] = json!({"action":"set","path":"missing","value":"x"});
    assert!(
        parse(&doc.to_string(), "test")
            .unwrap_err()
            .0
            .contains("root.onClick.then.path")
    );
    doc["root"]["onClick"]["then"] = json!({"action":"ex2emit","event":"toggle-completed"});
    assert!(Engine::new(parse(&doc.to_string(), "test").unwrap()).is_err());
}
