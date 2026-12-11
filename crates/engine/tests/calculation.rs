use json_browser_engine::{
    CalculationAuthority, CalculationRequest, Dependency, Engine, MutationResult,
};
use json_browser_protocol::{Action, Node, parse};
use serde_json::{Value, json};

fn document() -> Value {
    json!({"version":1,"title":"EX1","state":{"tasks":[{"id":"a","done":false},{"id":"b","done":true}],"summary":"Last summary","unrelated":"","shown":true},"collections":{"tasks":{"key":"id","fields":{"done":false}}},"root":{"type":"container","children":[
        {"id":"calculate","type":"button","text":"Calculate","bindings":{"visible":{"state":"shown"}},"onClick":{"action":"ex1calculate","module":"task-summary","inputs":[["count","tasks"],["count","tasks","done"]],"output":"summary"}},
        {"id":"summary","type":"text","text":{"state":"summary"}},
        {"id":"editor","type":"input","value":{"state":"summary"}},
        {"type":"text","text":{"state":"unrelated"}}
    ]}})
}

fn authority(generation: u64) -> CalculationAuthority {
    CalculationAuthority {
        document_generation: generation,
        grant_id: 10,
        module_snapshot_id: 20,
        module: "task-summary".into(),
    }
}

fn engine(generation: u64) -> Engine {
    let mut engine = Engine::new_with_calculation_authority(
        parse(&document().to_string(), "ex1.json").unwrap(),
        authority(generation),
    )
    .unwrap();
    engine.take_dirty();
    engine
}

// A controllable fake host: dispatch and completion are deliberately separate.
fn start(engine: &mut Engine) -> CalculationRequest {
    assert_eq!(
        engine.click(engine.find("calculate").unwrap()).unwrap(),
        MutationResult::default()
    );
    engine.take_calculation_request().unwrap()
}

fn finish(
    engine: &mut Engine,
    request: &CalculationRequest,
    output: &str,
) -> Result<MutationResult, json_browser_protocol::Error> {
    engine.complete_calculation(&request.identity, Ok(output.into()))
}

#[test]
fn invocation_is_transient_and_commit_preserves_ids_and_exact_subscriptions() {
    let mut engine = engine(1);
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let created = engine.metrics().nodes_created;
    let evaluations = engine.metrics().binding_evaluation_count;
    let request = start(&mut engine);
    assert_eq!(request.inputs, [2, 1]);
    assert!(engine.take_calculation_request().is_none());
    assert_eq!(engine.metrics().binding_evaluation_count, evaluations);
    assert!(engine.pending_work().paint.is_empty());
    assert!(
        engine
            .subscribers_for(&Dependency::Collection("tasks".into()))
            .is_empty()
    );
    assert!(
        engine
            .click(engine.find("calculate").unwrap())
            .unwrap_err()
            .to_string()
            .contains("busy")
    );
    assert!(
        finish(&mut engine, &request, "50% complete")
            .unwrap()
            .view_changed
    );
    assert_eq!(engine.metrics().binding_evaluation_count, evaluations + 2);
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        2
    );
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    assert_eq!(engine.metrics().nodes_created, created);
    assert_eq!(engine.metrics().nodes_removed, 0);
    assert!(finish(&mut engine, &request, "duplicate").is_err());
    engine.take_dirty();
    let equal = start(&mut engine);
    let evaluations = engine.metrics().binding_evaluation_count;
    assert_eq!(
        finish(&mut engine, &equal, "50% complete").unwrap(),
        MutationResult::default()
    );
    assert_eq!(engine.metrics().binding_evaluation_count, evaluations);
    assert!(engine.pending_work().paint.is_empty());
}

#[test]
fn input_equivalence_is_allowed_but_changed_effective_inputs_discard() {
    let mut engine = engine(1);
    let request = start(&mut engine);
    engine
        .write_item("tasks", "a", "done", json!(true))
        .unwrap();
    engine
        .write_item("tasks", "a", "done", json!(false))
        .unwrap();
    finish(&mut engine, &request, "Equivalent inputs").unwrap();
    let request = start(&mut engine);
    engine
        .write_item("tasks", "a", "done", json!(true))
        .unwrap();
    assert!(finish(&mut engine, &request, "stale").is_err());
    assert_eq!(engine.state("summary"), Some(&json!("Equivalent inputs")));
    assert!(
        engine
            .subscribers_for(&Dependency::Item {
                collection: "tasks".into(),
                key: "a".into(),
                field: "done".into()
            })
            .is_empty()
    );
}

#[test]
fn every_real_output_write_conflicts_including_a_b_a_but_equal_writes_do_not() {
    let mut engine = engine(1);
    let request = start(&mut engine);
    engine
        .edit_text(engine.find("editor").unwrap(), "Temporary".into())
        .unwrap();
    engine
        .execute(Action::Set {
            path: "summary".into(),
            value: json_browser_protocol::Expr::String("Last summary".into()),
        })
        .unwrap();
    let work = format!("{:?}", engine.pending_work());
    assert!(finish(&mut engine, &request, "stale").is_err());
    assert_eq!(format!("{:?}", engine.pending_work()), work);
    assert_eq!(engine.state("summary"), Some(&json!("Last summary")));
    let request = start(&mut engine);
    engine
        .write_state("summary", json!("Last summary"))
        .unwrap();
    engine
        .write_state("unrelated", json!("Edit survives"))
        .unwrap();
    finish(&mut engine, &request, "Accepted").unwrap();
    assert_eq!(engine.state("unrelated"), Some(&json!("Edit survives")));
}

