//! Signed admission uses the same preparation for the CLI and transactional browser loader.
use super::*;
use crate::{
    ex1_tests::{component, component_source, document, open},
    reload_tests::DocumentFile,
};
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    sync::{Arc, mpsc},
    time::Duration,
};

fn signer(seed: u8) -> Ed25519KeyPair {
    // Deterministic disposable test keys only; production code never handles private keys.
    Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap()
}
fn key_hex(key: &Ed25519KeyPair) -> String {
    key.public_key()
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
struct Package {
    manifest: DocumentFile,
    component: PathBuf,
    signature: PathBuf,
}
impl Package {
    fn new() -> Self {
        let manifest = DocumentFile::new(&json!(null));
        let package = Self {
            component: manifest.0.with_extension("wasm"),
            signature: manifest.0.with_extension("sig"),
            manifest,
        };
        package.write(&component(""), "1.0.0", &signer(7));
        package
    }
    fn metadata(&self, bytes: &[u8], version: &str) -> Value {
        json!({"schema_version":1,"module":"task-summary","version":version,
            "required_interface":"json-browser:ex1/calculation@0.1.0",
            "component":self.component.file_name().unwrap().to_str().unwrap(),
            "component_sha256":format!("{:x}",Sha256::digest(bytes))})
    }
    fn sign_manifest(&self, text: &str, key: &Ed25519KeyPair) {
        self.manifest.write(text);
        std::fs::write(&self.signature, key.sign(text.as_bytes()).as_ref()).unwrap();
    }
    fn write(&self, bytes: &[u8], version: &str, key: &Ed25519KeyPair) {
        std::fs::write(&self.component, bytes).unwrap();
        self.sign_manifest(&self.metadata(bytes, version).to_string(), key);
    }
    fn key(&self) -> [u8; 32] {
        local_package::public_key(&key_hex(&signer(7))).unwrap()
    }
    fn prepare(&self) -> Result<json_browser_ex1_host::PreparedModule, String> {
        local_package::prepare_signed(
            &self.manifest.0,
            "task-summary",
            &self.signature,
            &self.key(),
        )
    }
    fn args(&self) -> Vec<OsString> {
        vec![
            "--check-signed-package".into(),
            "ex1".into(),
            "task-summary".into(),
            self.manifest.0.clone().into(),
            self.signature.clone().into(),
            key_hex(&signer(7)).into(),
        ]
    }
    fn reject(&self, expected: &str) {
        let message = self.prepare().err().expect("reject signed package");
        assert!(message.contains(expected), "{message}");
        assert_eq!(package_check::run(&self.args()), Some(1));
    }
}
impl Drop for Package {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.component);
        let _ = std::fs::remove_file(&self.signature);
    }
}
fn configured() -> (App, DocumentFile, Package, mpsc::Receiver<AppEvent>) {
    let doc = DocumentFile::new(&document());
    let package = Package::new();
    let (_, grant) = ex1::launch(vec![
        "--ex1-signed-package".into(),
        doc.0.clone().into(),
        "task-summary".into(),
        package.manifest.0.clone().into(),
        package.signature.clone().into(),
        key_hex(&signer(7)).into(),
    ])
    .unwrap();
    let mut app = reload_tests::app(None);
    app.ex1 = grant;
    let (sender, events) = mpsc::channel();
    let loader_sender = sender.clone();
    app.loader =
        Some(DocumentLoader::spawn(move |event| loader_sender.send(event).is_ok()).unwrap());
    app.calculation_worker = Some(
        ex1_worker::CalculationWorker::spawn(move |event| sender.send(event).is_ok()).unwrap(),
    );
    (app, doc, package, events)
}
fn preflight(events: &mpsc::Receiver<AppEvent>) -> ex1::PreflightEvent {
    match events.recv_timeout(Duration::from_secs(15)).unwrap() {
        AppEvent::Preflight(event) => *event,
        _ => panic!("expected preflight"),
    }
}
fn calculate(app: &mut App, events: &mpsc::Receiver<AppEvent>, expected: &str) {
    app.engine
        .click(app.engine.find("calculate").unwrap())
        .unwrap();
    app.handle_calculation();
    match events.recv_timeout(Duration::from_secs(15)).unwrap() {
        AppEvent::Calculation(event) => {
            assert!(app.finish_calculation(event));
        }
        _ => panic!("expected calculation"),
    }
    assert_eq!(app.engine.state("summary"), Some(&json!(expected)));
}

