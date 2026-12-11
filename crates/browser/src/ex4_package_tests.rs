//! Packaged drawing contracts and atomic replacement through the real loader.
use super::*;
use crate::{
    ex2_package_tests::{Package, configure},
    ex2_tests::{activate, completion, preflight},
    reload_tests::DocumentFile,
};
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    sync::{Arc, mpsc},
};

pub(super) fn display() -> Value {
    json!({"target":"toggle","width":180,"height":140,"frames":[
        {"name":"Complete task","commands":[{"op":"rect","bounds":[-100,-100,500,500],"color":[180,40,20]}]},
        {"name":"Reopen task","commands":[{"op":"rect","bounds":[-100,-100,500,500],"color":[20,160,40]}]}
    ]})
}
pub(super) fn source(drawing: &Value) -> String {
    let composition = ex2_tests::component_source("local.get 0 i32.eqz", ex2_tests::DESCRIPTION);
    let text = drawing.to_string();
    let encode = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|byte| format!("\\{byte:02x}"))
            .collect::<String>()
    };
    let header = encode(&[16_u32.to_le_bytes(), (text.len() as u32).to_le_bytes()].concat());
    let payload = encode(text.as_bytes());
    format!(
        r#"{}
        (core module $draw
            (memory (export "memory") 1)
            (data (i32.const 0) "{header}") (data (i32.const 16) "{payload}")
            (func (export "drawing") (result i32) i32.const 0))
        (core instance $draw-i (instantiate $draw))
        (alias core export $draw-i "memory" (core memory $draw-memory))
        (alias core export $draw-i "drawing" (core func $draw-func))
        (func $drawing (result string) (canon lift (core func $draw-func) (memory $draw-memory)))
        (instance $drawing-interface (export "describe" (func $drawing)))
        (export "json-browser:ex4/drawing@0.1.0" (instance $drawing-interface)))"#,
        composition.strip_suffix(')').unwrap()
    )
}
fn bytes(drawing: &Value) -> Vec<u8> {
    wat::parse_str(source(drawing)).unwrap()
}
pub(super) fn configured() -> (App, DocumentFile, Package, mpsc::Receiver<AppEvent>) {
    configure(
        Package::from_component(&bytes(&display()), "json-browser:ex4/drawing@0.1.0"),
        "--ex4-package",
        serde_json::from_str(include_str!("../../../examples/task-status-ex4.json")).unwrap(),
    )
}
fn pixels(app: &App) -> Vec<[u8; 4]> {
    render::CpuBackend::new()
        .render(&app.view, &app.engine, (360, 480), 1.0, None, None)
        .unwrap()
        .data()
        .iter()
        .map(|p| [p.r, p.g, p.b, p.a])
        .collect()
}

#[test]
fn drawing_package_launch_keeps_explicit_local_authority_and_binding_selection() {
    let args = [
        "--ex4-package",
        "local.json",
        "task-status",
        "module.json",
        "slot",
        "label",
        "done",
    ];
    for (index, value) in [
        (1, "https://example.com/app.json"),
        (1, "//server/app.json"),
        (2, "../module"),
        (3, "https://example.com/module.json"),
        (3, "//server/module.json"),
        (4, ""),
    ] {
        let mut bad = args;
        bad[index] = value;
        assert!(ex2::launch(bad.into_iter().map(OsString::from).collect()).is_err());
    }
    assert!(ex2::launch(vec!["--ex4-package".into()]).is_err());
    let (_, grant) = ex2::launch(args.into_iter().map(OsString::from).collect()).unwrap();
    let grant = grant.unwrap();
    assert!(grant.custom_drawing);
    assert_eq!(
        (&*grant.parent, &*grant.label, &*grant.completed),
        ("slot", "label", "done")
    );
    assert!(
        matches!(grant.location,ex2::ModuleLocation::Package{module,..} if module == "task-status")
    );
}

#[test]
fn both_actual_contracts_are_checked_before_any_guest_initialization() {
    let (app, _doc, package, _events) = configured();
    let grant = app.ex2.as_ref().unwrap();
    let trapped = source(&display()).replace(
        "(core module $m (memory",
        "(core module $m (func $start unreachable) (start $start) (memory",
    );
    for (source, expected) in [
        (trapped.replace("json-browser:ex2/composition@0.2.0", "json-browser:ex2/composition@0.1.0"), "composition@0.2.0"),
        (trapped.replace("json-browser:ex4/drawing@0.1.0", "json-browser:ex4/drawing@0.2.0"), "drawing@0.1.0"),
        (trapped.replace("(func $drawing (result string) (canon lift (core func $draw-func) (memory $draw-memory)))", "(func $drawing (result u32) (canon lift (core func $draw-func)))"), "() -> string"),
    ] {
        package.write(&wat::parse_str(source).unwrap(),"1.0.0");
        let error = ex2::preflight(&grant.source,grant.request()).err().expect("must reject contract");
        assert!(error.contains(expected),"{error}");
        assert!(!error.contains("unreachable"),"initialized a rejected guest: {error}");
    }
}

