//! Package admission and transactional lifecycle through the real EX2 loader/worker.
use super::*;
use crate::{
    ex2_tests::{activate, completion, document, preflight},
    reload_tests::DocumentFile,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    sync::{Arc, mpsc},
};

const DESCRIPTION: &str = r#"{"type":"container","children":[{"type":"text","id":"status","text":["if",{"state":"completed"},"Done",{"state":"label"}]},{"type":"button","id":"toggle","text":"Toggle task","onClick":{"action":"ex2emit","event":"toggle-completed"}}]}"#;
fn bytes(description: &str) -> Vec<u8> {
    wat::parse_str(ex2_tests::component_source(
        "local.get 0 i32.eqz",
        description,
    ))
    .unwrap()
}
pub(super) struct Package {
    pub(super) manifest: DocumentFile,
    pub(super) component: PathBuf,
    interface: String,
}
impl Package {
    fn new() -> Self {
        // Keep the original EX2 fixture's property/disabled behavior for View checks.
        let original = ex2_tests::component("local.get 0 i32.eqz");
        Self::from_component(
            &std::fs::read(&original.0).unwrap(),
            "json-browser:ex2/composition@0.2.0",
        )
    }
    pub(super) fn from_component(bytes: &[u8], interface: &str) -> Self {
        let manifest = DocumentFile::new(&json!(null));
        let component = manifest.0.with_extension("wasm");
        let package = Self {
            manifest,
            component,
            interface: interface.into(),
        };
        package.write(bytes, "1.0.0");
        package
    }
    pub(super) fn metadata(&self, component: &[u8], version: &str) -> Value {
        json!({"schema_version":1,"module":"task-status","version":version,
            "required_interface":self.interface,
            "component":self.component.file_name().unwrap().to_str().unwrap(),
            "component_sha256":format!("{:x}",Sha256::digest(component))})
    }
    pub(super) fn write(&self, component: &[u8], version: &str) {
        std::fs::write(&self.component, component).unwrap();
        self.manifest
            .write(&self.metadata(component, version).to_string());
    }
}
impl Drop for Package {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.component);
    }
}

pub(super) fn configured() -> (App, DocumentFile, Package, mpsc::Receiver<AppEvent>) {
    configure(Package::new(), "--ex2-package", document())
}
pub(super) fn configure(
    package: Package,
    mode: &str,
    document: Value,
) -> (App, DocumentFile, Package, mpsc::Receiver<AppEvent>) {
    let doc = DocumentFile::new(&document);
    let (_, grant) = ex2::launch(vec![
        mode.into(),
        doc.0.clone().into_os_string(),
        "task-status".into(),
        package.manifest.0.clone().into_os_string(),
        "component-slot".into(),
        "taskLabel".into(),
        "taskDone".into(),
    ])
    .unwrap();
    let mut app = reload_tests::app(None);
    app.ex2 = grant;
    let (sender, receiver) = mpsc::channel();
    let worker_sender = sender.clone();
    app.loader = Some(DocumentLoader::spawn(move |event| sender.send(event).is_ok()).unwrap());
    app.component_worker = Some(
        ex2_worker::ComponentWorker::spawn(move |event| worker_sender.send(event).is_ok()).unwrap(),
    );
    ex2_tests::open(&mut app, &doc, &receiver);
    (app, doc, package, receiver)
}

#[test]
fn package_launch_requires_explicit_local_source_module_and_bindings() {
    let args = [
        "--ex2-package",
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
        (2, "../other"),
        (3, "https://example.com/module.json"),
        (3, "//server/module.json"),
        (4, ""),
    ] {
        let mut bad = args;
        bad[index] = value;
        assert!(ex2::launch(bad.into_iter().map(OsString::from).collect()).is_err());
    }
    assert!(ex2::launch(vec!["--ex2-package".into()]).is_err());
    let (_, grant) = ex2::launch(args.into_iter().map(OsString::from).collect()).unwrap();
    assert!(
        matches!(grant.unwrap().location, ex2::ModuleLocation::Package { manifest, module } if manifest.is_absolute() && module == "task-status")
    );
}