#[test]
fn identity_mismatch_cancellation_and_generation_replacement_cannot_commit() {
    let mut first = engine(1);
    let old = start(&mut first);
    for changed in 0..4 {
        let mut identity = old.identity.clone();
        match changed {
            0 => identity.authority.document_generation += 1,
            1 => identity.authority.grant_id += 1,
            2 => identity.authority.module_snapshot_id += 1,
            _ => identity.request_id += 1,
        }
        assert!(
            first
                .complete_calculation(&identity, Ok("bad".into()))
                .is_err()
        );
    }
    finish(&mut first, &old, "Correct").unwrap();
    let old = start(&mut first);
    first.cancel_calculation();
    let new = start(&mut first);
    assert!(finish(&mut first, &old, "cancelled").is_err());
    finish(&mut first, &new, "New").unwrap();
    let mut replacement = engine(2);
    let current = start(&mut replacement);
    assert!(finish(&mut replacement, &old, "previous document").is_err());
    finish(&mut replacement, &current, "Current").unwrap();
    let revoked = start(&mut replacement);
    replacement.revoke_calculation_authority();
    assert!(finish(&mut replacement, &revoked, "revoked").is_err());
    assert!(
        replacement
            .click(replacement.find("calculate").unwrap())
            .is_err()
    );
}

#[test]
fn failure_invalid_results_and_hidden_activation_preserve_summary_and_recover() {
    let mut engine = engine(1);
    let request = start(&mut engine);
    assert!(
        engine
            .complete_calculation(&request.identity, Err("trap details".into()))
            .is_err()
    );
    for bad in ["x".repeat(1025), "invalid\ninput output".into()] {
        let request = start(&mut engine);
        assert!(finish(&mut engine, &request, &bad).is_err());
        assert_eq!(engine.state("summary"), Some(&json!("Last summary")));
    }
    let request = start(&mut engine);
    finish(&mut engine, &request, "Recovered").unwrap();
    engine.write_state("shown", json!(false)).unwrap();
    engine.click(engine.find("calculate").unwrap()).unwrap();
    assert!(engine.take_calculation_request().is_none());
}

#[test]
fn u32_values_are_checked_at_invocation_and_completion_without_coercion() {
    let mut doc = document();
    doc["state"]["number"] = json!(0);
    doc["root"]["children"][0]["onClick"]["inputs"] = json!([{"state":"number"}, u32::MAX]);
    let mut engine = Engine::new_with_calculation_authority(
        parse(&doc.to_string(), "numeric.json").unwrap(),
        authority(1),
    )
    .unwrap();
    for bad in [
        json!(-1),
        json!(1.5),
        json!(1.0),
        json!(u64::from(u32::MAX) + 1),
    ] {
        engine.write_state("number", bad).unwrap();
        assert!(engine.click(engine.find("calculate").unwrap()).is_err());
        assert!(engine.take_calculation_request().is_none());
    }
    engine.write_state("number", json!(u32::MAX)).unwrap();
    let request = start(&mut engine);
    assert_eq!(request.inputs, [u32::MAX; 2]);
    engine.write_state("number", json!(-1)).unwrap();
    assert!(finish(&mut engine, &request, "bad").is_err());
    engine.write_state("number", json!(0)).unwrap();
    let request = start(&mut engine);
    finish(&mut engine, &request, "Zero accepted").unwrap();
}

#[test]
fn ordinary_engine_rejects_declarations_structurally_before_allocation() {
    let mut doc = document();
    doc["root"]["children"][0]["bindings"]["visible"] = json!(false);
    assert!(Engine::new(parse(&doc.to_string(), "hidden.json").unwrap()).is_err());
    assert!(
        Engine::new_with_calculation_authority(
            parse(&doc.to_string(), "wrong.json").unwrap(),
            CalculationAuthority {
                module: "other".into(),
                ..authority(1)
            }
        )
        .is_err()
    );
    let payload = doc["root"]["children"][0].clone();
    doc["root"] = json!({"id":"root","type":"button","text":"Append","onClick":{"action":"append","parent":"root","node":payload}});
    assert!(Engine::new(parse(&doc.to_string(), "payload.json").unwrap()).is_err());
    let ordinary = json!({"version":1,"title":"Plain","state":document()["state"],"collections":document()["collections"],"root":{"type":"container","children":[]}});
    let mut engine = Engine::new(parse(&ordinary.to_string(), "plain.json").unwrap()).unwrap();
    let before = engine.metrics().nodes_created;
    let node: Node = serde_json::from_value(payload).unwrap();
    assert!(engine.append_child(engine.root(), node).is_err());
    assert_eq!(engine.metrics().nodes_created, before);
    let action: Action =
        serde_json::from_value(document()["root"]["children"][0]["onClick"].clone()).unwrap();
    assert!(engine.execute(action).is_err());
}
