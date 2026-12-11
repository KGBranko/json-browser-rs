use json_browser_engine::{Engine, MutationResult};
use json_browser_protocol::{Action, Expr, Node, parse};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn engine(expression: Value) -> Engine {
    let document = json!({"version":1,"title":"Lazy bindings", "state":{"chooseLeft":true,"inner":true,"left":"same","right":"same","other":"independent","count":0}, "root":{"type":"container","children":[{"id":"selected","type":"text","text":expression},{"id":"unrelated","type":"text","text":{"state":"other"}}]}});
    let mut engine = Engine::new(parse(&document.to_string(), "lazy.json").unwrap()).unwrap();
    engine.take_dirty();
    engine
}
fn expr(value: Value) -> Expr {
    serde_json::from_value(value).unwrap()
}
fn toggle(path: &str) -> Action {
    Action::Toggle { path: path.into() }
}

#[test]
fn nested_disclosures_preserve_inner_state_and_append_inside_the_body() {
    let doc = json!({"version":1,"title":"Project details","root":{
        "type":"disclosure","id":"outer","summary":"Project","children":[{
            "type":"disclosure","id":"inner","summary":"Milestones","open":true,"children":[]
        }]
    }});
    let mut engine = Engine::new(parse(&doc.to_string(), "details.json").unwrap()).unwrap();
    let outer = engine.root();
    let header = engine.node(outer).unwrap().children[0];
    let inner = engine.find("inner").unwrap();
    let inner_header = engine.node(inner).unwrap().children[0];
    let text: Node = serde_json::from_value(json!({"type":"text","text":"New milestone"})).unwrap();
    let child = engine.append_child(inner, text).unwrap();
    assert!(!engine.is_visible(child));
    engine.click(header).unwrap();
    assert!(engine.is_visible(child));
    engine.click(inner_header).unwrap();
    engine.click(header).unwrap();
    engine.click(header).unwrap();
    assert!(!engine.is_visible(child));
    engine.click(inner_header).unwrap();
    assert!(engine.is_visible(child));
    assert!(engine.metrics().nodes_created_for_last_change.is_empty());
}

#[test]
fn branch_switch_replaces_reads_even_when_computed_text_stays_equal() {
    let mut engine =
        engine(json!(["if",{"state":"chooseLeft"},{"state":"left"},{"state":"right"}]));
    let selected = engine.find("selected").unwrap();
    let binding = engine.node(selected).unwrap().text_binding.unwrap();
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let ptr = engine
        .node(selected)
        .unwrap()
        .text
        .as_ref()
        .unwrap()
        .as_ptr();
    assert_eq!(
        engine.binding(binding).unwrap().dependencies,
        BTreeSet::from(["chooseLeft".into(), "left".into()])
    );
    assert!(engine.subscribers("right").is_empty());
    let before = engine.metrics().binding_evaluation_count;
    assert_eq!(
        engine.execute(toggle("chooseLeft")).unwrap(),
        MutationResult {
            state_changed: true,
            view_changed: false
        }
    );
    assert_eq!(engine.metrics().binding_evaluation_count, before + 1);
    assert_eq!(
        engine
            .node(selected)
            .unwrap()
            .text
            .as_ref()
            .unwrap()
            .as_ptr(),
        ptr
    );
    assert!(engine.take_dirty().layout.is_empty());
    assert!(engine.subscribers("left").is_empty());
    assert_eq!(
        engine.binding(binding).unwrap().dependencies,
        BTreeSet::from(["chooseLeft".into(), "right".into()])
    );
    engine.write_state("left", json!("inactive")).unwrap();
    assert_eq!(engine.metrics().binding_evaluation_count, before + 1);
    engine.write_state("right", json!("active")).unwrap();
    assert_eq!(
        engine.node(selected).unwrap().text.as_deref(),
        Some("active")
    );
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change,
        vec![binding]
    );
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    engine.remove_subtree(selected).unwrap();
    for key in ["chooseLeft", "left", "right"] {
        assert!(engine.subscribers(key).is_empty());
    }
    let source: Node = serde_json::from_value(json!({"id":"selected","type":"text","text":["if",{"state":"chooseLeft"},{"state":"left"},{"state":"right"}]})).unwrap();
    let new = engine.append_child(engine.root(), source).unwrap();
    assert_ne!(new, selected);
    assert_eq!(engine.node(new).unwrap().text.as_deref(), Some("active"));
    assert!(engine.subscribers("left").is_empty());
}

#[test]
fn nested_conditions_only_read_the_selected_condition_and_leaf() {
    let mut engine = engine(
        json!(["if",{"state":"chooseLeft"},["if",{"state":"inner"},{"state":"left"},"constant"],{"state":"right"}]),
    );
    let id = engine.find("selected").unwrap();
    let binding = engine.node(id).unwrap().text_binding.unwrap();
    assert_eq!(
        engine.binding(binding).unwrap().dependencies,
        BTreeSet::from(["chooseLeft".into(), "inner".into(), "left".into()])
    );
    engine.execute(toggle("chooseLeft")).unwrap();
    let before = engine.metrics().binding_evaluation_count;
    assert!(engine.subscribers("inner").is_empty());
    engine.execute(toggle("inner")).unwrap();
    assert_eq!(engine.metrics().binding_evaluation_count, before);
    engine.execute(toggle("chooseLeft")).unwrap();
    assert_eq!(engine.node(id).unwrap().text.as_deref(), Some("constant"));
    assert_eq!(
        engine.binding(binding).unwrap().dependencies,
        BTreeSet::from(["chooseLeft".into(), "inner".into()])
    );
    for key in ["left", "right"] {
        assert!(engine.subscribers(key).is_empty());
    }
}

