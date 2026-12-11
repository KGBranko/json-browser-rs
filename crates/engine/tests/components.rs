use json_browser_engine::{ComponentInstance, Engine, Kind, MutationResult};
use json_browser_protocol::{Action, Node, parse};
use serde_json::json;

fn app() -> Engine {
    Engine::new(parse(&json!({"version":1,"title":"Component events",
        "persist":["done"],"state":{"done":false,"otherDone":false,"label":"Review","enabled":true,"visible":true},
        "root":{"type":"container","id":"host","bindings":{"visible":{"state":"visible"}},"children":[
            {"type":"text","id":"sibling","text":"Host"}
        ]}}).to_string(),"events").unwrap()).unwrap()
}
fn source(prefix: &str, key: &str) -> Node {
    serde_json::from_value(json!({"type":"container","id":prefix,"children":[
        {"type":"text","id":format!("{prefix}-status"),"text":["if",{"state":key},"Done",{"state":"label"}]},
        {"type":"button","id":format!("{prefix}-toggle"),"bindings":{"enabled":{"state":"enabled"}},"text":["if",{"state":key},"Reopen task","Complete task"],
            "onClick":{"action":"ex2emit","event":"toggle-completed"}}
    ]})).unwrap()
}
fn mount(engine: &mut Engine, name: &str, key: &str) -> ComponentInstance {
    engine
        .append_component_child(engine.root(), source(name, key), key)
        .unwrap()
}
fn activate(engine: &mut Engine, name: &str) -> json_browser_engine::ComponentEventRequest {
    assert_eq!(
        engine
            .click(engine.find(&format!("{name}-toggle")).unwrap())
            .unwrap(),
        MutationResult::default()
    );
    engine.take_component_event().unwrap()
}

#[test]
fn activation_only_requests_and_host_commit_is_checked_incremental_and_single_use() {
    let mut engine = app();
    let first = mount(&mut engine, "one", "done");
    let second = mount(&mut engine, "two", "otherDone");
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let created = engine.metrics().nodes_created;
    let evals = engine.metrics().binding_evaluation_count;
    let writes = engine.metrics().state_write_count;
    let revision = engine.persistent_revision();
    engine.take_dirty();
    let request = activate(&mut engine, "one");
    assert_eq!(request.identity.instance, first);
    assert!(!request.completed);
    assert!(engine.take_component_event().is_none());
    assert!(
        engine
            .click(engine.find("two-toggle").unwrap())
            .unwrap_err()
            .to_string()
            .contains("busy")
    );
    assert_eq!(engine.metrics().state_write_count, writes);
    assert_eq!(engine.metrics().binding_evaluation_count, evals);
    assert_eq!(engine.persistent_revision(), revision);
    assert!(engine.pending_work().paint.is_empty());
    let mut wrong = request.identity.clone();
    wrong.source = engine.find("sibling").unwrap();
    assert!(engine.complete_component_event(&wrong, Ok(true)).is_err());
    wrong = request.identity.clone();
    wrong.instance = second;
    assert!(engine.complete_component_event(&wrong, Ok(true)).is_err());
    let expected = engine.subscribers("done");
    let effect = engine
        .complete_component_event(&request.identity, Ok(true))
        .unwrap();
    assert!(effect.state_changed && effect.view_changed);
    assert_eq!(
        engine
            .metrics()
            .bindings_recomputed_for_last_change
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>(),
        expected
    );
    assert_eq!(engine.state("otherDone"), Some(&json!(false)));
    assert_eq!(engine.persistent_revision(), revision + 1);
    assert_eq!(engine.metrics().nodes_created, created);
    assert_eq!(engine.metrics().nodes_removed, 0);
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    let next = activate(&mut engine, "one");
    assert!(
        engine
            .complete_component_event(&request.identity, Ok(false))
            .is_err()
    );
    assert!(
        engine
            .complete_component_event(&next.identity, Ok(false))
            .unwrap()
            .state_changed
    );
    assert!(
        engine
            .complete_component_event(&next.identity, Ok(true))
            .is_err()
    );
    assert!(
        engine
            .node(engine.find("one-toggle").unwrap())
            .unwrap()
            .kind
            .is_focusable()
    );
    assert!(matches!(
        engine
            .node(engine.find("one-toggle").unwrap())
            .unwrap()
            .kind,
        Kind::Button(_)
    ));
}

