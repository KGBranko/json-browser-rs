use json_browser_engine::{Engine, MutationResult};
use json_browser_protocol::{Action, Expr, parse};
use serde_json::json;

#[test]
fn alert_snapshots_the_clicked_rows_message_without_subscribing_or_writing() {
    let doc = json!({
        "version":1,"title":"Alerts",
        "collections":{"books":{"key":"id","fields":{"name":""}}},
        "state":{"books":[{"id":"a","name":"First"},{"id":"b","name":"Second"}],
                 "prefix":"Book","enabled":false},
        "root":{"type":"repeat","collection":"books","template":{
            "type":"button","id":"info","text":"Info","bindings":{"enabled":{"state":"enabled"}},
            "onClick":{"action":"alert","message":["concat",{"state":"prefix"},": ",{"item":"name"}]}
        }}
    });
    let mut engine = Engine::new(parse(&doc.to_string(), "books.json").unwrap()).unwrap();
    let button = engine.find_repeated(engine.root(), "b", "info").unwrap();
    assert!(engine.take_alert_message().is_none());
    engine.click(button).unwrap();
    assert!(engine.take_alert_message().is_none());
    engine.write_state("enabled", json!(true)).unwrap();
    engine.write_state("prefix", json!("Selected")).unwrap();
    engine.take_dirty();
    let writes = engine.metrics().state_write_count;
    assert_eq!(engine.click(button).unwrap(), MutationResult::default());
    assert_eq!(
        engine.take_alert_message().as_deref(),
        Some("Selected: Second")
    );
    assert!(engine.take_alert_message().is_none());
    assert!(engine.subscribers("prefix").is_empty());
    assert_eq!(engine.metrics().state_write_count, writes);
    assert!(engine.pending_work().layout.is_empty() && engine.pending_work().paint.is_empty());
    assert!(
        engine
            .execute(Action::Alert {
                message: Expr::Item("name".into())
            })
            .is_err()
    );
}

#[test]
fn malformed_alerts_report_the_button_action() {
    for action in [
        json!({"action":"alert"}),
        json!({"action":"alert","message":{"state":"missing"}}),
        json!({"action":"alert","message":"Hello","title":"Other"}),
    ] {
        let doc = json!({"version":1,"title":"Invalid","root":{"type":"button","text":"Info","onClick":action}});
        let error = parse(&doc.to_string(), "invalid.json")
            .unwrap_err()
            .to_string();
        assert!(error.contains("onClick"), "{error}");
    }
}
