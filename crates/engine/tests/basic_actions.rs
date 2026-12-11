use json_browser_engine::{Engine, NodeId};
use json_browser_protocol::{Action, parse};
use serde_json::{Value, json};

const EXAMPLE: &str = include_str!("../../../examples/packing-list.json");

fn packing_list() -> Engine {
    Engine::new(parse(EXAMPLE, "packing list").unwrap()).unwrap()
}

fn row(engine: &Engine, key: &str, id: &str) -> NodeId {
    engine
        .find_repeated(engine.find("items").unwrap(), key, id)
        .unwrap()
}

fn action(value: Value) -> Action {
    serde_json::from_value(value).unwrap()
}

#[test]
fn row_actions_follow_keys_through_reorder_copy_and_removal() {
    let mut engine = packing_list();
    let count = row(&engine, "water", "count");
    let up = row(&engine, "water", "up");
    let down = row(&engine, "map", "down");
    assert!(!engine.node(up).unwrap().enabled);
    assert!(!engine.node(down).unwrap().enabled);
    assert!(!engine.click(up).unwrap().state_changed);
    engine.click(row(&engine, "water", "more")).unwrap();
    assert_eq!(
        engine.node(count).unwrap().text.as_deref(),
        Some("Quantity: 3")
    );
    engine.click(row(&engine, "water", "duplicate")).unwrap();
    assert!(engine.node(down).unwrap().enabled);
    let duplicate = engine.state("items").unwrap()[2]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_ne!(duplicate, "water");
    engine.click(row(&engine, "water", "reset")).unwrap();
    assert_eq!(
        engine.item_value("items", "water", "quantity"),
        Some(&json!(1))
    );
    assert_eq!(
        engine.item_value("items", &duplicate, "quantity"),
        Some(&json!(3))
    );
    engine.click(engine.find("sort").unwrap()).unwrap();
    assert!(engine.node(up).unwrap().enabled);
    assert_eq!(engine.state("items").unwrap()[0]["id"], "map");
    assert_eq!(engine.state("items").unwrap()[1]["id"], "water");
    assert!(
        !engine
            .click(engine.find("sort").unwrap())
            .unwrap()
            .state_changed
    );
    engine.click(up).unwrap();
    assert!(!engine.node(up).unwrap().enabled);
    assert_eq!(engine.state("items").unwrap()[0]["id"], "water");
    assert_eq!(row(&engine, "water", "count"), count);
    engine.click(engine.find("pack-all").unwrap()).unwrap();
    assert!(
        !engine
            .click(engine.find("pack-all").unwrap())
            .unwrap()
            .state_changed
    );
    engine.click(row(&engine, "water", "packed")).unwrap();
    engine.click(engine.find("remove-packed").unwrap()).unwrap();
    engine.finish_confirmation(true).unwrap();
    assert_eq!(engine.state("items").unwrap().as_array().unwrap().len(), 1);
    assert_eq!(row(&engine, "water", "count"), count);
}

#[test]
fn any_short_circuits_and_move_buttons_respect_authored_enabled() {
    let doc = json!({"version":1,"title":"Boundaries","state":{"allow":false,"rows":[
        {"id":"a","done":true},{"id":"b","done":false}]},
        "collections":{"rows":{"key":"id","fields":{"done":false}}},
        "root":{"type":"container","children":[
            {"type":"text","id":"any","text":["any","rows","done"]},
            {"type":"text","id":"nonempty","text":["any","rows"]},
            {"type":"repeat","collection":"rows","id":"list","template":{
                "type":"button","id":"move","text":"Down","bindings":{"enabled":{"state":"allow"}},
                "onClick":{"action":"moveitem","direction":"down"}}}]}});
    let mut engine = Engine::new(parse(&doc.to_string(), "boundaries").unwrap()).unwrap();
    let text = engine.find("any").unwrap();
    let binding = engine.node(text).unwrap().text_binding.unwrap();
    let row_b = json_browser_engine::Dependency::Item {
        collection: "rows".into(),
        key: "b".into(),
        field: "done".into(),
    };
    assert!(
        !engine
            .binding(binding)
            .unwrap()
            .dependencies
            .contains(&row_b)
    );
    engine
        .write_item("rows", "a", "done", json!(false))
        .unwrap();
    assert!(
        engine
            .binding(binding)
            .unwrap()
            .dependencies
            .contains(&row_b)
    );
    assert_eq!(engine.node(text).unwrap().text.as_deref(), Some("false"));
    let list = engine.find("list").unwrap();
    let first = engine.find_repeated(list, "a", "move").unwrap();
    let last = engine.find_repeated(list, "b", "move").unwrap();
    assert!(!engine.is_interactive(first));
    engine.write_state("allow", json!(true)).unwrap();
    assert!(engine.is_interactive(first));
    assert!(!engine.is_interactive(last));
    engine.click(first).unwrap();
    assert!(!engine.is_interactive(first));
    assert!(engine.is_interactive(last));
    engine.remove_item("rows", "a").unwrap();
    assert!(!engine.is_interactive(last));
    engine.remove_item("rows", "b").unwrap();
    assert_eq!(
        engine
            .node(engine.find("nonempty").unwrap())
            .unwrap()
            .text
            .as_deref(),
        Some("false")
    );
}

