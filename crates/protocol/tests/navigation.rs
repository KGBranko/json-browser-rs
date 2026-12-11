use json_browser_protocol::{parse, validate_navigation_path};
use serde_json::json;

#[test]
fn external_links_validate_the_literal_destination_before_loading() {
    let page = |root| json!({"version":1,"title":"Links","root":root}).to_string();
    for (target, valid) in [
        ("https://example.org/download/52?q=a#notes", true),
        ("mailto:reader+events@example.org", true),
        ("annual meeting/notice.PDF", true),
        ("events/meeting.ics", true),
        ("http://example.org", false),
        ("https://user@example.org", false),
        ("mailto:reader@example.org?subject=x", false),
        ("file:///info.pdf", false),
        ("//share/info.pdf", false),
        ("C:\\info.pdf", false),
        ("../events/meeting.ics", false),
        ("docs/%2e%2e/info.pdf", false),
        ("docs/CON.pdf", false),
        ("tools/application.exe", false),
    ] {
        let link = json!({"type":"link","text":"Open","external":target});
        assert_eq!(parse(&page(link), "guide").is_ok(), valid, "{target}");
    }
    for other in ["href", "target"] {
        let mut link = json!({"type":"link","text":"Open","external":"agenda.pdf"});
        link[other] = json!("next");
        assert!(parse(&page(link), "guide").is_err());
    }
}

#[test]
fn navigation_accepts_literal_local_paths_and_https_but_rejects_unsafe_syntax() {
    for path in [
        "page.json",
        "../other page.json",
        "/documents/page.json",
        "C:\\documents\\page.json",
        "D:/documents/page.json",
        "https://example.com/a.json",
        "HTTPS://example.com/a.json",
    ] {
        validate_navigation_path(path).unwrap();
        let doc = json!({"version":1,"title":"Local","root":{"type":"button","text":"Open","onClick":{"action":"navigate","path":path}}});
        parse(&doc.to_string(), "local.json").unwrap();
    }
    for path in [
        "",
        "  ",
        "a\n.json",
        "a\0.json",
        "http://example.com/a.json",
        "https://user:password@example.com/a.json",
        "https://example.com/a.json#fragment",
        "https://example.com\\a.json",
        " https://example.com/a.json",
        "file:///page.json",
        "mailto:a",
        "C:page.json",
        "page.json:stream",
        "//server/share/a.json",
        "\\\\server\\share\\a.json",
        "\\/server/share/a.json",
        "/\\server/share/a.json",
        "\\\\?\\C:\\page.json",
    ] {
        assert!(validate_navigation_path(path).is_err(), "{path:?}");
        let doc = json!({"version":1,"title":"Invalid","root":{"type":"button","text":"Open","onClick":{"action":"navigate","path":path}}});
        let error = parse(&doc.to_string(), "bad.json").unwrap_err().to_string();
        assert!(error.contains("root.onClick.path"), "{error}");
    }
    for action in [
        json!({"action":"navigate"}),
        json!({"action":"navigate","path":{"state":"path"}}),
        json!({"action":"navigate","path":"page.json","value":1}),
    ] {
        let doc = json!({"version":1,"title":"Invalid","root":{"type":"button","text":"Open","onClick":action}});
        assert!(parse(&doc.to_string(), "bad.json").is_err());
    }
    let doc = json!({"version":1,"title":"Template","root":{"type":"button","text":"Append","onClick":{"action":"append","parent":"future","node":{"type":"button","text":"Bad","onClick":{"action":"navigate","path":"http://example.com"}}}}});
    let error = parse(&doc.to_string(), "bad.json").unwrap_err().to_string();
    assert!(error.contains("onClick.node.onClick.path"), "{error}");
}

