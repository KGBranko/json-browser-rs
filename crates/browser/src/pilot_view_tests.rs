use super::*;
use crate::accessibility::{Sources, Tree};
use json_browser_engine::PilotCandidate;
use json_browser_protocol::pilot::{self, Descriptor, Input, Presentation};
use serde_json::json;
use std::{collections::BTreeMap, sync::Arc};

fn presentation(surface: bool, text: &str) -> Presentation {
    pilot::parse(&json!({"version":1,"nodes":[if surface {json!({"id":"leaf","commands":[{"op":"rect","bounds":[-100,-100,500,500],"color":[180,40,20]}]})}else{json!({"id":"leaf","text":text})}]}).to_string()).unwrap()
}
fn mount(engine: &mut Engine, name: &str, surface: bool) -> NodeId {
    let descriptor: Descriptor=pilot::parse(&json!({"version":1,"properties":{"label":{"type":"string","maxBytes":256},"value":{"type":"u32","min":0,"max":100}},"events":if surface {json!({})}else{json!({"change":"value"})},"root":if surface {json!({"type":"surface","id":"leaf","width":300,"height":40,"semantics":{"role":"progress","label":"label","value":"value"}})}else{json!({"type":"button","id":"leaf","event":"change"})}}).to_string()).unwrap();
    engine
        .pilot_mount(PilotCandidate {
            name: name.into(),
            parent: engine.root(),
            descriptor: Arc::new(descriptor),
            bindings: BTreeMap::from([
                (
                    "label".into(),
                    Input::Literal {
                        literal: json!("Completion"),
                    },
                ),
                (
                    "value".into(),
                    Input::State {
                        state: "value".into(),
                    },
                ),
            ]),
            events: if surface {
                BTreeMap::new()
            } else {
                BTreeMap::from([("change".into(), "value".into())])
            },
            presentation: presentation(surface, "Choose"),
        })
        .unwrap()
}
#[test]
fn pilot_updates_keep_taffy_focus_clip_paint_and_accessibility_then_cleanup() {
    let mut engine=Engine::new(json_browser_protocol::parse(r#"{"version":1,"title":"pilot view","state":{"value":37,"note":"unchanged"},"root":{"type":"container","children":[{"type":"input","id":"note","value":{"state":"note"}}]}}"#,"test").unwrap()).unwrap();
    let surface = mount(&mut engine, "surface", true);
    let control = mount(&mut engine, "control", false);
    let button = engine.find("pilot/control/leaf").unwrap();
    let paint = engine.find("pilot/surface/leaf").unwrap();
    let note = engine.find("note").unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 240.0, 180.0).unwrap();
    view.set_focus(&engine, Some(button), true);
    let ids = view.ids.clone();
    let count = view.text(note).unwrap().shape_count;
    let mut backend = crate::render::CpuBackend::new();
    let pixels = backend
        .render(&view, &engine, (480, 360), 2.0, None, None)
        .unwrap();
    let rect = view.rects[&paint];
    let mut red = 0;
    for (i, p) in pixels.data().iter().enumerate() {
        if [p.r, p.g, p.b] == [180, 40, 20] {
            red += 1;
            let point = ((i % 480) as f64 / 2.0, (i / 480) as f64 / 2.0);
            assert!(rect.contains(point));
            assert!(view.viewport_rect().contains(point));
        }
    }
    assert!(red > 0);
    let bar = crate::browser::BrowserBar::new().unwrap();
    let mut tree = Tree::default();
    tree.update(Sources {
        bar: (&bar.engine, &bar.view),
        document: (&engine, &view),
        generation: 1,
        bar_focus: false,
        scale: 1.0,
    });
    let accessible = *tree
        .nodes
        .iter()
        .find(|(_, n)| n.role() == accesskit::Role::ProgressIndicator)
        .unwrap()
        .0;
    assert_eq!(tree.nodes[&accessible].numeric_value(), Some(37.0));
    assert_eq!(tree.nodes[&accessible].max_numeric_value(), Some(100.0));
    assert_eq!(tree.nodes[&accessible].label(), Some("Completion"));
    engine.write_state("value", json!(63)).unwrap();
    let work = engine.pilot_present(control).unwrap();
    view.sync(&mut engine, 240.0, 180.0).unwrap();
    assert_eq!(view.input.focused, Some(button));
    assert!(engine.click(button).is_err());
    tree.update(Sources {
        bar: (&bar.engine, &bar.view),
        document: (&engine, &view),
        generation: 1,
        bar_focus: false,
        scale: 1.0,
    });
    assert!(tree.nodes[&accessible].is_busy());
    assert_eq!(tree.nodes[&accessible].numeric_value(), Some(63.0));
    engine
        .pilot_finish_present(&work.ticket, Ok(presentation(false, "Updated")))
        .unwrap();
    let work = engine.pilot_present(surface).unwrap();
    engine
        .pilot_finish_present(&work.ticket, Ok(presentation(true, "")))
        .unwrap();
    view.sync(&mut engine, 240.0, 180.0).unwrap();
    assert_eq!(view.ids, ids);
    assert_eq!(view.input.focused, Some(button));
    assert_eq!(view.text(note).unwrap().shape_count, count);
    engine.remove_subtree(control).unwrap();
    engine.remove_subtree(surface).unwrap();
    view.sync(&mut engine, 240.0, 180.0).unwrap();
    tree.update(Sources {
        bar: (&bar.engine, &bar.view),
        document: (&engine, &view),
        generation: 1,
        bar_focus: false,
        scale: 1.0,
    });
    assert!(view.pilot_drawings.is_empty());
    assert!(!tree.nodes.contains_key(&accessible));
    assert_eq!(view.ids.len(), 2);
    assert_eq!(view.input.focused, None);
}
#[test]
fn pilot_launch_requires_explicit_local_grant_and_rejects_remote_candidates() {
    use crate::reload_tests::DocumentFile;
    let doc = DocumentFile::new(
        &json!({"version":1,"title":"test","root":{"type":"text","text":"test"}}),
    );
    let grant = DocumentFile::new(
        &json!({"version":1,"mounts":[{"instance":"sample","parent":"slot","candidates":["https://example.com/guest.wasm"],"properties":{},"events":{}}]}),
    );
    let args = vec![
        "--component-pilot".into(),
        doc.0.as_os_str().to_owned(),
        grant.0.as_os_str().to_owned(),
    ];
    assert!(crate::pilot::launch(args).is_err());
    assert!(
        crate::pilot::launch(vec![
            "--component-pilot".into(),
            "https://example.com/app.json".into(),
            grant.0.as_os_str().to_owned()
        ])
        .is_err()
    );
    assert!(crate::pilot::launch(vec!["--component-pilot".into()]).is_err());
    assert!(crate::pilot::launch(Vec::new()).unwrap().1.is_none());
}
