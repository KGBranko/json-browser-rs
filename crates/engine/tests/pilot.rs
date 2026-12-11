use json_browser_engine::{Engine, NodeId, PilotCandidate};
use json_browser_protocol::pilot::{self, Descriptor, Input, Presentation};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};

fn engine() -> Engine {
    Engine::new(json_browser_protocol::parse(&json!({"version":1,"title":"pilot","state":{"a":2,"b":1,"note":"kept","label":"Progress"},"persist":["a","note"],"root":{"type":"container","id":"page","children":[{"type":"input","id":"note","value":{"state":"note"}},{"type":"container","id":"slot","children":[]}]}}).to_string(), "test").unwrap()).unwrap()
}
fn descriptor(surface: bool) -> Arc<Descriptor> {
    let root = if surface {
        json!({"type":"surface","id":"control","width":200,"height":40,"semantics":{"role":"progress","label":"label","value":"value"}})
    } else {
        json!({"type":"button","id":"control","event":"change"})
    };
    let d: Descriptor = pilot::parse(&json!({"version":1,"properties":{"label":{"type":"string","maxBytes":256},"value":{"type":"u32","min":0,"max":5}},"events":if surface {json!({})} else {json!({"change":"value"})},"root":root}).to_string()).unwrap();
    d.validate().unwrap();
    Arc::new(d)
}
fn presentation(surface: bool, text: &str) -> Presentation {
    pilot::parse(&json!({"version":1,"nodes":[if surface {json!({"id":"control","commands":[{"op":"rect","bounds":[-100,-100,500,500],"color":[20,150,60]}]})} else {json!({"id":"control","text":text})}]}).to_string()).unwrap()
}
fn candidate(e: &Engine, name: &str, key: &str, surface: bool) -> PilotCandidate {
    PilotCandidate {
        name: name.into(),
        parent: e.find("slot").unwrap(),
        descriptor: descriptor(surface),
        bindings: BTreeMap::from([
            (
                "label".into(),
                Input::State {
                    state: "label".into(),
                },
            ),
            ("value".into(), Input::State { state: key.into() }),
        ]),
        events: if surface {
            BTreeMap::new()
        } else {
            BTreeMap::from([("change".into(), key.into())])
        },
        presentation: presentation(surface, "Choose"),
    }
}
fn mount(e: &mut Engine, name: &str, key: &str, surface: bool) -> NodeId {
    let c = candidate(e, name, key, surface);
    e.pilot_mount(c).unwrap()
}
fn refresh(e: &mut Engine, root: NodeId, surface: bool) {
    let job = e.pilot_present(root).unwrap();
    e.pilot_finish_present(&job.ticket, Ok(presentation(surface, "Updated")))
        .unwrap();
}

