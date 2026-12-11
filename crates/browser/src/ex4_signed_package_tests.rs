//! Signed drawing admission, immutable replacement and live-event preservation.
use super::*;
use crate::{
    ex2_signed_package_tests::{Signed, public_key, signer},
    ex2_tests::{activate, completion, open, preflight},
    ex4_package_tests::{display, source},
    reload_tests::DocumentFile,
};
use serde_json::json;
use std::sync::{Arc, mpsc};

fn bytes() -> Vec<u8> {
    wat::parse_str(source(&display())).unwrap()
}
fn package() -> Signed {
    Signed::from_component(&bytes(), "ex4", "json-browser:ex4/drawing@0.1.0")
}
fn configured() -> (App, DocumentFile, Signed, mpsc::Receiver<AppEvent>) {
    let package = package();
    let doc = DocumentFile::new(
        &serde_json::from_str(include_str!("../../../examples/task-status-ex4.json")).unwrap(),
    );
    let (_, grant) = ex2::launch(package.launch(&doc)).unwrap();
    let mut app = reload_tests::app(None);
    app.ex2 = grant;
    let (send, events) = mpsc::channel();
    let loader_send = send.clone();
    app.loader = Some(DocumentLoader::spawn(move |e| loader_send.send(e).is_ok()).unwrap());
    app.component_worker =
        Some(ex2_worker::ComponentWorker::spawn(move |e| send.send(e).is_ok()).unwrap());
    open(&mut app, &doc, &events);
    (app, doc, package, events)
}
fn pixels(app: &mut App) -> Vec<u8> {
    app.sync_views(360.0, 480.0).unwrap();
    app.view
        .reveal_control(app.engine.find("ex2/status/toggle").unwrap());
    render::CpuBackend::new()
        .render(&app.view, &app.engine, (360, 480), 1.0, None, None)
        .unwrap()
        .data()
        .iter()
        .flat_map(|p| [p.r, p.g, p.b, p.a])
        .collect()
}

#[test]
fn signed_ex4_launch_pins_drawing_mode_key_and_local_mappings() {
    let (app, doc, package, _events) = configured();
    let grant = app.ex2.as_ref().unwrap();
    assert!(grant.custom_drawing);
    assert!(grant.snapshot.as_ref().unwrap().drawing.is_some());
    assert_eq!(
        (&*grant.parent, &*grant.label, &*grant.completed),
        ("component-slot", "taskLabel", "taskDone")
    );
    assert!(
        matches!(&grant.location, ex2::ModuleLocation::SignedPackage { public_key: key, .. }
        if *key == local_package::public_key(&public_key()).unwrap())
    );
    for (index, value) in [
        (1, "https://example.com/app.json"),
        (2, "../module"),
        (3, "//server/package.json"),
        (4, "https://example.com/signature"),
        (5, "bad-key"),
        (6, ""),
        (7, ""),
        (8, ""),
    ] {
        let mut args = package.launch(&doc);
        args[index] = value.into();
        assert!(ex2::launch(args).is_err());
    }
    let error = ex2::launch(vec!["--ex4-signed-package".into()])
        .err()
        .unwrap()
        .to_string();
    assert!(error.contains("--ex4-signed-package"));
    assert_eq!(package_check::run(&package.checker()), Some(0));
}

