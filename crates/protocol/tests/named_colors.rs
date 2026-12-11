use json_browser_protocol::{Action, Color, Node, parse};
use serde_json::json;

#[test]
fn colors_resolve_in_named_and_inline_styles_after_fragment_expansion() {
    let accent = Color([0xab, 0xcd, 0xef]);
    let doc = json!({
        "version":1,"title":"Palette","colors":{"accent":"#AbCdEf"},
        "styles":{"cta":{"background":"accent","color":"accent"}},
        "fragments":{"note":{"type":"text","text":"accent","style":{"color":{"$prop":"ink"}}}},
        "state":{"items":[]},"collections":{"items":{"key":"id","fields":{"name":""}}},
        "root":{"type":"container","id":"page","children":[
            {"type":"repeat","collection":"items","template":{"type":"fragment","use":"note","props":{"ink":"accent"}}},
            {"type":"button","text":"Add","styleRef":"cta","style":{"color":null},"onClick":{
                "action":"append","parent":"page","node":{"type":"text","text":"Note","styleRef":"cta","style":{"background":"#010203"}}
            }}
        ]}
    });
    let document = parse(&doc.to_string(), "palette.json").unwrap();
    let Node::Container { children, .. } = document.root else {
        panic!()
    };
    let Node::Repeat { template, .. } = &children[0] else {
        panic!()
    };
    assert_eq!(template.style().color, Some(accent));
    let Node::Button {
        style,
        on_click: Action::Append { node, .. },
        ..
    } = &children[1]
    else {
        panic!()
    };
    assert_eq!(style.color, None);
    assert_eq!(style.background, Some(accent));
    assert_eq!(node.style().color, Some(accent));
    assert_eq!(node.style().background, Some(Color([1, 2, 3])));
}

#[test]
fn color_declarations_and_references_report_the_authored_field() {
    let mut doc = json!({"version":1,"title":"Colors","root":{"type":"container","children":[
        {"type":"text","text":"Hi","style":{"color":"Accent"}}
    ]}});
    for (colors, expected) in [
        (
            json!({"accent":"#123456"}),
            "root.children[0].style.color: unknown named color",
        ),
        (json!({"unused":"#123"}), "colors[\"unused\"]"),
        (json!({"unused":"accent"}), "colors[\"unused\"]"),
        (json!({"#123456":"#654321"}), "colors[\"#123456\"]"),
        (json!({" ":"#654321"}), "colors[\" \"]"),
        (json!(null), "colors"),
    ] {
        doc["colors"] = colors;
        let error = parse(&doc.to_string(), "palette.json")
            .unwrap_err()
            .to_string();
        assert!(error.contains(expected), "{error}");
    }
    doc["colors"] = json!({});
    doc["styles"] = json!({"unused":{"background":"missing"}});
    let error = parse(&doc.to_string(), "palette.json")
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("styles[\"unused\"].background: unknown named color"),
        "{error}"
    );
}
