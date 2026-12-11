//! Authenticated EX2 admission before guest code, transactional replacement and lifecycle.
use super::*;
use crate::{
    ex2_package_tests::Package,
    ex2_tests::{DESCRIPTION, activate, completion, component_source, document, open, preflight},
    reload_tests::DocumentFile,
};
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::json;
use std::{
    ffi::OsString,
    sync::{Arc, mpsc},
};

pub(super) fn signer(seed: u8) -> Ed25519KeyPair {
    Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap() // Disposable deterministic test keys only.
}
pub(super) fn public_key() -> String {
    signer(9)
        .public_key()
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn bytes(description: &str) -> Vec<u8> {
    wat::parse_str(component_source("local.get 0 i32.eqz", description)).unwrap()
}
pub(super) struct Signed {
    pub(super) package: Package,
    pub(super) signature: PathBuf,
    mode: &'static str,
}
impl Signed {
    fn new() -> Self {
        Self::from_component(
            &bytes(DESCRIPTION),
            "ex2",
            "json-browser:ex2/composition@0.2.0",
        )
    }
    pub(super) fn from_component(bytes: &[u8], mode: &'static str, interface: &str) -> Self {
        let package = Package::from_component(bytes, interface);
        let result = Self {
            signature: package.manifest.0.with_extension("sig"),
            package,
            mode,
        };
        result.sign(&signer(9));
        result
    }
    pub(super) fn sign(&self, key: &Ed25519KeyPair) {
        let manifest = std::fs::read(&self.package.manifest.0).unwrap();
        std::fs::write(&self.signature, key.sign(&manifest).as_ref()).unwrap();
    }
    pub(super) fn write(&self, bytes: &[u8], version: &str, key: &Ed25519KeyPair) {
        self.package.write(bytes, version);
        self.sign(key);
    }
    pub(super) fn checker(&self) -> Vec<OsString> {
        vec![
            "--check-signed-package".into(),
            self.mode.into(),
            "task-status".into(),
            self.package.manifest.0.clone().into(),
            self.signature.clone().into(),
            public_key().into(),
        ]
    }
    pub(super) fn launch(&self, doc: &DocumentFile) -> Vec<OsString> {
        vec![
            format!("--{}-signed-package", self.mode).into(),
            doc.0.clone().into(),
            "task-status".into(),
            self.package.manifest.0.clone().into(),
            self.signature.clone().into(),
            public_key().into(),
            "component-slot".into(),
            "taskLabel".into(),
            "taskDone".into(),
        ]
    }
}
impl Drop for Signed {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.signature);
    }
}
fn configured() -> (App, DocumentFile, Signed, mpsc::Receiver<AppEvent>) {
    let package = Signed::new();
    let doc = DocumentFile::new(&document());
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

#[test]
fn signed_ex2_launch_pins_host_key_local_identity_and_property_mappings() {
    let package = Signed::new();
    let doc = DocumentFile::new(&document());
    let args = package.launch(&doc);
    for (index, value) in [
        (1, "https://example.com/app.json"),
        (2, "../module"),
        (3, "//server/package.json"),
        (4, "https://example.com/signature"),
        (4, "//server/signature"),
        (5, "bad-key"),
        (6, ""),
        (7, ""),
        (8, ""),
    ] {
        let mut bad = args.clone();
        bad[index] = value.into();
        assert!(ex2::launch(bad).is_err());
    }
    assert!(ex2::launch(vec!["--ex2-signed-package".into()]).is_err());
    let (_, grant) = ex2::launch(args).unwrap();
    let grant = grant.unwrap();
    assert_eq!(
        (&*grant.parent, &*grant.label, &*grant.completed),
        ("component-slot", "taskLabel", "taskDone")
    );
    assert!(
        matches!(grant.location,ex2::ModuleLocation::SignedPackage { manifest, signature, module, public_key:key } if manifest.is_absolute() && signature.is_absolute() && module=="task-status" && key==local_package::public_key(&public_key()).unwrap())
    );
    assert_eq!(package_check::run(&package.checker()), Some(0));
    let mut bad = package.checker();
    bad[1] = "ex3".into();
    assert_eq!(package_check::run(&bad), Some(2));
}

#[test]
fn signed_ex2_authentication_precedes_actual_contract_initialization_and_description() {
    let (app, _doc, package, _events) = configured();
    let grant = app.ex2.as_ref().unwrap();
    let good = bytes(DESCRIPTION);
    let trapped = component_source("local.get 0 i32.eqz", DESCRIPTION).replace(
        "(core module $m (memory",
        "(core module $m (func $s unreachable) (start $s) (memory",
    );
    for (failure, expected) in [
        ("unsigned", "signature read failed"),
        ("wrong-signer", "signature verification failed"),
        ("manifest", "signature verification failed"),
        ("component", "SHA256 mismatch"),
        ("digest", "signature verification failed"),
        ("interface", "Incompatible package interface"),
        ("contract", "composition@0.2.0"),
        ("initialization", "unreachable"),
        ("description", "description JSON"),
        ("fuel", "fuel"),
        ("imports", "imports are forbidden"),
    ] {
        package.write(&good, "1.0.0", &signer(9));
        match failure {
            "unsigned" => {
                package.write(&wat::parse_str(&trapped).unwrap(), "1.0.0", &signer(9));
                std::fs::remove_file(&package.signature).unwrap();
            }
            "wrong-signer" => package.sign(&signer(10)),
            "manifest" => package
                .package
                .manifest
                .write(&(std::fs::read_to_string(&package.package.manifest.0).unwrap() + "\n")),
            "component" => std::fs::write(
                &package.package.component,
                bytes(&DESCRIPTION.replace("Done", "Changed")),
            )
            .unwrap(),
            "digest" => package
                .package
                .write(&bytes(&DESCRIPTION.replace("Done", "Changed")), "1.0.0"),
            "interface" => {
                let mut metadata = package.package.metadata(&good, "1.0.0");
                metadata["required_interface"] = json!("json-browser:ex2/composition@0.1.0");
                package.package.manifest.write(&metadata.to_string());
                package.sign(&signer(9));
            }
            "contract" => package.write(
                &wat::parse_str(trapped.replace("composition@0.2.0", "composition@0.1.0")).unwrap(),
                "1.0.0",
                &signer(9),
            ),
            "initialization" => {
                package.write(&wat::parse_str(&trapped).unwrap(), "1.0.0", &signer(9))
            }
            "description" => package.write(&bytes("invalid JSON"), "1.0.0", &signer(9)),
            "fuel" => {
                let source = component_source("local.get 0 i32.eqz", DESCRIPTION).replace(
                    "(export \"describe\") (result i32) i32.const 0",
                    "(export \"describe\") (result i32) (loop br 0) i32.const 0",
                );
                package.write(&wat::parse_str(source).unwrap(), "1.0.0", &signer(9));
            }
            _ => package.write(
                &wat::parse_str("(component (import \"host\" (func)))").unwrap(),
                "1.0.0",
                &signer(9),
            ),
        }
        let error = ex2::preflight(&grant.source, grant.request())
            .err()
            .expect("reject signed admission");
        assert!(error.contains(expected), "{failure}: {error}");
        assert_eq!(package_check::run(&package.checker()), Some(1));
    }
    package.write(&good, "1.0.0", &signer(9));
    assert!(ex2::preflight(&grant.source, grant.request()).is_ok());
    assert_eq!(package_check::run(&package.checker()), Some(0));
}

#[test]
fn signed_ex2_replaces_authenticated_snapshots_and_preserves_live_state_on_rejection() {
    let (mut app, _doc, package, events) = configured();
    app.engine
        .write_state("taskLabel", json!("Edited A"))
        .unwrap();
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    activate(&mut app);
    assert!(app.finish_component(completion(&events)));
    assert_eq!(
        app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        ids
    );
    app.engine
        .click(app.engine.find("ex2/status/toggle").unwrap())
        .unwrap();
    let old = app.engine.take_component_event().unwrap();
    let first = app.ex2.as_ref().unwrap().snapshot.clone().unwrap();
    app.reload().unwrap();
    let obsolete = preflight(&events);
    let b = bytes(&DESCRIPTION.replace("\"Done\"", "\"Signed B\""));
    package.write(&b, "1.1.0", &signer(9));
    app.reload().unwrap();
    let checked = preflight(&events);
    assert!(!app.finish_component_preflight(obsolete));
    package
        .package
        .manifest
        .write("{changed after verification");
    std::fs::write(&package.signature, [0; 64]).unwrap();
    std::fs::write(&package.package.component, b"changed after verification").unwrap();
    assert!(app.finish_component_preflight(checked));
    assert!(!Arc::ptr_eq(
        &first,
        app.ex2.as_ref().unwrap().snapshot.as_ref().unwrap()
    ));
    assert!(
        app.engine
            .complete_component_event(&old.identity, Ok(true))
            .is_err()
    );
    activate(&mut app);
    assert!(app.finish_component(completion(&events)));
    app.sync_views(720.0, 420.0).unwrap();
    assert_eq!(
        app.engine
            .node(app.engine.find("ex2/status/status").unwrap())
            .unwrap()
            .text
            .as_deref(),
        Some("Signed B")
    );
    let generation = app.document_generation;
    let snapshot = app.ex2.as_ref().unwrap().snapshot.clone().unwrap();
    let instance = app.ex2.as_ref().unwrap().instance.clone().unwrap();
    app.engine
        .write_state("taskLabel", json!("Keep my edited label"))
        .unwrap();
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    for failure in ["unsigned", "wrong-signer", "manifest", "component"] {
        package.write(&b, "1.1.0", &signer(9));
        match failure {
            "unsigned" => std::fs::remove_file(&package.signature).unwrap(),
            "wrong-signer" => package.sign(&signer(10)),
            "manifest" => package.package.manifest.write("{broken"),
            _ => std::fs::write(&package.package.component, bytes(DESCRIPTION)).unwrap(),
        }
        app.engine
            .click(app.engine.find("ex2/status/toggle").unwrap())
            .unwrap();
        let request = app.engine.take_component_event().unwrap();
        let work = format!("{:?}", app.engine.pending_work());
        app.reload().unwrap();
        assert!(!app.finish_component_preflight(preflight(&events)));
        assert_eq!(app.document_generation, generation);
        assert_eq!(app.ex2.as_ref().unwrap().instance.as_ref(), Some(&instance));
        assert!(Arc::ptr_eq(
            &snapshot,
            app.ex2.as_ref().unwrap().snapshot.as_ref().unwrap()
        ));
        assert_eq!(
            app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
            ids
        );
        assert_eq!(format!("{:?}", app.engine.pending_work()), work);
        let result = snapshot
            .prepared
            .request_completion(request.completed)
            .unwrap();
        app.engine
            .complete_component_event(&request.identity, Ok(result))
            .unwrap();
        assert_eq!(
            app.engine.state("taskLabel"),
            Some(&json!("Keep my edited label"))
        );
        activate(&mut app);
        assert!(app.finish_component(completion(&events)));
    }
}

#[test]
fn signed_ex2_removal_remount_and_navigation_keep_host_owned_lifetime() {
    let (mut app, _doc, package, events) = configured();
    let instance = app.ex2.as_ref().unwrap().instance.clone().unwrap();
    app.engine
        .click(app.engine.find("ex2/status/toggle").unwrap())
        .unwrap();
    let old = app.engine.take_component_event().unwrap();
    app.engine.remove_component(&instance).unwrap();
    app.handle_component();
    app.sync_views(720.0, 420.0).unwrap();
    assert!(app.ex2.as_ref().unwrap().instance.is_none());
    assert!(
        app.engine
            .complete_component_event(&old.identity, Ok(true))
            .is_err()
    );
    app.reload().unwrap();
    assert!(app.finish_component_preflight(preflight(&events)));
    assert_ne!(app.ex2.as_ref().unwrap().instance.as_ref(), Some(&instance));
    assert!(
        matches!(app.ex2.as_ref().unwrap().location,ex2::ModuleLocation::SignedPackage { public_key:key,.. } if key==local_package::public_key(&public_key()).unwrap())
    );
    app.reload().unwrap();
    let obsolete = preflight(&events);
    let hello = DocumentFile::new(&serde_json::from_str(DEMO).unwrap());
    app.open_document(Some(Source::File(hello.0.clone())), "away")
        .unwrap();
    assert!(app.ex2.is_none());
    assert!(!app.finish_component_preflight(obsolete));
    app.history_step(true).unwrap();
    assert!(app.engine.find("component-slot").is_some());
    assert!(app.engine.find("ex2/status").is_none());
    assert!(app.ex2.is_none());
    assert_eq!(package_check::run(&package.checker()), Some(0)); // A checker pass cannot restore a grant.
    assert!(app.ex2.is_none());
}