#[test]
fn signed_ex4_authenticates_then_checks_both_contracts_and_bounded_descriptions() {
    let (app, _doc, package, _events) = configured();
    let grant = app.ex2.as_ref().unwrap();
    let trapped = source(&display()).replace(
        "(core module $m (memory",
        "(core module $m (func $s unreachable) (start $s) (memory",
    );
    for (case, expected) in [
        ("unsigned", "signature read failed"),
        ("wrong-key", "signature verification failed"),
        ("manifest", "signature verification failed"),
        ("component", "SHA256 mismatch"),
        ("interface", "Incompatible package interface"),
        ("composition", "composition@0.2.0"),
        ("drawing", "drawing@0.1.0"),
        ("signature", "() -> string"),
        ("imports", "imports are forbidden"),
        ("initialization", "unreachable"),
        ("limits", "drawing dimensions"),
        ("fuel", "fuel"),
    ] {
        package.write(&bytes(), "1.0.0", &signer(9));
        match case {
            "unsigned" => {
                package.write(&wat::parse_str(&trapped).unwrap(), "1.0.0", &signer(9));
                std::fs::remove_file(&package.signature).unwrap();
            }
            "wrong-key" => package.sign(&signer(10)),
            "manifest" => package.package.manifest.write("{modified"),
            "component" => std::fs::write(
                &package.package.component,
                wat::parse_str(&trapped).unwrap(),
            )
            .unwrap(),
            "interface" => {
                let mut meta = package.package.metadata(&bytes(), "1.0.0");
                meta["required_interface"] = json!("json-browser:ex2/composition@0.2.0");
                package.package.manifest.write(&meta.to_string());
                package.sign(&signer(9));
            }
            "limits" => {
                let mut invalid = display();
                invalid["width"] = json!(0);
                package.write(
                    &wat::parse_str(source(&invalid)).unwrap(),
                    "1.0.0",
                    &signer(9),
                );
            }
            _ => {
                let modified = match case {
                    "composition" => trapped.replace("composition@0.2.0", "composition@0.1.0"),
                    "drawing" => trapped.replace("drawing@0.1.0", "drawing@0.2.0"),
                    "signature" => trapped.replace(
                        "(func $drawing (result string) (canon lift (core func $draw-func) (memory $draw-memory)))",
                        "(func $drawing (result u32) (canon lift (core func $draw-func)))",
                    ),
                    "imports" => "(component (import \"host\" (func)))".into(),
                    "fuel" => source(&display()).replace(
                        "(func (export \"drawing\") (result i32) i32.const 0)",
                        "(func (export \"drawing\") (result i32) (loop br 0) i32.const 0)",
                    ),
                    _ => trapped.clone(),
                };
                package.write(&wat::parse_str(modified).unwrap(), "1.0.0", &signer(9));
            }
        }
        let error = ex2::preflight(&grant.source, grant.request())
            .err()
            .unwrap();
        assert!(error.contains(expected), "{case}: {error}");
        if matches!(case, "composition" | "drawing" | "signature") {
            assert!(
                !error.contains("unreachable"),
                "initialized before contract check"
            );
        }
        assert_eq!(package_check::run(&package.checker()), Some(1), "{case}");
    }
    package.write(&bytes(), "1.0.0", &signer(9));
    assert!(ex2::preflight(&grant.source, grant.request()).is_ok());
    assert_eq!(package_check::run(&package.checker()), Some(0));
}