#[test]
fn inputs_are_exact_equal_writes_noop_and_updates_preserve_runtime_ids() {
    let mut e = engine();
    let a = mount(&mut e, "a", "a", false);
    let b = mount(&mut e, "b", "b", false);
    let p = mount(&mut e, "p", "a", true);
    let ids: Vec<_> = e.nodes().map(|(id, _)| id).collect();
    let allocated = e.metrics().nodes_created;
    e.write_state("note", json!("edited")).unwrap();
    assert!(e.pilot_dirty().is_empty());
    e.write_state("a", json!(2)).unwrap();
    assert!(e.pilot_dirty().is_empty());
    e.write_state("a", json!(3)).unwrap();
    assert_eq!(e.pilot_dirty(), vec![a, p]);
    assert!(e.pilot_mounts()[&b].ready);
    refresh(&mut e, a, false);
    refresh(&mut e, p, true);
    assert_eq!(e.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    assert_eq!(e.metrics().nodes_created, allocated);
    assert_eq!(e.state("b"), Some(&json!(1)));
}
#[test]
fn live_domains_reject_atomic_and_persisted_writes_before_changes_then_release() {
    let mut e = engine();
    let root = mount(&mut e, "a", "a", false);
    for invalid in [json!(6), json!(-1), json!(2.0), json!(true), Value::Null] {
        assert!(
            e.write_states(serde_json::from_value(json!({"a":invalid,"note":"lost"})).unwrap())
                .is_err()
        );
        assert_eq!(e.state("a"), Some(&json!(2)));
        assert_eq!(e.state("note"), Some(&json!("kept")));
    }
    assert!(
        e.restore_persistent_state(serde_json::from_value(json!({"a":9,"note":"lost"})).unwrap())
            .is_err()
    );
    assert!(e.pilot_dirty().is_empty());
    e.remove_subtree(root).unwrap();
    e.write_state("a", json!(9)).unwrap();
    assert!(e.pilot_dirty().is_empty());
    assert!(e.pilot_mounts().is_empty());
}
#[test]
fn event_conflicts_duplicates_and_foreign_document_results_cannot_commit() {
    let mut e = engine();
    let a = mount(&mut e, "a", "a", false);
    let source = e.pilot_mounts()[&a].ids["control"];
    e.click(source).unwrap();
    let old = e.pilot_take_event().unwrap();
    assert!(e.pilot_take_event().is_none());
    e.write_state("a", json!(3)).unwrap();
    e.write_state("a", json!(2)).unwrap();
    assert!(
        e.pilot_finish_event(&old.ticket, Ok(Some(("change".into(), json!(5)))))
            .is_err()
    );
    refresh(&mut e, a, false);
    e.click(source).unwrap();
    let next = e.pilot_take_event().unwrap();
    assert!(e.pilot_finish_event(&old.ticket, Ok(None)).is_err());
    e.write_state("note", json!("kept edit")).unwrap();
    e.pilot_finish_event(&next.ticket, Ok(Some(("change".into(), json!(4)))))
        .unwrap();
    assert_eq!(e.state("a"), Some(&json!(4)));
    let mut other = engine();
    mount(&mut other, "a", "a", false);
    assert!(other.pilot_finish_event(&next.ticket, Ok(None)).is_err());
    assert!(e.pilot_finish_event(&next.ticket, Ok(None)).is_err());
}
#[test]
fn presentations_are_transactional_reject_aba_and_recover_without_new_nodes() {
    let mut e = engine();
    let a = mount(&mut e, "a", "a", false);
    let source = e.pilot_mounts()[&a].ids["control"];
    let old = e.pilot_present(a).unwrap();
    e.write_state("a", json!(3)).unwrap();
    e.write_state("a", json!(2)).unwrap();
    assert!(
        e.pilot_finish_present(&old.ticket, Ok(presentation(false, "stale")))
            .is_err()
    );
    assert_eq!(e.node(source).unwrap().text.as_deref(), Some("Choose"));
    let next = e.pilot_present(a).unwrap();
    assert!(
        e.pilot_finish_present(&old.ticket, Err("old".into()))
            .is_err()
    );
    assert!(
        e.pilot_finish_present(
            &next.ticket,
            Ok(Presentation {
                version: 1,
                nodes: vec![]
            })
        )
        .is_err()
    );
    assert!(e.click(source).is_err());
    assert!(!e.pilot_mounts()[&a].ready);
    e.pilot_retry(a);
    refresh(&mut e, a, false);
    assert!(e.node(source).unwrap().enabled);
    assert_eq!(e.find("pilot/a/control"), Some(source));
}
#[test]
fn targeted_replacement_preserves_other_instances_edits_and_valid_work_on_rejection() {
    let mut e = engine();
    let a = mount(&mut e, "a", "a", false);
    let b = mount(&mut e, "b", "b", false);
    let source = e.pilot_mounts()[&a].ids["control"];
    let ids = e.pilot_mounts()[&b].ids.clone();
    let note = e.find("note");
    e.click(source).unwrap();
    let pending = e.pilot_take_event().unwrap();
    let mut invalid = candidate(&e, "a", "a", false);
    invalid.events.insert("extra".into(), "a".into());
    assert!(e.pilot_mount(invalid).is_err());
    assert_eq!(e.find("pilot/a/control"), Some(source));
    e.pilot_finish_event(&pending.ticket, Ok(None)).unwrap();
    e.write_state("note", json!("personal edit")).unwrap();
    let c = candidate(&e, "a", "a", false);
    let replacement = e.pilot_mount(c).unwrap();
    assert_ne!(a, replacement);
    assert_eq!(e.pilot_mounts()[&b].ids, ids);
    assert_eq!(e.find("note"), note);
    assert_eq!(e.state("note"), Some(&json!("personal edit")));
    assert!(e.pilot_finish_event(&pending.ticket, Ok(None)).is_err());
}
#[test]
fn ownership_cleanup_remount_and_ordinary_documents_cannot_forge_events() {
    let mut e = engine();
    let root = mount(&mut e, "a", "a", false);
    let work = e.pilot_present(root).unwrap();
    assert!(e.execute(json_browser_protocol::Action::PilotEmit).is_err());
    e.remove_subtree(root).unwrap();
    let remount = mount(&mut e, "a", "a", false);
    assert_ne!(root, remount);
    assert!(
        e.pilot_finish_present(&work.ticket, Ok(presentation(false, "late")))
            .is_err()
    );
    assert!(json_browser_protocol::parse(r#"{"version":1,"title":"bad","root":{"type":"button","text":"bad","onClick":{"action":"pilotemit"}}}"#,"test").is_err());
}
#[test]
fn strict_json_geometry_and_property_domains_reject_unsupported_data() {
    assert!(pilot::parse::<Value>(r#"{"a":{"b":1,"b":2}}"#).is_err());
    assert!(pilot::parse::<Value>(&" ".repeat(16 * 1024 + 1)).is_err());
    let d = descriptor(true);
    for commands in [
        json!([]),
        json!([{"op":"rect","bounds":[0,0,0,5],"color":[0,0,0]}]),
        json!([{"op":"circle","center":[0,0],"radius":4,"color":[0,0,0],"extra":true}]),
    ] {
        let p: Presentation = pilot::parse(
            &json!({"version":1,"nodes":[{"id":"control","commands":commands}]}).to_string(),
        )
        .unwrap();
        assert!(p.validate(&d).is_err());
    }
}
