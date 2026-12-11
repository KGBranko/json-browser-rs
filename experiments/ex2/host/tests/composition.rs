use anyhow::Result;
use json_browser_engine::{Engine, NodeId};
use json_browser_ex2_host::{Description, MAX_DESCRIPTION_BYTES, Properties, proof};
use serde_json::{Value, json};

fn status(expression: Value) -> Value {
    json!({"type":"container","children":[{"type":"text","id":"status","text":expression}]})
}

fn candidate(value: Value) -> Result<Description> {
    Description::parse(&value.to_string())
}
fn properties() -> Properties<'static> {
    Properties {
        label: "firstLabel",
        completed: "firstDone",
    }
}
fn ids(engine: &Engine) -> Vec<NodeId> {
    engine.nodes().map(|(id, _)| id).collect()
}

#[test]
fn two_instances_update_without_rebuilding_and_remove_independently() -> Result<()> {
    let description = candidate(status(
        json!(["if",{"state":"completed"},"Completed",{"state":"label"}]),
    ))?;
    proof::run(&description)
}

#[test]
fn equal_effective_branch_switch_replaces_exact_read_subscriptions() -> Result<()> {
    let description = candidate(status(
        json!(["if",{"state":"completed"},"Review",{"state":"label"}]),
    ))?;
    let mut engine = proof::application()?;
    let parent = engine.root();
    let root = description.mount(&mut engine, parent, "one", properties())?;
    let label = engine.find("ex2/one/status").unwrap();
    let binding = engine.node(label).unwrap().text_binding.unwrap();
    assert!(engine.subscribers("firstLabel").contains(&binding));
    let created = engine.metrics().nodes_created;
    engine.take_dirty();
    let changed = engine.write_state("firstDone", json!(true))?;
    assert!(changed.state_changed && !changed.view_changed);
    assert_eq!(engine.binding(binding).unwrap().evaluation_count, 2);
    assert!(engine.subscribers("firstLabel").is_empty());
    assert_eq!(engine.subscribers("firstDone").len(), 1);
    let evaluations = engine.metrics().binding_evaluation_count;
    engine.write_state("firstLabel", json!("Other"))?;
    assert_eq!(engine.metrics().binding_evaluation_count, evaluations);
    assert_eq!(proof::text(&engine, root), "Review");
    engine.write_state("firstDone", json!(false))?;
    assert!(engine.subscribers("firstLabel").contains(&binding));
    assert_eq!(proof::text(&engine, root), "Other");
    assert_eq!(engine.metrics().nodes_created, created);
    assert_eq!(engine.metrics().nodes_removed, 0);
    Ok(())
}

#[test]
fn rejection_preserves_live_state_identity_bindings_and_queued_work() -> Result<()> {
    let description = candidate(status(json!({"state":"label"})))?;
    let mut engine = proof::application()?;
    let parent = engine.root();
    description.mount(&mut engine, parent, "one", properties())?;
    let before = ids(&engine);
    let created = engine.metrics().nodes_created;
    let evaluations = engine.metrics().binding_evaluation_count;
    let subscriptions = engine.subscribers("firstLabel");
    let structural = engine.pending_work().structural.len();
    let bad = [
        status(json!(["if",false,{"state":"private"},"safe"])),
        status(json!(["if",false,{"item":"private"},"safe"])),
        json!({"type":"container","children":[
            {"type":"text","id":"same","text":"one"},
            {"type":"text","id":"same","text":"two"}]}),
        json!({"type":"text","id":"../escape","text":"bad"}),
        json!({"type":"container","bindings":{"visible":false},"children":[
            {"type":"button","text":"bad","onClick":{"action":"navigate","path":"other.json"}}]}),
        json!({"type":"text","text":"safe","onClick":{"action":"toggle","path":"completed"}}),
        json!({"type":"text","text":"safe","bindings":{"visible":{"state":"label"}}}),
        json!({"type":"text","text":"safe","style":{"fontSize":-1}}),
    ];
    for bad in bad {
        assert!(candidate(bad).is_err());
    }
    assert!(Description::parse("{bad").is_err());
    for (instance, props) in [
        ("one", properties()), // duplicate host-owned root namespace
        ("../escape", properties()),
        (
            "other",
            Properties {
                label: "firstDone",
                completed: "firstDone",
            },
        ),
        (
            "other",
            Properties {
                label: "firstLabel",
                completed: "unrelated",
            },
        ),
        (
            "other",
            Properties {
                label: "missing",
                completed: "firstDone",
            },
        ),
    ] {
        assert!(
            description
                .mount(&mut engine, parent, instance, props)
                .is_err()
        );
    }
    let not_a_parent = engine.find("sibling").unwrap();
    assert!(
        description
            .mount(&mut engine, not_a_parent, "other", properties())
            .is_err()
    );
    assert_eq!(ids(&engine), before);
    assert_eq!(engine.state("firstLabel"), Some(&json!("Review")));
    assert_eq!(engine.metrics().nodes_created, created);
    assert_eq!(engine.metrics().nodes_removed, 0);
    assert_eq!(engine.metrics().binding_evaluation_count, evaluations);
    assert_eq!(engine.subscribers("firstLabel"), subscriptions);
    assert_eq!(engine.pending_work().structural.len(), structural);
    description.mount(&mut engine, parent, "recovery", properties())?;
    Ok(())
}

#[test]
fn byte_node_and_depth_limits_are_checked_before_mounting() -> Result<()> {
    assert!(Description::parse(&" ".repeat(MAX_DESCRIPTION_BYTES + 1)).is_err());
    let at_limit = json!({"type":"container","children":(0..63).map(|_| json!({"type":"text","text":"x"})).collect::<Vec<_>>()});
    assert!(candidate(at_limit).is_ok());
    let too_many = json!({"type":"container","children":(0..64).map(|_| json!({"type":"text","text":"x"})).collect::<Vec<_>>()});
    assert!(candidate(too_many).is_err());
    let mut nested = json!({"type":"text","text":"x"});
    for _ in 0..7 {
        nested = json!({"type":"container","children":[nested]});
    }
    assert!(candidate(nested.clone()).is_ok());
    assert!(candidate(json!({"type":"container","children":[nested]})).is_err());
    Ok(())
}

#[test]
fn all_property_expressions_are_checked_and_scoped_including_bindings() -> Result<()> {
    let description = candidate(json!({"type":"text","id":"value",
        "bindings":{"visible":{"state":"completed"},"color":["if",{"state":"completed"},"#ffffff","#000000"]},
        "text":["concat",["if",["eq",{"state":"label"},"Review"],1,2],true]}))?;
    let mut engine = proof::application()?;
    let parent = engine.root();
    let root = description.mount(&mut engine, parent, "one", properties())?;
    assert!(!engine.is_visible(root));
    assert_eq!(engine.subscribers("firstDone").len(), 2);
    assert_eq!(engine.subscribers("firstLabel").len(), 1);
    engine.write_state("firstDone", json!(true))?;
    assert!(engine.is_visible(root));
    let bindings = engine.node(root).unwrap().bindings.clone();
    engine.remove_subtree(root)?;
    assert!(bindings.into_iter().all(|id| engine.binding(id).is_none()));
    assert!(engine.subscribers("firstDone").is_empty());
    assert!(engine.subscribers("firstLabel").is_empty());
    for dirty in [
        &engine.pending_work().text_measure,
        &engine.pending_work().layout,
        &engine.pending_work().paint,
        &engine.pending_work().hit_test,
        &engine.pending_work().visibility,
    ] {
        assert!(!dirty.contains(&root));
    }
    Ok(())
}
