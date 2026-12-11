use super::*;
use crate::{
    ex1_tests::{component, component_source, document},
    reload_tests::DocumentFile,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    sync::{Arc, mpsc},
    time::Duration,
};

struct Package {
    manifest: DocumentFile,
    component: PathBuf,
}
impl Package {
    fn new() -> Self {
        let manifest = DocumentFile::new(&json!(null));
        let component = manifest.0.with_extension("wasm");
        let package = Self {
            manifest,
            component,
        };
        package.write(&crate::ex1_tests::component(""), "1.0.0");
        package
    }
    fn metadata(&self, bytes: &[u8], version: &str) -> Value {
        json!({
            "schema_version": 1,
            "module": "task-summary",
            "version": version,
            "required_interface": "json-browser:ex1/calculation@0.1.0",
            "component": self.component.file_name().unwrap().to_str().unwrap(),
            "component_sha256": format!("{:x}", Sha256::digest(bytes))
        })
    }
    fn write(&self, bytes: &[u8], version: &str) {
        std::fs::write(&self.component, bytes).unwrap();
        self.manifest
            .write(&self.metadata(bytes, version).to_string());
    }
    fn prepare(&self) -> Result<json_browser_ex1_host::PreparedModule, String> {
        local_package::prepare(&self.manifest.0, "task-summary")
    }
}
impl Drop for Package {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.component);
    }
}

fn configured() -> (App, DocumentFile, Package, mpsc::Receiver<AppEvent>) {
    let doc = DocumentFile::new(&document());
    let package = Package::new();
    let (_, grant) = ex1::launch(vec![
        "--ex1-package".into(),
        doc.0.clone().into_os_string(),
        "task-summary".into(),
        package.manifest.0.clone().into_os_string(),
    ])
    .unwrap();
    let mut app = reload_tests::app(None);
    app.ex1 = grant;
    let (sender, receiver) = mpsc::channel();
    let loader_sender = sender.clone();
    app.loader =
        Some(DocumentLoader::spawn(move |event| loader_sender.send(event).is_ok()).unwrap());
    app.calculation_worker = Some(
        ex1_worker::CalculationWorker::spawn(move |event| sender.send(event).is_ok()).unwrap(),
    );
    (app, doc, package, receiver)
}

fn preflight(receiver: &mpsc::Receiver<AppEvent>) -> ex1::PreflightEvent {
    match receiver.recv_timeout(Duration::from_secs(15)).unwrap() {
        AppEvent::Preflight(event) => *event,
        _ => panic!("expected preflight"),
    }
}
fn calculate(app: &mut App, receiver: &mpsc::Receiver<AppEvent>, expected: &str) {
    app.engine
        .click(app.engine.find("calculate").unwrap())
        .unwrap();
    app.handle_calculation();
    match receiver.recv_timeout(Duration::from_secs(15)).unwrap() {
        AppEvent::Calculation(event) => {
            assert!(app.finish_calculation(event));
        }
        _ => panic!("expected calculation"),
    }
    assert_eq!(app.engine.state("summary"), Some(&json!(expected)));
}

#[test]
fn package_launch_retains_explicit_local_authority() {
    for items in [
        vec!["--ex1-package"],
        vec![
            "--ex1-package",
            "https://example.com/app.json",
            "task-summary",
            "package.json",
        ],
        vec!["--ex1-package", "app.json", "../module", "package.json"],
        vec![
            "--ex1-package",
            "app.json",
            "task-summary",
            "https://example.com/package.json",
        ],
        vec![
            "--ex1-package",
            "app.json",
            "task-summary",
            "//server/package.json",
        ],
    ] {
        assert!(ex1::launch(items.into_iter().map(OsString::from).collect()).is_err());
    }
}

#[test]
fn strict_bounded_manifest_rejects_invalid_metadata_and_paths() {
    let package = Package::new();
    let good = package.metadata(&component(""), "1.0.0");
    for (field, value, expected) in [
        ("schema_version", json!(2), "schema_version"),
        ("module", json!("another-module"), "authorization"),
        ("version", json!("1.0"), "version"),
        ("version", json!("01.0.0"), "version"),
        ("version", json!("1.0.0-preview"), "version"),
        ("version", json!("1.0.-1"), "version"),
        (
            "required_interface",
            json!("json-browser:ex1/calculation@0.2.0"),
            "interface",
        ),
        ("component", json!("../guest.wasm"), "filename"),
        ("component", json!("C:\\guest.wasm"), "filename"),
        ("component", json!("//server/guest.wasm"), "filename"),
        (
            "component",
            json!("https://example.com/guest.wasm"),
            "filename",
        ),
        ("component", json!("guest.wasm:stream.wasm"), "filename"),
        (
            "component_sha256",
            json!("ABCDEF".repeat(11)),
            "hexadecimal",
        ),
        ("extra", json!(true), "unknown field"),
    ] {
        let mut bad = good.clone();
        bad[field] = value;
        package.manifest.write(&bad.to_string());
        let error = package.prepare().err().expect("must reject");
        assert!(error.contains(expected), "{field}: {error}");
    }
    for text in [
        "{broken".into(),
        " ".repeat(16 * 1024 + 1),
        {
            let mut missing = good.clone();
            missing.as_object_mut().unwrap().remove("component_sha256");
            missing.to_string()
        },
        good.to_string().replacen(
            "\"schema_version\":1",
            "\"schema_version\":1,\"schema_version\":1",
            1,
        ),
    ] {
        package.manifest.write(&text);
        assert!(package.prepare().is_err());
    }
}