#[test]
fn section_links_and_heading_metadata_are_checked_in_templates_too() {
    for node in [
        json!({"type":"text","text":"Bad","headingLevel":7}),
        json!({"type":"text","text":"Bad","headingLevel":0}),
        json!({"type":"container","headingLevel":1,"children":[]}),
        json!({"type":"container","headingLevel":1,"label":" ","children":[]}),
        json!({"type":"link","text":"Both","href":"next.json","target":"details"}),
        json!({"type":"link","text":"Empty","target":" "}),
    ] {
        for root in [
            node.clone(),
            json!({"type":"button","text":"Add","onClick":{"action":"append","parent":"future","node":node}}),
        ] {
            let doc = json!({"version":1,"title":"Guide","root":root});
            assert!(parse(&doc.to_string(), "guide").is_err());
        }
    }
}
#[test]
fn inline_links_require_a_label_and_one_valid_destination() {
    for run in [
        json!({"text":"click"}),
        json!({"text":" ", "target":"top"}),
        json!({"text":"click","target":"top","href":"page.json"}),
        json!({"text":"click","external":"javascript:alert(1)"}),
        json!({"text":"click","href":"page.json","extra":true}),
    ] {
        let doc = json!({"version":1,"title":"Inline","root":{"type":"paragraph","runs":[run]}});
        assert!(parse(&doc.to_string(), "inline.json").is_err());
    }
}
#[test]
fn section_warnings_follow_row_scope_even_for_empty_collections() {
    let doc = json!({"version":1,"title":"Rows","state":{"items":[]},
    "collections":{"items":{"key":"id","fields":{"name":""}}},
    "root":{"type":"container","children":[
        {"type":"text","id":"page","text":"Global","headingLevel":2},
        {"type":"disclosure","summary":"Details","children":[
            {"type":"text","id":"closed","text":"Hidden heading","headingLevel":2}]},
        {"type":"repeat","collection":"items","template":{"type":"container","children":[
            {"type":"link","label":"Within row","target":"row","children":[{"type":"text","text":"Go"}]},
            {"type":"paragraph","runs":[{"text":"Fallback","target":"closed"}]},
            {"type":"text","id":"row","text":{"item":"name"},"headingLevel":2},
            {"type":"text","id":"page","text":"Shadows global heading"},
            {"type":"link","text":"Wrong kind","target":"page"}]}},
        {"type":"repeat","collection":"items","template":{"type":"link","text":"Sibling","target":"row"}},
        {"type":"link","text":"Outside","target":"row"}
    ]}});
    let warnings = parse(&doc.to_string(), "rows")
        .unwrap()
        .section_link_warnings;
    assert_eq!(warnings.len(), 3, "{warnings:?}");
    assert!(warnings[0].contains("Wrong kind") && warnings[0].contains("without a heading level"));
    assert!(warnings[1].contains("Sibling") && warnings[1].contains("No heading"));
    assert!(warnings[2].contains("Outside") && warnings[2].contains("No heading"));
}

#[test]
fn group_links_validate_their_content_at_the_authored_path() {
    let group = json!({"type":"link","label":"Open guide","target":"guide","children":[
        {"type":"container","children":[{"type":"text","text":"Guide"}]}
    ]});
    for (child, path) in [
        (
            json!({"type":"button","text":"Save","onClick":{"action":"alert","message":"Saved"}}),
            "children[0]",
        ),
        (
            json!({"type":"input","value":{"state":"name"}}),
            "children[0]",
        ),
        (
            json!({"type":"link","text":"Help","href":"help.json"}),
            "children[0]",
        ),
        (group.clone(), "children[0]"),
        (
            json!({"type":"paragraph","runs":["See ",{"text":"Help","href":"help.json"}]}),
            "children[0].runs[1]",
        ),
        (
            json!({"type":"disclosure","summary":"More","children":[]}),
            "children[0]",
        ),
    ] {
        let mut root = group.clone();
        root["children"][0]["children"][0] = child;
        let doc = json!({"version":1,"title":"Group","root":root});
        let e = parse(&doc.to_string(), "group.json")
            .unwrap_err()
            .to_string();
        assert!(e.contains(&format!("root.children[0].{path}:")), "{e}");
    }
    for (key, value, expected) in [
        ("label", json!(null), "label"),
        ("text", json!("Also text"), "either text or children"),
        ("href", json!("help.json"), "one of"),
        ("children", json!([]), "children"),
    ] {
        let mut root = group.clone();
        root[key] = value;
        let doc = json!({"version":1,"title":"Group","root":root});
        let e = parse(&doc.to_string(), "group.json")
            .unwrap_err()
            .to_string();
        assert!(e.contains(expected), "{e}");
    }
}