#[test]
fn same_value_effects_and_unrelated_or_failed_writes_do_not_invalidate_requests() {
    let mut engine = app();
    mount(&mut engine, "one", "done");
    let request = activate(&mut engine, "one");
    engine.write_state("done", json!(false)).unwrap();
    engine
        .write_state("label", json!("Changed while pending"))
        .unwrap();
    assert!(
        engine
            .write_states(json!({"done":true,"label":1}).as_object().unwrap().clone())
            .is_err()
    );
    let evals = engine.metrics().binding_evaluation_count;
    let revision = engine.persistent_revision();
    assert_eq!(
        engine
            .complete_component_event(&request.identity, Ok(false))
            .unwrap(),
        MutationResult::default()
    );
    assert_eq!(engine.metrics().binding_evaluation_count, evals);
    assert_eq!(engine.persistent_revision(), revision);
    let request = activate(&mut engine, "one");
    engine.write_state("label", json!("Another label")).unwrap();
    assert!(
        engine
            .complete_component_event(&request.identity, Ok(true))
            .unwrap()
            .state_changed
    );
    assert!(
        engine.subscribers("label").is_empty(),
        "completed branch releases label read"
    );
}

#[test]
fn any_real_output_mutation_including_aba_discards_without_rollback() {
    let mut engine = app();
    mount(&mut engine, "one", "done");
    for aba in [false, true] {
        engine.write_state("done", json!(false)).unwrap();
        let request = activate(&mut engine, "one");
        engine
            .write_states(json!({"done":true}).as_object().unwrap().clone())
            .unwrap();
        if aba {
            engine
                .execute(Action::Toggle {
                    path: "done".into(),
                })
                .unwrap();
        }
        let writes = engine.metrics().state_write_count;
        assert!(
            engine
                .complete_component_event(&request.identity, Ok(true))
                .unwrap_err()
                .to_string()
                .contains("discarded")
        );
        assert_eq!(engine.state("done"), Some(&json!(!aba)));
        assert_eq!(engine.metrics().state_write_count, writes);
        assert!(engine.take_component_event().is_none());
    }
}

#[test]
fn removal_replacement_old_document_and_cancellation_cannot_affect_newer_work() {
    let mut engine = app();
    let first = mount(&mut engine, "one", "done");
    let old = activate(&mut engine, "one");
    engine.remove_component(&first).unwrap();
    assert!(
        engine
            .complete_component_event(&old.identity, Ok(true))
            .is_err()
    );
    assert!(engine.remove_component(&first).is_err());
    assert!(engine.subscribers("done").is_empty());
    let replacement = mount(&mut engine, "one", "done");
    assert_ne!(replacement, first);
    let current = activate(&mut engine, "one");
    assert!(
        engine
            .complete_component_event(&old.identity, Ok(true))
            .is_err()
    );
    engine
        .complete_component_event(&current.identity, Ok(true))
        .unwrap();

    let mut fresh = app();
    let fresh_instance = mount(&mut fresh, "one", "done");
    let fresh_event = activate(&mut fresh, "one");
    // IDs can collide between engines; opaque document identity must not.
    assert_eq!(fresh_instance.root(), first.root());
    assert_ne!(fresh_instance, first);
    assert!(fresh.remove_component(&first).is_err());
    assert!(
        fresh
            .complete_component_event(&old.identity, Ok(true))
            .is_err()
    );
    fresh
        .complete_component_event(&fresh_event.identity, Ok(true))
        .unwrap();
    let cancelled = activate(&mut fresh, "one");
    fresh.cancel_component_event();
    let current = activate(&mut fresh, "one");
    assert!(
        fresh
            .complete_component_event(&cancelled.identity, Ok(false))
            .is_err()
    );
    fresh
        .complete_component_event(&current.identity, Ok(false))
        .unwrap();
    let pending = activate(&mut fresh, "one");
    let button = fresh.find("one-toggle").unwrap();
    fresh.remove_subtree(button).unwrap();
    assert!(
        fresh
            .complete_component_event(&pending.identity, Ok(true))
            .is_err()
    );
    fresh.remove_component(&fresh_instance).unwrap();
    assert!(fresh.find("one-status").is_none());
    assert!(fresh.find("sibling").is_some());
}

