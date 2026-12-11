use json_browser_engine::Engine;
use json_browser_protocol::parse;
use serde_json::json;

#[test]
fn one_label_update_in_ten_thousand_nodes_reevaluates_only_its_binding() {
    let children: Vec<_> = (0..9999)
        .map(|i| json!({"id":format!("label-{i}"), "type":"text", "text":{"state":if i == 0 { "selected" } else { "other" }}}))
        .collect();
    let document = json!({"version":1, "title":"Incremental scale regression", "state":{"selected":"before", "other":"unchanged"}, "root":{"type":"container", "children":children}});
    let mut engine = Engine::new(parse(&document.to_string(), "large.json").unwrap()).unwrap();
    engine.take_dirty();
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let target = engine.find("label-0").unwrap();
    let unchanged: Vec<_> = engine
        .nodes()
        .filter(|(id, _)| *id != target)
        .map(|(id, n)| (id, n.text.as_ref().map(|s| s.as_ptr())))
        .collect();
    let before = engine.metrics().binding_evaluation_count;
    engine.write_state("selected", json!("after")).unwrap();
    assert_eq!(engine.nodes().count(), 10_000);
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    assert_eq!(engine.metrics().binding_evaluation_count, before + 1);
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        1
    );
    assert_eq!(
        engine.metrics().nodes_with_changed_computed_properties,
        vec![target]
    );
    assert_eq!(engine.metrics().nodes_created, 10_000);
    assert_eq!(engine.metrics().nodes_removed, 0);
    for (id, allocation) in unchanged {
        assert_eq!(
            engine.node(id).unwrap().text.as_ref().map(|s| s.as_ptr()),
            allocation
        );
    }
    let dirty = engine.take_dirty();
    assert_eq!(
        dirty.text_measure.into_iter().collect::<Vec<_>>(),
        vec![target]
    );
    assert_eq!(
        dirty.layout.len(),
        2,
        "only the label and its root ancestor are invalidated"
    );
    engine.write_state("selected", json!("after")).unwrap();
    assert_eq!(engine.metrics().binding_evaluation_count, before + 1);
    assert!(engine.take_dirty().layout.is_empty());
}
