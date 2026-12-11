use json_browser_protocol::{Action, Node, parse};
use serde_json::{Value, json};

fn page(root: Value) -> Value {
    json!({
        "version":1,"title":"Field guide",
        "styles":{"title":{"fontWeight":700}},
        "fragments":{"heading":{"type":"text","id":{"$prop":"id"},"text":{"$prop":"label"},
            "headingLevel":2,"styleRef":"title"}},
        "root":root
    })
}

fn heading(id: &str) -> Value {
    json!({"type":"fragment","use":"heading","props":{"id":id,"label":"Introduction"}})
}

#[test]
fn fragments_resolve_at_root_and_in_templates_and_actions() {
    let doc = parse(&page(heading("top")).to_string(), "guide").unwrap();
    assert_eq!(doc.root.id(), Some("top"));
    assert_eq!(doc.root.style().font_weight, Some(700));
    let mut authored = page(json!({"type":"container","id":"page","children":[
        {"type":"repeat","collection":"books","template":heading("title")},
        {"type":"button","text":"Add","onClick":{"action":"confirm","message":"Add?","then":{
            "action":"append","parent":"page","node":heading("other")}}},
        {"type":"link","text":"Added heading","target":"other"}
    ]}));
    authored["collections"] = json!({"books":{"key":"id","fields":{"name":""}}});
    authored["state"] = json!({"books":[]});
    let doc = parse(&authored.to_string(), "guide").unwrap();
    assert!(doc.section_link_warnings.is_empty());
    let Node::Container { children, .. } = doc.root else {
        panic!()
    };
    let Node::Repeat { template, .. } = &children[0] else {
        panic!()
    };
    assert_eq!(template.id(), Some("title"));
    let Node::Button { on_click, .. } = &children[1] else {
        panic!()
    };
    let Action::Append { node, .. } = on_click.underlying() else {
        panic!()
    };
    assert_eq!(node.id(), Some("other"));
}

#[test]
fn errors_identify_the_authored_use_even_inside_a_disclosure() {
    for (instance, expected) in [
        (heading("top"), "duplicate author ID"),
        (
            json!({"type":"fragment","use":"heading","props":{"id":"other"}}),
            "missing prop \"label\"",
        ),
        (
            json!({"type":"fragment","use":"heading","props":{"id":"other","label":"A","lable":"B"}}),
            "unknown prop \"lable\"",
        ),
        (
            json!({"type":"fragment","use":"heading","props":{"id":[],"label":"A"}}),
            "expected a string, number or boolean",
        ),
        (json!({"type":"fragment","use":"other"}), "unknown fragment"),
    ] {
        let authored = page(
            json!({"type":"disclosure","summary":"Details","children":[heading("top"),instance]}),
        );
        let error = parse(&authored.to_string(), "guide")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("root.children[1]")
                && !error.contains("children[1].children[1]")
                && error.contains(expected),
            "{error}"
        );
    }
}

#[test]
fn invalid_placeholders_and_unbounded_expansion_are_rejected() {
    let mut doc = page(heading("top"));
    doc["fragments"]["heading"]["text"] = json!({"$prop":"label","extra":true});
    assert!(
        parse(&doc.to_string(), "guide")
            .unwrap_err()
            .to_string()
            .contains("placeholder")
    );
    doc["fragments"]["heading"] = json!({"type":"fragment","use":"heading","props":{"id":{"$prop":"id"},"label":{"$prop":"label"}}});
    assert!(
        parse(&doc.to_string(), "guide")
            .unwrap_err()
            .to_string()
            .contains("nested fragment")
    );
    let long = "x".repeat(8192);
    doc["root"] = json!({"type":"fragment","use":"heading","props":{"word":long}});
    doc["fragments"]["heading"] =
        json!({"type":"paragraph","runs":vec![json!({"$prop":"word"});1024]});
    assert!(
        parse(&doc.to_string(), "guide")
            .unwrap_err()
            .to_string()
            .contains("budget")
    );
}

#[test]
fn supplied_children_splice_in_order_and_keep_their_ordinary_node_rules() {
    let mut doc = page(json!({"type":"fragment","use":"card","children":[
        heading("intro"), {"type":"link","text":"Introduction","target":"intro"}
    ]}));
    doc["fragments"]["card"] = json!({"type":"container","children":[{"type":"container","children":[
        {"type":"text","id":"first","text":"First"}, {"$children":true},
        {"type":"text","id":"last","text":"Last"}
    ]}]});
    let parsed = parse(&doc.to_string(), "card").unwrap();
    assert!(parsed.section_link_warnings.is_empty());
    let Node::Container { children, .. } = parsed.root else {
        panic!()
    };
    let Node::Container { children, .. } = &children[0] else {
        panic!()
    };
    assert_eq!(
        children.iter().map(Node::id).collect::<Vec<_>>(),
        [Some("first"), Some("intro"), None, Some("last")]
    );

    doc["root"]["children"] = json!([]);
    parse(&doc.to_string(), "card").unwrap();
    doc["fragments"]["card"]["type"] = json!("disclosure");
    doc["fragments"]["card"]["summary"] = json!("Details");
    doc["root"]["children"] = json!([heading("last"), heading("last")]);
    let error = parse(&doc.to_string(), "card").unwrap_err().to_string();
    assert!(
        error.contains("root.children[1] (fragment \"heading\")")
            && error.contains("duplicate author ID"),
        "{error}"
    );

    doc["fragments"]["card"] =
        json!({"type":"link","target":"intro","label":"Open","children":[{"$children":true}]});
    doc["root"]["children"] = json!([{"type":"link","text":"Nested","target":"intro"}]);
    assert!(parse(&doc.to_string(), "card").is_err());
}

#[test]
fn invalid_child_slots_and_unexpected_content_are_reported() {
    let mut doc = page(json!({"type":"fragment","use":"card"}));
    for (definition, content, expected) in [
        (json!([{"$children":true}]), None, "missing children array"),
        (
            json!([{"$children":true}]),
            Some(json!(null)),
            "expected an array",
        ),
        (json!([]), Some(json!([])), "has no child slot"),
        (
            json!([{"$children":true},{"$children":true}]),
            Some(json!([])),
            "only one child slot",
        ),
        (json!([{"$children":false}]), Some(json!([])), "expected"),
    ] {
        doc["fragments"]["card"] = json!({"type":"container","children":definition});
        if let Some(value) = content {
            doc["root"]["children"] = value
        }
        let error = parse(&doc.to_string(), "card").unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn nested_uses_cannot_compose_an_unbounded_tree() {
    let mut body = json!({"type":"container","children":[{"$children":true}]});
    for _ in 0..8 {
        body = json!({"type":"container","children":[body]});
    }
    let mut content = json!({"type":"text","text":"Bottom"});
    for _ in 0..9 {
        content = json!({"type":"fragment","use":"wrapper","children":[content]});
    }
    let mut doc = page(content);
    doc["fragments"]["wrapper"] = body;
    let error = parse(&doc.to_string(), "nested").unwrap_err().to_string();
    assert!(error.contains("too deeply nested"), "{error}");
}
