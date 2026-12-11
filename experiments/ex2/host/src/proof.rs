//! The CLI repeats these invariants with the actual independently built guest.
use crate::{Description, Prepared, Properties};
use anyhow::{Result, ensure};
use json_browser_engine::{Engine, NodeId};
use json_browser_protocol::parse;
use serde_json::json;

pub fn application() -> Result<Engine> {
    Ok(Engine::new(parse(
        &json!({
            "version":1,"title":"EX2a headless host",
            "state":{"firstLabel":"Review", "firstDone":false,
                "secondLabel":"Ship", "secondDone":false, "unrelated":0},
            "root":{"type":"container","id":"host","children":[
                {"type":"text","id":"sibling","text":"Host content"}
            ]}
        })
        .to_string(),
        "EX2a host",
    )?)?)
}

pub fn text(engine: &Engine, root: NodeId) -> String {
    let node = engine.node(root).expect("live subtree");
    let mut parts = Vec::new();
    if let Some(text) = &node.text {
        parts.push(text.clone());
    }
    for child in &node.children {
        parts.push(text(engine, *child));
    }
    parts.join(" ").trim().to_owned()
}

pub fn run(description: &Description) -> Result<()> {
    let mut engine = application()?;
    let parent = engine.root();
    let sibling = engine.find("sibling").unwrap();
    let first_props = Properties {
        label: "firstLabel",
        completed: "firstDone",
    };
    let first = description
        .mount_component(&mut engine, parent, "first", first_props)?
        .root();
    let second = description
        .mount_component(
            &mut engine,
            parent,
            "second",
            Properties {
                label: "secondLabel",
                completed: "secondDone",
            },
        )?
        .root();
    let first_ids = subtree(&engine, first);
    let all_ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let created = engine.metrics().nodes_created;
    let removed = engine.metrics().nodes_removed;
    let second_text = text(&engine, second);
    println!("initial={:?}", text(&engine, first));
    engine.take_dirty();

    let evaluations = engine.metrics().binding_evaluation_count;
    engine.write_state("unrelated", json!(1))?;
    ensure!(
        engine.metrics().binding_evaluation_count == evaluations,
        "unrelated write reevaluated component"
    );
    let noop = engine.write_state("firstLabel", json!("Review"))?;
    ensure!(
        !noop.state_changed
            && !noop.view_changed
            && engine.metrics().binding_evaluation_count == evaluations,
        "equal write did work"
    );
    for (key, value) in [("firstLabel", json!("Revised")), ("firstDone", json!(true))] {
        let expected = engine.subscribers(key);
        engine.write_state(key, value)?;
        ensure!(
            engine
                .metrics()
                .bindings_recomputed_for_last_change
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>()
                == expected,
            "inexact actual-read notifications"
        );
        ensure!(
            text(&engine, second) == second_text,
            "other instance changed"
        );
    }
    ensure!(
        engine.metrics().nodes_created == created && engine.metrics().nodes_removed == removed,
        "property update changed structure"
    );
    ensure!(
        engine.nodes().map(|(id, _)| id).collect::<Vec<_>>() == all_ids,
        "property update changed IDs"
    );
    println!("updated={:?}", text(&engine, first));

    let bindings: Vec<_> = first_ids
        .iter()
        .flat_map(|id| engine.node(*id).unwrap().bindings.iter().copied())
        .collect();
    engine.remove_subtree(first)?;
    ensure!(
        first_ids.iter().all(|id| engine.node(*id).is_none()),
        "removed node retained"
    );
    ensure!(
        bindings.iter().all(|id| engine.binding(*id).is_none()),
        "removed binding retained"
    );
    ensure!(
        engine.subscribers("firstLabel").is_empty() && engine.subscribers("firstDone").is_empty(),
        "removed subscription retained"
    );
    ensure!(
        engine.find("ex2/first").is_none(),
        "removed author ID retained"
    );
    ensure!(
        engine.node(sibling).is_some()
            && engine.node(second).is_some()
            && text(&engine, second) == second_text,
        "sibling damaged by removal"
    );
    let replacement = description
        .mount_component(&mut engine, parent, "first", first_props)?
        .root();
    ensure!(
        subtree(&engine, replacement)
            .iter()
            .all(|id| !first_ids.contains(id)),
        "generational IDs reused"
    );
    println!(
        "PASS isolated properties, exact subscriptions, stable IDs, no-op writes, removal and remount"
    );
    Ok(())
}

pub fn subtree(engine: &Engine, root: NodeId) -> Vec<NodeId> {
    let mut ids = vec![root];
    for child in &engine.node(root).unwrap().children {
        ids.extend(subtree(engine, *child));
    }
    ids
}

pub fn events(description: &Description, guest: &Prepared) -> Result<()> {
    let mut engine = application()?;
    let parent = engine.root();
    let instance = description.mount_component(
        &mut engine,
        parent,
        "event",
        Properties {
            label: "firstLabel",
            completed: "firstDone",
        },
    )?;
    let sibling = engine.find("sibling").unwrap();
    let button = engine
        .find("ex2/event/toggle")
        .ok_or_else(|| anyhow::anyhow!("missing native event button"))?;
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let allocations = engine.metrics().nodes_created;
    for current in [false, true] {
        let writes = engine.metrics().state_write_count;
        let evaluations = engine.metrics().binding_evaluation_count;
        let effect = engine.click(button)?;
        ensure!(
            !effect.state_changed && !effect.view_changed,
            "activation mutated UI/state"
        );
        ensure!(
            engine.metrics().state_write_count == writes
                && engine.metrics().binding_evaluation_count == evaluations,
            "activation evaluated bindings"
        );
        let request = engine
            .take_component_event()
            .ok_or_else(|| anyhow::anyhow!("event was not emitted"))?;
        ensure!(
            request.identity.instance == instance && request.completed == current,
            "event origin/input mismatch"
        );
        let requested = guest.request_completion(request.completed)?;
        ensure!(
            requested != current,
            "guest did not request completion toggle"
        );
        let subscribers = engine.subscribers("firstDone");
        engine.complete_component_event(&request.identity, Ok(requested))?;
        ensure!(
            engine
                .metrics()
                .bindings_recomputed_for_last_change
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>()
                == subscribers,
            "event had inexact notifications"
        );
        ensure!(
            engine.state("firstDone") == Some(&json!(requested))
                && engine.state("secondDone") == Some(&json!(false)),
            "event escaped mapped property"
        );
        ensure!(
            engine.node(sibling).is_some()
                && engine.nodes().map(|(id, _)| id).collect::<Vec<_>>() == ids
                && engine.metrics().nodes_created == allocations,
            "event rebuilt subtree"
        );
        println!(
            "event current={current} requested={requested} text={:?}",
            text(&engine, instance.root())
        );
    }
    engine.remove_component(&instance)?;
    ensure!(
        engine.subscribers("firstDone").is_empty() && engine.find("ex2/event/toggle").is_none(),
        "event owner cleanup failed"
    );
    println!("PASS host-owned completion events, stable IDs, exact subscriptions and cleanup");
    Ok(())
}