#[test]
fn signed_launch_and_checker_require_explicit_local_paths_module_and_pinned_key() {
    let good = [
        "--ex1-signed-package",
        "local.json",
        "task-summary",
        "package.json",
        "package.sig",
        &key_hex(&signer(7)),
    ];
    for (index, value) in [
        (1, "https://example.com/app.json"),
        (2, "../module"),
        (3, "//server/module.json"),
        (4, "https://example.com/package.sig"),
        (4, "//server/package.sig"),
        (5, ""),
        (5, "00"),
        (5, &"X".repeat(64)),
    ] {
        let mut bad = good;
        bad[index] = value;
        assert!(ex1::launch(bad.into_iter().map(OsString::from).collect()).is_err());
    }
    assert!(ex1::launch(vec!["--ex1-signed-package".into()]).is_err());
    let (_, grant) = ex1::launch(good.into_iter().map(OsString::from).collect()).unwrap();
    assert!(
        matches!(grant.unwrap().location, ex1::ModuleLocation::SignedPackage { public_key, manifest, signature } if public_key == Package::new().key() && manifest.is_absolute() && signature.is_absolute())
    );
    for key in [
        "a".repeat(63),
        "a".repeat(65),
        "A".repeat(64),
        "é".repeat(32),
    ] {
        assert!(local_package::public_key(&key).is_err());
    }
    let package = Package::new();
    for (index, value) in [
        (1, "ex3"),
        (2, "../module"),
        (3, "https://example.com/manifest"),
        (4, "https://example.com/signature"),
        (5, "invalid"),
    ] {
        let mut bad = package.args();
        bad[index] = value.into();
        assert_eq!(package_check::run(&bad), Some(2));
    }
}

#[test]
fn signature_authenticates_exact_manifest_and_digest_before_compatibility_checks() {
    let package = Package::new();
    assert_eq!(package.prepare().unwrap().run(2, 1).unwrap().value, "ok");
    assert_eq!(package_check::run(&package.args()), Some(0));
    for failure in [
        "missing",
        "empty",
        "oversized",
        "invalid",
        "wrong-key",
        "whitespace",
        "component",
        "digest",
        "module",
        "interface",
        "malformed",
        "contract",
    ] {
        package.write(&component(""), "1.0.0", &signer(7));
        let expected = match failure {
            "missing" => {
                std::fs::remove_file(&package.signature).unwrap();
                "signature read failed"
            }
            "empty" => {
                std::fs::write(&package.signature, []).unwrap();
                "exactly 64"
            }
            "oversized" => {
                std::fs::write(&package.signature, vec![0; 1024 * 1024]).unwrap();
                "exactly 64"
            }
            "invalid" => {
                std::fs::write(&package.signature, [0; 64]).unwrap();
                "signature verification failed"
            }
            "wrong-key" => {
                package.write(&component(""), "1.0.0", &signer(8));
                "signature verification failed"
            }
            "whitespace" => {
                package
                    .manifest
                    .write(&(std::fs::read_to_string(&package.manifest.0).unwrap() + "\n"));
                "signature verification failed"
            }
            "component" => {
                std::fs::write(&package.component, wat::parse_str("(component)").unwrap()).unwrap();
                "SHA256 mismatch"
            }
            "digest" => {
                let bytes = wat::parse_str("(component)").unwrap();
                std::fs::write(&package.component, &bytes).unwrap();
                package
                    .manifest
                    .write(&package.metadata(&bytes, "1.0.0").to_string());
                "signature verification failed"
            }
            "module" | "interface" => {
                let mut bad = package.metadata(&component(""), "1.0.0");
                bad[if failure == "module" {
                    "module"
                } else {
                    "required_interface"
                }] = json!("other");
                package.sign_manifest(&bad.to_string(), &signer(7));
                if failure == "module" {
                    "local authorization"
                } else {
                    "Incompatible package interface"
                }
            }
            "malformed" => {
                package.sign_manifest("{", &signer(7));
                "Invalid package manifest"
            }
            _ => {
                package.write(&wat::parse_str("(component)").unwrap(), "1.0.0", &signer(7));
                "compatibility preflight"
            }
        };
        package.reject(expected);
    }
    // Authentication does not initialize the guest or turn imports into authority.
    package.write(&component("unreachable"), "1.0.0", &signer(7));
    assert_eq!(package_check::run(&package.args()), Some(0));
    assert!(package.prepare().unwrap().run(2, 1).is_err());
    package.write(
        &wat::parse_str("(component (import \"host\" (func)))").unwrap(),
        "1.0.0",
        &signer(7),
    );
    package.reject("imports");
    package.write(&component(""), "1.0.0", &signer(7));
    assert_eq!(package_check::run(&package.args()), Some(0));
}