#[test]
fn form_updates_read_a_snapshot_and_reject_invalid_controls_atomically() {
    let mut engine = packing_list();
    engine.write_state("draft", json!("Tent")).unwrap();
    let invalid = action(json!({"action":"setmany","values":{"draft":"", "quantity":-1}}));
    assert!(engine.execute(invalid).is_err());
    assert_eq!(engine.state("draft"), Some(&json!("Tent")));
    engine.execute(action(json!({"action":"setmany","values":{
        "draft":["concat","",{"state":"quantity"}],"quantity":["if",["eq",{"state":"draft"},"Tent"],9,0]
    }}))).unwrap();
    assert_eq!(engine.state("draft"), Some(&json!("1")));
    assert_eq!(engine.state("quantity"), Some(&json!(9)));
    engine.click(engine.find("reset-form").unwrap()).unwrap();
    assert_eq!(engine.state("draft"), Some(&json!("")));
    assert_eq!(engine.state("quantity"), Some(&json!(1)));
    assert!(
        !engine
            .click(engine.find("reset-form").unwrap())
            .unwrap()
            .state_changed
    );
}

#[test]
fn sorting_orders_mixed_numbers_exactly_and_keeps_equal_values_stable() {
    let mut engine = packing_list();
    let quantities = [
        json!(9007199254740993_u64),
        json!(9007199254740992.0_f64),
        json!(-2),
        json!(-2.5),
        json!(9007199254740992_u64),
    ];
    let items: Vec<_> = quantities.into_iter().enumerate().map(|(i, quantity)| {
        json!({"id":i.to_string(),"name":"","packed":false,"quantity":quantity})
    }).collect();
    engine.write_state("items", Value::Array(items)).unwrap();
    engine.execute(action(json!({"action":"sortitems","collection":"items","field":"quantity","order":"descending"}))).unwrap();
    let ids: Vec<_> = engine
        .state("items")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["0", "1", "4", "2", "3"]);
}

#[test]
fn invalid_scopes_fields_and_arguments_fail_before_loading() {
    let mut doc: Value = serde_json::from_str(EXAMPLE).unwrap();
    for bad in [
        json!({"action":"focus","target":""}),
        json!({"action":"copytext","text":{"item":"id"}}),
        json!({"action":"setmany","values":{}}),
        json!({"action":"setmany","values":{"items":false}}),
        json!({"action":"additem","path":"quantity","value":1}),
        json!({"action":"resetitem","path":"name"}),
        json!({"action":"duplicateitem"}),
        json!({"action":"moveitem","direction":"up"}),
        json!({"action":"sortitems","collection":"items","field":"missing"}),
        json!({"action":"setall","collection":"items","field":"id","value":"bad"}),
        json!({"action":"removeby","collection":"items","field":"packed","value":"false"}),
    ] {
        doc["root"] = json!({"type":"button","text":"Check","onClick":{"action":"confirm","message":"Proceed?","then":bad}});
        assert!(parse(&doc.to_string(), "test").is_err(), "{bad}");
    }
    for bad in [
        json!({"action":"duplicateitem","unknown":true}),
        json!({"action":"moveitem","direction":"left"}),
        json!({"action":"resetitem","path":"id"}),
        json!({"action":"additem","path":"name","value":1}),
    ] {
        doc["root"] = json!({"type":"repeat","collection":"items","template":{"type":"button","text":"Bad","onClick":bad}});
        assert!(parse(&doc.to_string(), "test").is_err(), "{bad}");
    }
}