#[test]
fn signed_ex4_replacement_rejection_repair_and_cleanup_preserve_host_lifetime() {
    let (mut app, doc, package, events) = configured();
    let first_paint = pixels(&mut app);
    let mut b = display();
    b["frames"][0]["commands"][0]["color"] = json!([40, 80, 180]);
    let b = wat::parse_str(source(&b)).unwrap();
    let old_instance = app.ex2.as_ref().unwrap().instance.clone().unwrap();
    app.engine
        .click(app.engine.find("ex2/status/toggle").unwrap())
        .unwrap();
    let old = app.engine.take_component_event().unwrap();
    app.reload().unwrap();
    let stale = preflight(&events);
    package.write(&b, "1.1.0", &signer(9));
    app.reload().unwrap();
    let checked = preflight(&events);
    assert!(!app.finish_component_preflight(stale));
    package
        .package
        .manifest
        .write("{changed after authentication");
    std::fs::write(&package.signature, [0; 64]).unwrap();
    std::fs::write(&package.package.component, b"changed after authentication").unwrap();
    assert!(app.finish_component_preflight(checked));
    assert_ne!(
        app.ex2.as_ref().unwrap().instance.as_ref(),
        Some(&old_instance)
    );
    assert!(
        app.engine
            .complete_component_event(&old.identity, Ok(true))
            .is_err()
    );
    assert_ne!(pixels(&mut app), first_paint);
    let module = app.ex2.as_ref().unwrap().snapshot.clone().unwrap();
    let drawing = app.view.drawing.as_ref().unwrap().1.clone();
    let instance = app.ex2.as_ref().unwrap().instance.clone().unwrap();
    let generation = app.document_generation;
    app.engine
        .write_state("taskLabel", json!("Keep my signed B edit"))
        .unwrap();
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    for case in [
        "unsigned",
        "wrong-key",
        "manifest",
        "component",
        "target",
        "frame",
    ] {
        package.write(&b, "1.1.0", &signer(9));
        match case {
            "unsigned" => std::fs::remove_file(&package.signature).unwrap(),
            "wrong-key" => package.sign(&signer(10)),
            "manifest" => package.package.manifest.write("{modified"),
            "component" => std::fs::write(&package.package.component, bytes()).unwrap(),
            _ => {
                let mut invalid = display();
                if case == "target" {
                    invalid["target"] = json!("missing");
                } else {
                    invalid["frames"][0]["name"] = json!("No initial frame");
                }
                package.write(
                    &wat::parse_str(source(&invalid)).unwrap(),
                    "1.1.0",
                    &signer(9),
                );
                // Shared preflight cannot validate a document-specific drawing attachment.
                assert_eq!(package_check::run(&package.checker()), Some(0));
            }
        }
        let paint = pixels(&mut app);
        app.engine
            .click(app.engine.find("ex2/status/toggle").unwrap())
            .unwrap();
        let pending = app.engine.take_component_event().unwrap();
        let work = format!("{:?}", app.engine.pending_work());
        app.reload().unwrap();
        assert!(
            !app.finish_component_preflight(preflight(&events)),
            "{case}"
        );
        assert_eq!(app.document_generation, generation);
        assert_eq!(app.ex2.as_ref().unwrap().instance.as_ref(), Some(&instance));
        assert!(Arc::ptr_eq(
            &module,
            app.ex2.as_ref().unwrap().snapshot.as_ref().unwrap()
        ));
        assert!(Arc::ptr_eq(&drawing, &app.view.drawing.as_ref().unwrap().1));
        assert_eq!(
            app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
            ids
        );
        assert_eq!(format!("{:?}", app.engine.pending_work()), work);
        assert_eq!(pixels(&mut app), paint);
        app.engine
            .complete_component_event(
                &pending.identity,
                Ok(module
                    .prepared
                    .request_completion(pending.completed)
                    .unwrap()),
            )
            .unwrap();
        activate(&mut app);
        assert!(app.finish_component(completion(&events)));
        assert_eq!(
            app.engine.state("taskLabel"),
            Some(&json!("Keep my signed B edit"))
        );
    }
    package.write(&bytes(), "1.0.0", &signer(9));
    app.reload().unwrap();
    assert!(app.finish_component_preflight(preflight(&events)));
    assert_eq!(package_check::run(&package.checker()), Some(0));
    let repaired = app.ex2.as_ref().unwrap().instance.clone().unwrap();
    app.engine.remove_component(&repaired).unwrap();
    app.handle_component();
    app.sync_views(360.0, 480.0).unwrap();
    assert!(app.view.drawing.is_none());
    assert!(app.ex2.as_ref().unwrap().instance.is_none());
    app.reload().unwrap();
    assert!(app.finish_component_preflight(preflight(&events)));
    assert!(app.view.drawing.is_some());
    app.reload().unwrap();
    let stale = preflight(&events);
    let away = DocumentFile::new(&serde_json::from_str(DEMO).unwrap());
    app.open_document(Some(Source::File(away.0.clone())), "away")
        .unwrap();
    assert!(app.ex2.is_none());
    assert!(app.view.drawing.is_none());
    assert!(!app.finish_component_preflight(stale));
    app.open_document(Some(Source::File(doc.0.clone())), "back")
        .unwrap();
    assert!(app.ex2.is_none());
    assert!(app.engine.find("ex2/status").is_none());
}