#[test]
fn signed_replacement_uses_immutable_authenticated_snapshot_and_revokes_on_navigation() {
    let (mut app, doc, package, events) = configured();
    open(&mut app, &doc, &events);
    calculate(&mut app, &events, "ok");
    let generation = app.document_generation;
    let first = app.ex1.as_ref().unwrap().snapshot.clone().unwrap();
    app.engine
        .click(app.engine.find("calculate").unwrap())
        .unwrap();
    let old = app.engine.take_calculation_request().unwrap();
    let bytes_b =
        wat::parse_str(component_source("", "i32.const 0").replace("\"ok\"", "\"B!\"")).unwrap();
    package.write(&bytes_b, "1.1.0", &signer(7));
    app.reload().unwrap();
    let checked = preflight(&events);
    package.manifest.write("{changed after preflight");
    std::fs::write(&package.signature, [0; 64]).unwrap();
    std::fs::write(&package.component, b"changed after preflight").unwrap();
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
    calculate(&mut app, &events, "B!");
    package.write(&component(""), "1.0.0", &signer(7));
    open(&mut app, &doc, &events);
    calculate(&mut app, &events, "ok"); // Explicit compatible older release remains allowed.
    app.reload().unwrap();
    let obsolete = preflight(&events);
    app.open_document(
        Some(Source::File(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/hello.json"),
        )),
        "away",
    )
    .unwrap();
    assert!(app.ex1.is_none());
    assert!(!app.finish_preflight(obsolete));
    assert!(app.history_step(true).is_err());
    assert!(app.ex1.is_none());
}

#[test]
fn signed_rejections_preserve_edits_nodes_authority_pending_work_and_execution() {
    let (mut app, doc, package, events) = configured();
    open(&mut app, &doc, &events);
    let generation = app.document_generation;
    let snapshot = app.ex1.as_ref().unwrap().snapshot.clone().unwrap();
    app.engine
        .write_state("edit", json!("unsaved user edit"))
        .unwrap();
    let nodes: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    for failure in ["missing", "wrong-key", "manifest", "component"] {
        package.write(&component(""), "1.0.0", &signer(7));
        match failure {
            "missing" => std::fs::remove_file(&package.signature).unwrap(),
            "wrong-key" => package.write(&component(""), "1.0.0", &signer(8)),
            "manifest" => package.manifest.write("{broken"),
            _ => {
                std::fs::write(&package.component, wat::parse_str("(component)").unwrap()).unwrap()
            }
        }
        app.engine
            .click(app.engine.find("calculate").unwrap())
            .unwrap();
        let request = app.engine.take_calculation_request().unwrap();
        let work = format!("{:?}", app.engine.pending_work());
        app.reload().unwrap();
        assert!(!app.finish_preflight(preflight(&events)));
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
        assert!(
            matches!(app.ex1.as_ref().unwrap().location,ex1::ModuleLocation::SignedPackage { public_key,.. } if public_key==package.key())
        );
        app.engine
            .complete_calculation(&request.identity, Ok("pending result survived".into()))
            .unwrap();
        assert_eq!(app.engine.state("edit"), Some(&json!("unsaved user edit")));
        calculate(&mut app, &events, "ok");
    }
}