#[test]
fn hidden_disabled_and_guest_failure_paths_preserve_state_and_allow_recovery() {
    let mut engine = app();
    mount(&mut engine, "one", "done");
    for key in ["enabled", "visible"] {
        engine.write_state(key, json!(false)).unwrap();
        assert_eq!(
            engine.click(engine.find("one-toggle").unwrap()).unwrap(),
            MutationResult::default()
        );
        assert!(engine.take_component_event().is_none());
        engine.write_state(key, json!(true)).unwrap();
        let request = activate(&mut engine, "one");
        engine.write_state(key, json!(false)).unwrap();
        assert!(
            engine
                .complete_component_event(&request.identity, Ok(true))
                .is_err()
        );
        assert_eq!(engine.state("done"), Some(&json!(false)));
        engine.write_state(key, json!(true)).unwrap();
    }
    let request = activate(&mut engine, "one");
    assert!(engine.execute(Action::ResetPersisted).is_err());
    assert!(
        engine
            .complete_component_event(&request.identity, Err("guest failed".into()))
            .is_err()
    );
    assert_eq!(engine.state("done"), Some(&json!(false)));
    let request = activate(&mut engine, "one");
    engine
        .complete_component_event(&request.identity, Ok(true))
        .unwrap();
    engine.execute(Action::ResetPersisted).unwrap();
    assert!(engine.take_persistent_reset_request());
}

#[test]
fn ordinary_documents_templates_appends_and_direct_actions_cannot_authorize_events() {
    let mut engine = app();
    let before = engine.metrics().nodes_created;
    let button = json!({"type":"button","text":"Emit","onClick":{"action":"ex2emit","event":"toggle-completed"}});
    for bad_action in [
        json!({"action":"ex2emit","event":"unknown"}),
        json!({"action":"ex2emit","event":"toggle-completed","path":"done"}),
        json!({"action":"ex2emit"}),
    ] {
        assert!(serde_json::from_value::<Action>(bad_action).is_err());
    }
    for candidate in [
        button.clone(),
        json!({"type":"container","bindings":{"visible":false},"children":[button.clone()]}),
        json!({"type":"button","text":"Append","onClick":{"action":"append","parent":"host","node":button.clone()}}),
    ] {
        let document =
            json!({"version":1,"title":"Unauthorized","state":{"done":false},"root":candidate});
        assert!(Engine::new(parse(&document.to_string(), "unauthorized").unwrap()).is_err());
        let source: Node = serde_json::from_value(candidate).unwrap();
        assert!(engine.append_child(engine.root(), source).is_err());
    }
    let repeated = json!({"version":1,"title":"Unauthorized","state":{"tasks":[]},"collections":{"tasks":{"key":"id","fields":{"done":false}}},
        "root":{"type":"repeat","collection":"tasks","template":button}});
    assert!(Engine::new(parse(&repeated.to_string(), "repeated").unwrap()).is_err());
    let event: Action =
        serde_json::from_value(json!({"action":"ex2emit","event":"toggle-completed"})).unwrap();
    assert!(engine.execute(event).is_err());
    assert_eq!(engine.metrics().nodes_created, before);
    assert!(
        engine
            .append_component_child(engine.root(), source("one", "done"), "label")
            .is_err()
    );
    assert_eq!(engine.metrics().nodes_created, before);
    mount(&mut engine, "one", "done");
    let request = activate(&mut engine, "one");
    // A failed candidate does not revoke an existing instance or pending event.
    assert!(
        engine
            .append_child(engine.root(), source("unauthorized", "done"))
            .is_err()
    );
    engine
        .complete_component_event(&request.identity, Ok(true))
        .unwrap();
}