#[test]
fn packaged_drawing_replacement_uses_checked_bytes_rejects_stale_work_and_revokes_on_navigation() {
    let (mut app, doc, package, events) = configured();
    app.sync_views(360.0, 480.0).unwrap();
    app.view
        .reveal_control(app.engine.find("ex2/status/toggle").unwrap());
    let before = pixels(&app);
    let old_module = app.ex2.as_ref().unwrap().snapshot.clone().unwrap();
    let old_drawing = app.view.drawing.as_ref().unwrap().1.clone();
    app.engine
        .click(app.engine.find("ex2/status/toggle").unwrap())
        .unwrap();
    let old_event = app.engine.take_component_event().unwrap();
    let mut replacement = display();
    replacement["frames"][0]["commands"][0]["color"] = json!([40, 80, 180]);
    let replacement = bytes(&replacement);
    package.write(&replacement, "1.1.0");
    app.reload().unwrap();
    let checked = preflight(&events);
    std::fs::write(&package.component, b"changed after verification").unwrap();
    assert!(app.finish_component_preflight(checked));
    assert!(!Arc::ptr_eq(
        &old_module,
        app.ex2.as_ref().unwrap().snapshot.as_ref().unwrap()
    ));
    assert!(!Arc::ptr_eq(
        &old_drawing,
        &app.view.drawing.as_ref().unwrap().1
    ));
    assert!(
        app.engine
            .complete_component_event(&old_event.identity, Ok(true))
            .is_err()
    );
    app.sync_views(360.0, 480.0).unwrap();
    app.view
        .reveal_control(app.engine.find("ex2/status/toggle").unwrap());
    assert_ne!(pixels(&app), before);
    activate(&mut app);
    assert!(app.finish_component(completion(&events)));
    assert_eq!(app.engine.state("taskDone"), Some(&json!(true)));
    package.write(&replacement, "1.1.0");
    app.reload().unwrap();
    let stale = preflight(&events);
    app.reload().unwrap();
    assert!(!app.finish_component_preflight(stale));
    assert!(app.finish_component_preflight(preflight(&events)));
    app.reload().unwrap();
    let navigated = preflight(&events);
    let other = DocumentFile::new(&serde_json::from_str(DEMO).unwrap());
    app.open_document(Some(Source::File(other.0.clone())), "away")
        .unwrap();
    assert!(app.ex2.is_none());
    assert!(app.view.drawing.is_none());
    assert!(!app.finish_component_preflight(navigated));
    app.open_document(Some(Source::File(doc.0.clone())), "back")
        .unwrap();
    assert!(app.view.drawing.is_none());
    assert!(app.engine.find("ex2/status").is_none());
}

#[test]
fn rejected_packages_preserve_paint_mount_edits_and_valid_pending_events() {
    let (mut app, _doc, package, events) = configured();
    app.engine
        .write_state("taskLabel", json!("Keep this edited label"))
        .unwrap();
    let instance = app.ex2.as_ref().unwrap().instance.clone().unwrap();
    let module = app.ex2.as_ref().unwrap().snapshot.clone().unwrap();
    let drawing = app.view.drawing.as_ref().unwrap().1.clone();
    let generation = app.document_generation;
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    let good = bytes(&display());
    for failure in ["interface", "digest", "drawing", "target", "frame", "fuel"] {
        package.write(&good, "1.0.0");
        match failure {
            "interface" => {
                let mut meta = package.metadata(&good, "1.0.0");
                meta["required_interface"] = json!("json-browser:ex2/composition@0.2.0");
                package.manifest.write(&meta.to_string());
            }
            "digest" => {
                let mut changed = display();
                changed["width"] = json!(200);
                std::fs::write(&package.component, bytes(&changed)).unwrap();
            }
            "fuel" => {
                let looping = source(&display()).replace(
                    "(func (export \"drawing\") (result i32) i32.const 0)",
                    "(func (export \"drawing\") (result i32) (loop br 0) i32.const 0)",
                );
                package.write(&wat::parse_str(looping).unwrap(), "1.0.0");
            }
            _ => {
                let mut invalid = display();
                match failure {
                    "drawing" => invalid["width"] = json!(0),
                    "target" => invalid["target"] = json!("missing"),
                    _ => invalid["frames"][0]["name"] = json!("No initial frame"),
                }
                package.write(&bytes(&invalid), "1.0.0");
            }
        }
        app.sync_views(360.0, 480.0).unwrap();
        app.view
            .reveal_control(app.engine.find("ex2/status/toggle").unwrap());
        let paint = pixels(&app);
        app.engine
            .click(app.engine.find("ex2/status/toggle").unwrap())
            .unwrap();
        let request = app.engine.take_component_event().unwrap();
        let work = format!("{:?}", app.engine.pending_work());
        app.reload().unwrap();
        let rejected = preflight(&events);
        if failure == "digest" {
            assert!(
                rejected
                    .result
                    .as_ref()
                    .err()
                    .unwrap()
                    .contains("SHA256 mismatch")
            );
        }
        if failure == "fuel" {
            assert!(rejected.result.as_ref().err().unwrap().contains("fuel"));
        }
        assert!(!app.finish_component_preflight(rejected), "{failure}");
        assert_eq!(app.document_generation, generation);
        assert_eq!(
            app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
            ids
        );
        assert_eq!(app.ex2.as_ref().unwrap().instance.as_ref(), Some(&instance));
        assert!(Arc::ptr_eq(
            &module,
            app.ex2.as_ref().unwrap().snapshot.as_ref().unwrap()
        ));
        assert!(Arc::ptr_eq(&drawing, &app.view.drawing.as_ref().unwrap().1));
        assert_eq!(
            app.engine.state("taskLabel"),
            Some(&json!("Keep this edited label"))
        );
        assert_eq!(format!("{:?}", app.engine.pending_work()), work);
        assert_eq!(pixels(&app), paint);
        let result = module
            .prepared
            .request_completion(request.completed)
            .unwrap();
        app.engine
            .complete_component_event(&request.identity, Ok(result))
            .unwrap();
    }
}