#[test]
fn packaged_components_replace_on_one_app_using_only_checked_bytes_and_reject_stale_work() {
    let (mut app, _doc, package, events) = configured();
    activate(&mut app);
    assert!(app.finish_component(completion(&events)));
    assert_eq!(app.engine.state("taskDone"), Some(&json!(true)));
    app.engine
        .click(app.engine.find("ex2/status/toggle").unwrap())
        .unwrap();
    let old = app.engine.take_component_event().unwrap();
    let old_module = app.ex2.as_ref().unwrap().snapshot.clone().unwrap();
    let old_instance = app.ex2.as_ref().unwrap().instance.clone().unwrap();
    let generation = app.document_generation;
    let replacement = bytes(&DESCRIPTION.replace("\"Done\"", "\"Package B\""));
    package.write(&replacement, "1.1.0");
    app.reload().unwrap();
    let candidate = preflight(&events);
    // A path change after validation cannot substitute execution/description bytes.
    std::fs::write(&package.component, b"altered after preflight").unwrap();
    assert!(app.finish_component_preflight(candidate));
    assert_eq!(app.document_generation, generation + 1);
    assert!(!Arc::ptr_eq(
        &old_module,
        app.ex2.as_ref().unwrap().snapshot.as_ref().unwrap()
    ));
    assert_ne!(
        app.ex2.as_ref().unwrap().instance.as_ref(),
        Some(&old_instance)
    );
    assert!(
        app.engine
            .complete_component_event(&old.identity, Ok(true))
            .is_err()
    );
    activate(&mut app);
    assert!(app.finish_component(completion(&events)));
    assert_eq!(
        app.engine
            .node(app.engine.find("ex2/status/status").unwrap())
            .unwrap()
            .text
            .as_deref(),
        Some("Package B")
    );
    package.write(&replacement, "1.1.0");
    app.reload().unwrap();
    let obsolete = preflight(&events);
    app.reload().unwrap();
    let current = preflight(&events);
    assert!(!app.finish_component_preflight(obsolete));
    assert!(app.finish_component_preflight(current));
}

#[test]
fn rejected_packages_preserve_live_mount_edits_ids_and_valid_pending_events() {
    let (mut app, doc, package, events) = configured();
    let good = bytes(DESCRIPTION);
    let generation = app.document_generation;
    let instance = app.ex2.as_ref().unwrap().instance.clone().unwrap();
    let snapshot = app.ex2.as_ref().unwrap().snapshot.clone().unwrap();
    app.engine
        .write_state("taskLabel", json!("Keep my edited label"))
        .unwrap();
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    for failure in [
        "interface",
        "identity",
        "schema",
        "digest",
        "contract",
        "imports",
        "description",
        "fuel",
        "property",
    ] {
        doc.write(&document().to_string());
        package.write(&good, "1.0.0");
        match failure {
            "interface" | "identity" | "schema" => {
                let mut metadata = package.metadata(&good, "1.0.0");
                match failure {
                    "interface" => metadata["required_interface"] = json!("json-browser:ex2/composition@0.1.0"),
                    "identity" => metadata["module"] = json!("other-component"),
                    _ => metadata["schema_version"] = json!(2),
                }
                package.manifest.write(&metadata.to_string());
            }
            "digest" => { std::fs::write(&package.component, bytes(&DESCRIPTION.replace("Done", "Other"))).unwrap(); }
            "contract" => package.write(&wat::parse_str("(component)").unwrap(), "1.0.0"),
            "imports" => package.write(&wat::parse_str("(component (import \"host\" (func)))").unwrap(), "1.0.0"),
            "description" => package.write(&bytes(r#"{"type":"button","text":"Bad","onClick":{"action":"set","path":"label","value":"bad"}}"#), "1.0.0"),
            "fuel" => {
                let source = ex2_tests::component_source("local.get 0 i32.eqz", DESCRIPTION)
                    .replace("(func (export \"describe\") (result i32) i32.const 0)", "(func (export \"describe\") (result i32) (loop br 0) i32.const 0)");
                package.write(&wat::parse_str(source).unwrap(), "1.0.0");
            }
            _ => { let mut invalid = document(); invalid["state"]["taskDone"] = json!("wrong"); doc.write(&invalid.to_string()); }
        }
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
        assert_eq!(
            app.engine.state("taskLabel"),
            Some(&json!("Keep my edited label"))
        );
        assert!(app.load_status.as_ref().unwrap().contains("failed"));
        let result = snapshot
            .prepared
            .request_completion(request.completed)
            .unwrap();
        app.engine
            .complete_component_event(&request.identity, Ok(result))
            .unwrap();
    }
}

#[test]
fn removal_reload_and_navigation_clean_up_and_revoke_packaged_component() {
    let (mut app, doc, _package, events) = configured();
    app.engine
        .click(app.engine.find("ex2/status/toggle").unwrap())
        .unwrap();
    let pending = app.engine.take_component_event().unwrap();
    let instance = app.ex2.as_ref().unwrap().instance.clone().unwrap();
    app.engine.remove_component(&instance).unwrap();
    app.handle_component();
    app.sync_views(720.0, 420.0).unwrap();
    assert!(app.ex2.as_ref().unwrap().instance.is_none());
    assert!(app.engine.find("ex2/status/toggle").is_none());
    assert!(
        app.engine
            .complete_component_event(&pending.identity, Ok(true))
            .is_err()
    );
    app.reload().unwrap();
    assert!(app.finish_component_preflight(preflight(&events)));
    assert!(app.engine.find("ex2/status/toggle").is_some());
    app.reload().unwrap();
    let obsolete = preflight(&events);
    let hello = DocumentFile::new(&serde_json::from_str(DEMO).unwrap());
    app.open_document(Some(Source::File(hello.0.clone())), "away")
        .unwrap();
    assert!(app.ex2.is_none());
    assert!(!app.finish_component_preflight(obsolete));
    app.open_document(Some(Source::File(doc.0.clone())), "back")
        .unwrap();
    assert!(app.engine.find("component-slot").is_some());
    assert!(app.engine.find("ex2/status").is_none());
}
