use json_browser_engine::{Engine, MutationResult, Property};
use json_browser_protocol::{Color, Node, parse};
use serde_json::json;

fn fixture() -> Engine {
    let doc = json!({"version":1,"title":"Properties", "styles":{"panel":{"background":"#112233"}}, "state":{"shown":true,"active":true,"branch":true,"colorFlag":true,"text":"cached","count":0}, "root":{"type":"container","children":[
        {"id":"section","type":"container","styleRef":"panel","bindings":{"visible":{"state":"shown"},"background":["if",{"state":"branch"},["if",{"state":"colorFlag"},"#AABBCC","#aabbcc"],"#aabbcc"]},"children":[
            {"id":"input","type":"input","value":{"state":"text"},"bindings":{"enabled":{"state":"active"}}},
            {"id":"button","type":"button","text":"Add","bindings":{"enabled":{"state":"active"}},"onClick":{"action":"add","path":"count","value":1}},
            {"id":"colored","type":"text","text":"Constant","bindings":{"color":["if",{"state":"active"},"#123456","#654321"]}}
        ]}, {"id":"unrelated","type":"text","text":{"state":"count"}}
    ]}});
    let mut engine = Engine::new(parse(&doc.to_string(), "properties.json").unwrap()).unwrap();
    engine.take_dirty();
    engine
}

#[test]
fn properties_invalidate_only_relevant_work_and_hidden_values_remain_current() {
    let mut engine = fixture();
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let section = engine.find("section").unwrap();
    let input = engine.find("input").unwrap();
    let button = engine.find("button").unwrap();
    let before = engine.metrics().binding_evaluation_count;
    engine.write_state("active", json!(false)).unwrap();
    assert_eq!(engine.metrics().binding_evaluation_count, before + 3);
    let dirty = engine.take_dirty();
    assert!(
        dirty.text_measure.is_empty() && dirty.layout.is_empty() && dirty.visibility.is_empty()
    );
    assert_eq!(dirty.hit_test.len(), 2);
    assert_eq!(dirty.paint.len(), 3);
    assert!(!engine.is_interactive(button));
    assert_eq!(engine.click(button).unwrap(), MutationResult::default());
    assert!(engine.edit_text(input, "Blocked".into()).is_err());
    assert_eq!(engine.state("text"), Some(&json!("cached")));
    engine.write_state("shown", json!(false)).unwrap();
    assert!(!engine.is_visible(input));
    let dirty = engine.take_dirty();
    assert_eq!(
        dirty.visibility.into_iter().collect::<Vec<_>>(),
        vec![section]
    );
    assert!(dirty.text_measure.is_empty());
    assert_eq!(dirty.layout.len(), 2);
    engine
        .write_state("text", json!("Updated while hidden"))
        .unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        1
    );
    assert_eq!(
        engine.node(input).unwrap().text.as_deref(),
        Some("Updated while hidden")
    );
    engine.write_state("shown", json!(true)).unwrap();
    engine.write_state("active", json!(true)).unwrap();
    assert!(engine.is_interactive(input));
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    assert_eq!(engine.metrics().nodes_removed, 0);
}

#[test]
fn equal_palette_results_replace_dependencies_without_paint_and_removal_releases_all_properties() {
    let mut engine = fixture();
    let section = engine.find("section").unwrap();
    assert_eq!(
        engine.node(section).unwrap().style.background,
        Some(Color([170, 187, 204]))
    );
    engine.write_state("branch", json!(false)).unwrap();
    assert_eq!(
        engine.metrics().bindings_recomputed_for_last_change.len(),
        1
    );
    assert!(engine.pending_work().paint.is_empty());
    assert!(engine.subscribers("colorFlag").is_empty());
    let before = engine.metrics().binding_evaluation_count;
    engine.write_state("colorFlag", json!(false)).unwrap();
    assert_eq!(engine.metrics().binding_evaluation_count, before);
    engine.write_state("branch", json!(true)).unwrap();
    assert!(
        engine.pending_work().paint.is_empty(),
        "RGB equality ignores authored hex case"
    );
    let bindings: Vec<_> = engine
        .nodes()
        .filter(|(id, node)| *id == section || node.parent == Some(section))
        .flat_map(|(_, n)| n.bindings.clone())
        .collect();
    assert!(
        bindings
            .iter()
            .any(|id| engine.binding(*id).unwrap().property == Property::Background)
    );
    engine.remove_subtree(section).unwrap();
    for key in ["shown", "active", "branch", "colorFlag", "text"] {
        assert!(engine.subscribers(key).is_empty());
    }
    for id in bindings {
        assert!(engine.binding(id).is_none());
    }
    assert!(engine.pending_work().visibility.is_empty());
    let bad: Node = serde_json::from_value(json!({"type":"text","text":"bad","bindings":{"background":["if",true,"#FFFFFF","invalid"]}})).unwrap();
    let created = engine.metrics().nodes_created;
    assert!(engine.append_child(engine.root(), bad).is_err());
    assert_eq!(engine.metrics().nodes_created, created);
}

#[test]
fn a_color_update_in_ten_thousand_nodes_is_paint_only_and_selective() {
    let mut children = vec![
        json!({"id":"target","type":"text","text":"Label","bindings":{"color":["if",{"state":"flag"},"#112233","#445566"]}}),
    ];
    children.extend((0..9998).map(|_| json!({"type":"text","text":{"state":"other"}})));
    let doc = json!({"version":1,"title":"Property scale","state":{"flag":true,"other":"constant"},"root":{"type":"container","children":children}});
    let mut engine =
        Engine::new(parse(&doc.to_string(), "large-properties.json").unwrap()).unwrap();
    engine.take_dirty();
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let before = engine.metrics().binding_evaluation_count;
    engine.write_state("flag", json!(false)).unwrap();
    assert_eq!(engine.metrics().binding_evaluation_count, before + 1);
    let dirty = engine.take_dirty();
    assert_eq!(
        dirty.paint.into_iter().collect::<Vec<_>>(),
        vec![engine.find("target").unwrap()]
    );
    assert!(dirty.text_measure.is_empty() && dirty.layout.is_empty() && dirty.hit_test.is_empty());
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    assert_eq!(engine.metrics().nodes_created, 10_000);
    assert_eq!(engine.metrics().nodes_removed, 0);
    assert_eq!(
        engine.write_state("flag", json!(false)).unwrap(),
        MutationResult::default()
    );
    assert!(engine.pending_work().paint.is_empty());
}