#[test]
fn set_expressions_keep_scalar_types_exact_numbers_and_action_reads_unsubscribed() {
    let mut engine = engine(json!({"state":"left"}));
    let selected = engine.find("selected").unwrap();
    engine
        .execute(Action::Set {
            path: "left".into(),
            value: expr(json!(["concat",{"state":"left"},"!"])),
        })
        .unwrap();
    assert_eq!(engine.state("left"), Some(&json!("same!")));
    let before = engine.metrics().binding_evaluation_count;
    assert_eq!(
        engine
            .execute(Action::Set {
                path: "count".into(),
                value: expr(json!(u64::MAX))
            })
            .unwrap(),
        MutationResult {
            state_changed: true,
            view_changed: false
        }
    );
    assert_eq!(engine.state("count"), Some(&json!(u64::MAX)));
    assert_eq!(engine.metrics().binding_evaluation_count, before);
    engine
        .execute(Action::Set {
            path: "left".into(),
            value: expr(json!(["if",{"state":"chooseLeft"},123,456])),
        })
        .unwrap_err();
    assert_eq!(engine.state("left"), Some(&json!("same!")));
    engine
        .execute(Action::Set {
            path: "left".into(),
            value: expr(json!(["if",{"state":"chooseLeft"},{"state":"right"},{"state":"other"}])),
        })
        .unwrap();
    assert_eq!(
        engine.subscribers("right"),
        BTreeSet::new(),
        "action expression reads are not persistent subscriptions"
    );
    assert_eq!(engine.subscribers("chooseLeft"), BTreeSet::new());
    let before = engine.metrics().binding_evaluation_count;
    engine
        .execute(Action::Set {
            path: "left".into(),
            value: expr(json!("same")),
        })
        .unwrap();
    assert_eq!(engine.metrics().binding_evaluation_count, before);
    for action in [
        toggle("left"),
        toggle("missing"),
        Action::Set {
            path: "missing".into(),
            value: Expr::Bool(false),
        },
        Action::Set {
            path: "left".into(),
            value: expr(json!(["if",true,"ok",{"state":"missing"}])),
        },
    ] {
        assert!(engine.execute(action).is_err());
    }
    assert_eq!(engine.node(selected).unwrap().text.as_deref(), Some("same"));
    // A rejected set must not discard work from an earlier valid write.
    engine.write_state("left", json!("queued")).unwrap();
    assert!(engine.execute(toggle("left")).is_err());
    assert!(!engine.take_dirty().text_measure.is_empty());
    let input: Node =
        serde_json::from_value(json!({"type":"input","value":{"state":"left"}})).unwrap();
    engine.append_child(engine.root(), input).unwrap();
    assert!(
        engine
            .execute(Action::Set {
                path: "left".into(),
                value: Expr::String("invalid\ninput".into())
            })
            .is_err()
    );
    assert_eq!(engine.state("left"), Some(&json!("queued")));
    let invalid: Node = serde_json::from_value(
        json!({"type":"text", "text":["if", true, "valid", {"state":"missing"}]}),
    )
    .unwrap();
    let created = engine.metrics().nodes_created;
    assert!(engine.append_child(engine.root(), invalid).is_err());
    assert_eq!(engine.metrics().nodes_created, created);
}

#[test]
fn conditional_update_in_ten_thousand_nodes_stays_selective() {
    let mut children: Vec<_> = (0..9998)
        .map(|_| json!({"type":"text","text":{"state":"other"}}))
        .collect();
    children.push(json!({"id":"selected","type":"text","text":["if",{"state":"chooseLeft"},{"state":"left"},{"state":"right"}]}));
    let document = json!({"version":1,"title":"Conditional scale", "state":{"chooseLeft":true,"left":"a","right":"b","other":"unchanged"}, "root":{"type":"container","children":children}});
    let mut engine = Engine::new(parse(&document.to_string(), "large-lazy.json").unwrap()).unwrap();
    engine.take_dirty();
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let selected = engine.find("selected").unwrap();
    let before = engine.metrics().binding_evaluation_count;
    engine.write_state("right", json!("inactive")).unwrap();
    assert_eq!(engine.metrics().binding_evaluation_count, before);
    engine.execute(toggle("chooseLeft")).unwrap();
    assert_eq!(engine.metrics().binding_evaluation_count, before + 1);
    assert_eq!(
        engine.metrics().nodes_with_changed_computed_properties,
        vec![selected]
    );
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    assert_eq!(engine.metrics().nodes_created, 10_000);
    assert_eq!(engine.metrics().nodes_removed, 0);
    assert_eq!(engine.take_dirty().layout.len(), 2);
}
