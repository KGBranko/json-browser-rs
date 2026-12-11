use json_browser_protocol::parse;
use serde_json::{Value, json};

fn document(action: Value) -> Value {
    json!({"version":1,"title":"EX1","state":{"total":2,"completed":1,"summary":"","flag":false},"root":{"type":"button","text":"Calculate","onClick":action}})
}

fn action() -> Value {
    json!({"action":"ex1calculate","module":"task-summary","inputs":[{"state":"total"},{"state":"completed"}],"output":"summary"})
}

#[test]
fn strict_document_scoped_calculation_contract() {
    parse(&document(action()).to_string(), "ex1.json").unwrap();
    for (field, value) in [
        ("module", json!("../guest.wasm")),
        ("module", json!("")),
        ("inputs", json!([1])),
        ("inputs", json!([1, 2, 3])),
        ("inputs", json!([true, 1])),
        ("inputs", json!([1, ["if", {"state":"flag"}, 2, "wrong"]])),
        ("inputs", json!([1, {"state":"missing"}])),
        ("output", json!("missing")),
        ("output", json!("total")),
        ("path", json!("guest.wasm")),
    ] {
        let mut bad = action();
        bad[field] = value;
        assert!(
            parse(&document(bad).to_string(), "bad.json").is_err(),
            "{field}"
        );
    }
    let mut repeated = document(action());
    repeated["state"]["tasks"] = json!([]);
    repeated["collections"] = json!({"tasks":{"key":"id","fields":{"done":false}}});
    repeated["root"] =
        json!({"type":"repeat","collection":"tasks","template":repeated["root"].clone()});
    assert!(
        parse(&repeated.to_string(), "repeat.json")
            .unwrap_err()
            .to_string()
            .contains("document-scoped")
    );
}
