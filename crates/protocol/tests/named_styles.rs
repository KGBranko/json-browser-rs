use json_browser_protocol::{Action, Color, Node, parse};
use serde_json::json;

#[test]
fn document_font_is_optional_and_uses_the_same_family_names_as_styles() {
    let mut doc = json!({"version":1,"title":"Menu","root":{"type":"text","text":"Hello"}});
    assert!(
        parse(&doc.to_string(), "menu.json")
            .unwrap()
            .default_font_family
            .is_none()
    );
    doc["defaultFontFamily"] = json!("Courier New");
    assert_eq!(
        parse(&doc.to_string(), "menu.json")
            .unwrap()
            .default_font_family
            .as_deref(),
        Some("Courier New")
    );
    for bad in [
        json!(null),
        json!(42),
        json!(" "),
        json!("Name\nHere"),
        json!("x".repeat(129)),
    ] {
        doc["defaultFontFamily"] = bad;
        let error = parse(&doc.to_string(), "menu.json")
            .unwrap_err()
            .to_string();
        assert!(error.contains("defaultFontFamily"), "{error}");
    }
}

#[test]
fn named_style_merges_only_authored_fields_including_in_templates_and_append() {
    let doc = json!({
        "version":1, "title":"Style scope",
        "collections":{"items":{"key":"id","fields":{"name":""}}},
        "state":{"items":[]},
        "root":{"type":"container","id":"root","styleRef":"label","children":[
            {"type":"repeat","collection":"items","template":{
                "type":"text","text":{"item":"name"},"styleRef":"label",
                "style":{"color":null,"background":"#444444"}
            }},
            {"type":"button","text":"Add","onClick":{"action":"append","parent":"root","node":{
                "type":"text","text":"New","styleRef":"label","style":{"fontSize":16}
            }}}
        ]},
        "styles":{"label":{"color":"#112233","background":"#FFFFFF","fontSize":22}}
    });
    let document = parse(&doc.to_string(), "scope.json").unwrap();
    assert_eq!(document.root.style().font_size, 22.0);
    let Node::Container { children, .. } = document.root else {
        panic!()
    };
    let Node::Repeat { template, .. } = &children[0] else {
        panic!()
    };
    assert_eq!(template.style().font_size, 22.0);
    assert_eq!(template.style().color, None);
    assert_eq!(template.style().background, Some(Color([0x44; 3])));
    let Node::Button {
        on_click: Action::Append { node, .. },
        ..
    } = &children[1]
    else {
        panic!()
    };
    assert_eq!(node.style().font_size, 16.0);
    assert_eq!(node.style().background, Some(Color([255; 3])));
    assert_eq!(node.style().color, Some(Color([0x11, 0x22, 0x33])));
}

#[test]
fn invalid_unused_definitions_and_nested_references_identify_the_source() {
    let mut doc = json!({"version":1,"title":"Errors","root":{"type":"container","children":[]}});
    for (styles, expected) in [
        (json!({"unused":{"fontSize":0}}), "fontSize"),
        (json!({"unused":{"color":"red"}}), "color"),
        (json!({"unused":{"padding":8}}), "padding"),
        (json!({"unused":null}), "unused"),
        (json!({"":{}}), "nonempty name"),
        (json!(null), "styles"),
    ] {
        doc["styles"] = styles;
        let error = parse(&doc.to_string(), "bad.json").unwrap_err().to_string();
        assert!(
            error.contains("bad.json") && error.contains("styles") && error.contains(expected),
            "{error}"
        );
    }
    doc["styles"] = json!({});
    doc["root"]["children"] = json!([{"type":"button","text":"Add","onClick":{
        "action":"append","parent":"p","node":{"type":"text","text":"New","styleRef":"Missing"}
    }}]);
    let error = parse(&doc.to_string(), "bad.json").unwrap_err().to_string();
    assert!(
        error.contains("root.children[0].onClick.node.styleRef") && error.contains("Missing"),
        "{error}"
    );
}

#[test]
fn typography_inherits_named_fields_and_validates_font_declarations() {
    let mut doc = json!({"version":1,"title":"Heading","fonts":{"Display":"assets/face.ttf"},
        "styles":{"hero":{"fontFamily":"Display","fontWeight":800,"letterSpacing":-4.25,"lineHeight":1.01}},
        "root":{"type":"text","text":"Headline","styleRef":"hero","style":{"fontWeight":650}}});
    let parsed = parse(&doc.to_string(), "heading").unwrap();
    let style = parsed.root.style();
    assert_eq!(style.font_family.as_deref(), Some("Display"));
    assert_eq!(style.font_weight, Some(650));
    assert_eq!(style.line_height, Some(1.01));
    assert_eq!(style.letter_spacing.unwrap().at(63.0), -4.25);
    doc["styles"]["hero"]["letterSpacing"] = json!({"em":-0.067});
    let scaled = parse(&doc.to_string(), "heading").unwrap();
    assert!((scaled.root.style().letter_spacing.unwrap().at(63.0) + 4.221).abs() < 0.001);
    let small = json!({"upTo":600,"min":24,"max":60,"viewportPercent":8});
    let large = json!({"min":32,"max":80,"viewportPercent":6});
    doc["styles"]["hero"]["fluidFontSize"] = json!([small, large]);
    let fluid = parse(&doc.to_string(), "heading").unwrap();
    let size = fluid.root.style().fluid_font_size.as_ref().unwrap();
    assert_eq!(size.at(600.0), 48.0);
    assert!((size.at(601.0) - 36.06).abs() < 0.001);
    for (field, bad) in [
        ("fluidFontSize", json!([small, small, large])),
        ("fluidFontSize", json!([small])),
        ("fontWeight", json!(0)),
        ("fontWeight", json!(1001)),
        ("fontFamily", json!("  ")),
        ("lineHeight", json!(0)),
        ("letterSpacing", json!("4px")),
    ] {
        doc["styles"]["unused"] = json!({field:bad});
        assert!(
            parse(&doc.to_string(), "heading")
                .unwrap_err()
                .to_string()
                .contains(field)
        );
    }
    doc["styles"].as_object_mut().unwrap().remove("unused");
    for path in [
        "../face.ttf",
        "/face.ttf",
        "C:/face.ttf",
        "https://example.com/face.ttf",
        "a/../face.ttf",
        "face.woff2",
    ] {
        doc["fonts"]["Display"] = json!(path);
        assert!(
            parse(&doc.to_string(), "heading")
                .unwrap_err()
                .to_string()
                .contains("fonts")
        );
    }
}