#[test]
fn matching_hash_does_not_bypass_actual_contract_or_component_limits() {
    let package = Package::new();
    for bytes in [
        wat::parse_str("(component)").unwrap(),
        wat::parse_str("(component (import \"host\" (func)))").unwrap(),
        wat::parse_str(component_source("unreachable", "i32.const 0").replace("@0.1.0", "@0.2.0"))
            .unwrap(),
        b"not binary Wasm".to_vec(),
        vec![0; json_browser_ex1_host::MAX_COMPONENT_BYTES + 1],
    ] {
        package.write(&bytes, "1.0.0");
        assert!(package.prepare().is_err());
    }
    // Valid contract preflight must never execute a start function.
    package.write(&component("unreachable"), "1.0.0");
    let prepared = package.prepare().unwrap();
    assert!(prepared.run(2, 1).is_err());
    // Fuel limits still include initialization, with recovery on another package.
    package.write(&component("(loop br 0)"), "1.0.0");
    let error = package.prepare().unwrap().run(2, 1).err().unwrap();
    assert!(format!("{error:#}").contains("fuel"));
    package.write(&component(""), "1.0.0");
    assert_eq!(package.prepare().unwrap().run(2, 1).unwrap().value, "ok");
}

#[test]
fn compatible_packages_replace_on_one_app_and_compile_only_the_hashed_snapshot() {
    let (mut app, doc, package, receiver) = configured();
    ex1_tests::open(&mut app, &doc, &receiver);
    calculate(&mut app, &receiver, "ok");
    let first = app.ex1.as_ref().unwrap().snapshot.clone().unwrap();
    let generation = app.document_generation;
    app.engine
        .click(app.engine.find("calculate").unwrap())
        .unwrap();
    let old = app.engine.take_calculation_request().unwrap();
    let bytes_b =
        wat::parse_str(component_source("", "i32.const 0").replace("\"ok\"", "\"B!\"")).unwrap();
    package.write(&bytes_b, "1.1.0");
    app.reload().unwrap();
    let checked = preflight(&receiver);
    // Change the file after hashing/preflight: commit/run must use checked B bytes.
    std::fs::write(&package.component, b"modified after preflight").unwrap();
    assert!(app.finish_preflight(checked));
    assert_eq!(app.document_generation, generation + 1);
    assert!(!Arc::ptr_eq(
        &first,
        app.ex1.as_ref().unwrap().snapshot.as_ref().unwrap()
    ));
    assert!(
        app.engine
            .complete_calculation(&old.identity, Ok("stale".into()))
            .is_err()
    );
    calculate(&mut app, &receiver, "B!");
    // A failed next reload keeps the committed B module usable.
    app.reload().unwrap();
    assert!(!app.finish_preflight(preflight(&receiver)));
    app.engine.write_state("summary", json!("changed")).unwrap();
    calculate(&mut app, &receiver, "B!");
}

#[test]
fn rejected_packages_preserve_live_nodes_edits_grant_and_valid_pending_calculation() {
    let (mut app, doc, package, receiver) = configured();
    ex1_tests::open(&mut app, &doc, &receiver);
    let generation = app.document_generation;
    let snapshot = app.ex1.as_ref().unwrap().snapshot.clone().unwrap();
    app.engine
        .write_state("edit", json!("unsaved user edit"))
        .unwrap();
    let nodes: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    for failure in ["interface", "bytes", "contract", "manifest"] {
        package.write(&component(""), "1.0.0");
        match failure {
            "interface" => {
                let mut bad = package.metadata(&component(""), "1.0.0");
                bad["required_interface"] = json!("json-browser:ex1/calculation@9.0.0");
                package.manifest.write(&bad.to_string());
            }
            "bytes" => {
                std::fs::write(&package.component, wat::parse_str("(component)").unwrap()).unwrap();
            }
            "contract" => package.write(&wat::parse_str("(component)").unwrap(), "1.0.0"),
            _ => package.manifest.write("{broken"),
        }
        app.engine
            .click(app.engine.find("calculate").unwrap())
            .unwrap();
        let request = app.engine.take_calculation_request().unwrap();
        let work = format!("{:?}", app.engine.pending_work());
        app.reload().unwrap();
        let rejected = preflight(&receiver);
        let error = rejected.result.as_ref().err().unwrap();
        if failure == "bytes" {
            assert!(error.contains("SHA256 mismatch"), "{error}");
        }
        assert!(!app.finish_preflight(rejected));
        assert!(
            app.load_status
                .as_ref()
                .is_some_and(|status| status.contains("failed"))
        );
        assert_eq!(app.document_generation, generation);
        assert_eq!(
            app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
            nodes
        );
        assert_eq!(format!("{:?}", app.engine.pending_work()), work);
        assert!(Arc::ptr_eq(
            &snapshot,
            app.ex1.as_ref().unwrap().snapshot.as_ref().unwrap()
        ));
        app.engine
            .complete_calculation(&request.identity, Ok("still valid".into()))
            .unwrap();
        assert_eq!(app.engine.state("edit"), Some(&json!("unsaved user edit")));
    }
}
