use json_browser_protocol::{Action, Node, parse};
use serde_json::json;

#[test]
fn shared_layouts_resolve_in_repeats_disclosures_and_appended_nodes() {
    let doc = json!({
        "version":1,"title":"Layouts","state":{"items":[]},
        "collections":{"items":{"key":"id","fields":{"name":""}}},
        "layouts":{"spacing":{"padding":24},"row":{"direction":"row","gap":10,"keepTogether":true}},
        "root":{"type":"container","id":"page","layoutRef":"spacing","children":[
            {"type":"repeat","collection":"items","layoutRef":"spacing","template":{
                "type":"disclosure","summary":"Details","layoutRef":"row","layout":{"gap":0},"children":[]
            }},
            {"type":"button","text":"Add","onClick":{"action":"confirm","message":"Add a row?","then":{
                "action":"append","parent":"page","node":{"type":"container","layoutRef":"row","children":[]}
            }}}
        ]}
    });
    let doc = parse(&doc.to_string(), "layouts.json").unwrap();
    let Node::Container {
        layout, children, ..
    } = &doc.root
    else {
        panic!()
    };
    assert_eq!(layout.padding, 24.);
    let Node::Repeat {
        layout, template, ..
    } = &children[0]
    else {
        panic!()
    };
    assert_eq!(layout.padding, 24.);
    let Node::Container {
        children: disclosure,
        ..
    } = template.as_ref()
    else {
        panic!()
    };
    let Node::Container { layout: body, .. } = &disclosure[1] else {
        panic!()
    };
    assert_eq!(body.gap, 0.);
    assert!(body.keep_together);
    let Node::Button { on_click, .. } = &children[1] else {
        panic!()
    };
    let Action::Append { node, .. } = on_click.underlying() else {
        panic!()
    };
    let Node::Container { layout, .. } = node.as_ref() else {
        panic!()
    };
    assert_eq!(layout.gap, 10.);
    assert!(layout.keep_together);
}

#[test]
fn invalid_definitions_references_and_merged_layouts_report_their_location() {
    let root = json!({"type":"container","children":[]});
    for (definitions, node, expected) in [
        (
            json!({"unused":{"padding":-1}}),
            root.clone(),
            "layouts[\"unused\"].padding",
        ),
        (
            json!({"unused":{"alignItem":"center"}}),
            root.clone(),
            "alignItem",
        ),
        (json!({" ": {}}), root.clone(), "nonempty name"),
        (
            json!({}),
            json!({"type":"container","layoutRef":"missing","children":[]}),
            "root.layoutRef",
        ),
        (
            json!({"row":{}}),
            json!({"type":"text","text":"Hi","layoutRef":"row"}),
            "layoutRef",
        ),
        (
            json!({"row":{"direction":"row","keepTogether":true}}),
            json!({"type":"container","layoutRef":"row","layout":{"direction":"column"},"children":[]}),
            "root.layout",
        ),
    ] {
        let doc = json!({"version":1,"title":"Invalid","layouts":definitions,"root":node});
        let error = parse(&doc.to_string(), "layouts.json")
            .unwrap_err()
            .to_string();
        assert!(error.contains(expected), "{error}");
    }
}
