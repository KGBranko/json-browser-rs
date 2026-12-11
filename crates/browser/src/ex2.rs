//! Explicit local development grant, transactional background mount and event host.
use crate::{
    App, Engine, Source,
    browser::{NavigationKind, PendingLoad},
};
use json_browser_engine::ComponentInstance;
use json_browser_ex2_host::{Description, Prepared, Properties, read_bounded, runtime};
use json_browser_protocol::Document;
use std::{error::Error, ffi::OsString, path::PathBuf, sync::Arc};

pub fn diagnostic(message: impl std::fmt::Display) -> String {
    format!("{message}")
        .chars()
        .take(1024)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}
pub struct Module {
    pub prepared: Prepared,
    pub description: Description,
    #[cfg(feature = "ex4")]
    pub drawing: Option<Arc<json_browser_ex4_host::Drawing>>,
    _bytes: Vec<u8>,
}
impl Module {
    /// Shared package/browser preflight. Does not allocate application nodes or bind properties.
    pub fn prepare(
        bytes: Vec<u8>,
        #[cfg(feature = "ex4")] custom_drawing: bool,
    ) -> Result<Arc<Self>, String> {
        let runtime =
            runtime().map_err(|e| diagnostic(format_args!("component runtime: {e:#}")))?;
        #[cfg(feature = "ex4")]
        let (prepared, drawing) = if custom_drawing {
            let (prepared, drawing) = json_browser_ex4_host::prepare(&runtime, &bytes)
                .map_err(|e| diagnostic(format_args!("EX4 preflight: {e:#}")))?;
            (prepared, Some(Arc::new(drawing)))
        } else {
            (
                Prepared::new(&runtime, &bytes)
                    .map_err(|e| diagnostic(format_args!("EX2 preflight: {e:#}")))?,
                None,
            )
        };
        #[cfg(not(feature = "ex4"))]
        let prepared = Prepared::new(&runtime, &bytes)
            .map_err(|e| diagnostic(format_args!("EX2 preflight: {e:#}")))?;
        let description = prepared
            .describe()
            .map_err(|e| diagnostic(format_args!("EX2 description: {e:#}")))?;
        Ok(Arc::new(Self {
            prepared,
            description,
            #[cfg(feature = "ex4")]
            drawing,
            _bytes: bytes,
        }))
    }
}
pub struct LocalGrant {
    #[cfg(feature = "ex4")]
    pub custom_drawing: bool,
    pub source: Source,
    pub location: ModuleLocation,
    pub parent: String,
    pub label: String,
    pub completed: String,
    pub snapshot: Option<Arc<Module>>,
    pub instance: Option<ComponentInstance>,
}
#[derive(Clone)]
pub enum ModuleLocation {
    Component(PathBuf),
    Package {
        manifest: PathBuf,
        module: String,
    },
    SignedPackage {
        manifest: PathBuf,
        module: String,
        signature: PathBuf,
        public_key: [u8; 32],
    },
}
#[derive(Clone)]
pub struct PreflightRequest {
    #[cfg(feature = "ex4")]
    pub custom_drawing: bool,
    pub location: ModuleLocation,
    pub snapshot: Option<Arc<Module>>,
}
pub struct Candidate {
    pub document: Document,
    pub module: Arc<Module>,
}
pub struct PreflightEvent {
    pub id: u64,
    pub result: Result<Candidate, String>,
}

pub fn launch(args: Vec<OsString>) -> Result<(Vec<OsString>, Option<LocalGrant>), Box<dyn Error>> {
    #[cfg(feature = "ex4")]
    let custom_drawing = args
        .first()
        .is_some_and(|a| a == "--ex4-local" || a == "--ex4-package" || a == "--ex4-signed-package");
    #[cfg(feature = "ex4")]
    let mut args = args;
    #[cfg(feature = "ex4")]
    if custom_drawing {
        args[0] = match args[0].to_str() {
            Some("--ex4-signed-package") => "--ex2-signed-package".into(),
            Some("--ex4-package") => "--ex2-package".into(),
            _ => "--ex2-local".into(),
        };
    }
    let signed = args.first().is_some_and(|a| a == "--ex2-signed-package");
    let package = signed || args.first().is_some_and(|a| a == "--ex2-package");
    if !package && args.first().is_none_or(|a| a != "--ex2-local") {
        return Ok((args, None));
    }
    if args.len()
        != if signed {
            9
        } else if package {
            7
        } else {
            6
        }
    {
        let mode = "ex2";
        #[cfg(feature = "ex4")]
        let mode = if custom_drawing { "ex4" } else { mode };
        return Err(format!("usage: json-browser --{mode}-local DOCUMENT COMPONENT.wasm PARENT_ID LABEL_KEY COMPLETED_KEY | --{mode}-package DOCUMENT MODULE_ID MANIFEST.json PARENT_ID LABEL_KEY COMPLETED_KEY | --{mode}-signed-package DOCUMENT MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX PARENT_ID LABEL_KEY COMPLETED_KEY").into());
    }
    let source = Source::from_argument(&args[1])?;
    let path_index = if package { 3 } else { 2 };
    let Source::File(component_path) = Source::from_argument(&args[path_index])? else {
        return Err("EX2 requires a local component or package manifest file".into());
    };
    if !matches!(source, Source::File(_)) {
        return Err("EX2 requires a selected local document".into());
    }
    let location = if package {
        let module = args[2].to_str().ok_or("module identifier must be UTF-8")?;
        json_browser_protocol::validate_calculation_module_id(module)?;
        if signed {
            let Source::File(signature) = Source::from_argument(&args[4])? else {
                return Err("EX2 requires a local package signature file".into());
            };
            let key = args[5]
                .to_str()
                .ok_or("public key must be UTF-8 hexadecimal")?;
            ModuleLocation::SignedPackage {
                manifest: component_path,
                module: module.into(),
                signature,
                public_key: crate::local_package::public_key(key)?,
            }
        } else {
            ModuleLocation::Package {
                manifest: component_path,
                module: module.into(),
            }
        }
    } else {
        ModuleLocation::Component(component_path)
    };
    let names_index = if signed { 6 } else { path_index + 1 };
    let names: Vec<_> = args[names_index..]
        .iter()
        .map(|a| a.to_str().ok_or("EX2 binding names must be UTF-8"))
        .collect::<Result<_, _>>()?;
    if names
        .iter()
        .any(|n| n.is_empty() || n.len() > 128 || n.chars().any(char::is_control))
    {
        return Err(
            "EX2 binding names must be nonempty, at most 128 bytes, without controls".into(),
        );
    }
    let grant = LocalGrant {
        #[cfg(feature = "ex4")]
        custom_drawing,
        source,
        location,
        parent: names[0].into(),
        label: names[1].into(),
        completed: names[2].into(),
        snapshot: None,
        instance: None,
    };
    Ok((vec![args[1].clone()], Some(grant)))
}
impl LocalGrant {
    pub fn request(&self) -> PreflightRequest {
        PreflightRequest {
            #[cfg(feature = "ex4")]
            custom_drawing: self.custom_drawing,
            location: self.location.clone(),
            snapshot: self.snapshot.clone(),
        }
    }
}
pub fn preflight(source: &Source, request: PreflightRequest) -> Result<Candidate, String> {
    let Source::File(path) = source else {
        return Err("EX2 requires a selected local document".into());
    };
    let document = crate::read_document(Some(path)).map_err(|e| e.to_string())?;
    let snapshot = match &request.location {
        ModuleLocation::Component(_) => request.snapshot,
        ModuleLocation::Package { .. } | ModuleLocation::SignedPackage { .. } => None,
    };
    let module = match snapshot {
        Some(snapshot) => snapshot,
        None => {
            let interface = "json-browser:ex2/composition@0.2.0";
            #[cfg(feature = "ex4")]
            let interface = if request.custom_drawing {
                "json-browser:ex4/drawing@0.1.0"
            } else {
                interface
            };
            let bytes = match request.location {
                ModuleLocation::Component(path) => read_bounded(&path)
                    .map_err(|e| diagnostic(format_args!("EX2 module: {e:#}")))?,
                ModuleLocation::Package { manifest, module } => {
                    crate::local_package::verified_bytes(&manifest, &module, interface)
                        .map_err(diagnostic)?
                }
                ModuleLocation::SignedPackage {
                    manifest,
                    module,
                    signature,
                    public_key,
                } => crate::local_package::verified_signed_bytes(
                    &manifest,
                    &module,
                    interface,
                    &signature,
                    &public_key,
                )
                .map_err(diagnostic)?,
            };
            Module::prepare(
                bytes,
                #[cfg(feature = "ex4")]
                request.custom_drawing,
            )?
        }
    };
    Ok(Candidate { document, module })
}

impl App {
    pub(super) fn component_status(&mut self, status: Option<String>) {
        self.component_status = status.map(diagnostic);
        if self.pending_load.is_none() {
            self.load_status = None;
        }
        self.update_title();
    }
    pub(super) fn report_component_error(&mut self, error: &str) {
        if error.starts_with("ex2emit:") {
            self.component_status(Some(error.into()));
        }
    }
    pub(super) fn handle_component(&mut self) {
        if self
            .ex2
            .as_ref()
            .and_then(|g| g.instance.as_ref())
            .is_some_and(|i| self.engine.node(i.root()).is_none())
        {
            if let Some(worker) = &self.component_worker {
                worker.cancel();
            }
            self.ex2.as_mut().unwrap().instance = None;
            self.component_status(Some("Component removed; reload to mount again".into()));
        }
        let Some(request) = self.engine.take_component_event() else {
            return;
        };
        let identity = request.identity.clone();
        let result = (|| {
            let module = self
                .ex2
                .as_ref()
                .filter(|g| g.instance.as_ref() == Some(&identity.instance))
                .and_then(|g| g.snapshot.clone())
                .ok_or("Component authorization is unavailable")?;
            self.component_worker
                .as_mut()
                .ok_or("Component worker is unavailable")?
                .submit(request, module)
        })();
        if let Err(error) = result {
            let _ = self
                .engine
                .complete_component_event(&identity, Err(error.into()));
            self.component_status(Some(error.into()));
        } else {
            self.component_status(Some("Updating component".into()));
        }
    }
    pub(super) fn finish_component(&mut self, event: crate::ex2_worker::ComponentEvent) -> bool {
        if !self
            .component_worker
            .as_mut()
            .is_some_and(|w| w.finish(&event.identity))
        {
            return false;
        }
        if !self
            .ex2
            .as_ref()
            .is_some_and(|g| g.instance.as_ref() == Some(&event.identity.instance))
        {
            return false;
        }
        if let Err(error) = &event.result {
            eprintln!("EX2: {}", diagnostic(error));
        }
        match self
            .engine
            .complete_component_event(&event.identity, event.result)
        {
            Ok(result) => {
                self.component_status(None);
                result.view_changed
            }
            Err(error) => {
                self.component_status(Some(format!("Component request failed: {error}")));
                false
            }
        }
    }
    pub(super) fn finish_component_preflight(&mut self, event: PreflightEvent) -> bool {
        if self.pending_ex2 != Some(event.id)
            || !self.pending_load.as_ref().is_some_and(|p| p.id == event.id)
        {
            return false;
        }
        self.pending_ex2 = None;
        let pending = self.pending_load.take().unwrap();
        let result = (|| -> Result<(), Box<dyn Error>> {
            let candidate = event.result.map_err(|e| -> Box<dyn Error> { e.into() })?;
            let grant = self
                .ex2
                .as_ref()
                .filter(|g| g.source == pending.source)
                .ok_or("EX2 authorization no longer matches")?;
            let mut engine = Engine::new(candidate.document)?;
            let parent = engine
                .find(&grant.parent)
                .ok_or("EX2 mount parent was not found")?;
            let instance = candidate.module.description.mount_component(
                &mut engine,
                parent,
                "status",
                Properties {
                    label: &grant.label,
                    completed: &grant.completed,
                },
            )?;
            #[cfg(feature = "ex4")]
            self.commit_document_view(
                engine,
                Some(pending.source),
                "EX2/EX4 local",
                pending.kind,
                Default::default(),
                |view, engine| {
                    if let Some(drawing) = candidate.module.drawing.clone() {
                        view.attach_drawing(engine, drawing)?;
                    }
                    Ok(())
                },
            )?;
            #[cfg(not(feature = "ex4"))]
            self.commit_document(engine, Some(pending.source), "EX2 local", pending.kind)?;
            let grant = self.ex2.as_mut().expect("same-source commit retains grant");
            grant.snapshot = Some(candidate.module);
            grant.instance = Some(instance);
            Ok(())
        })();
        if let Err(error) = result {
            self.report_load_error("EX2 preflight", error);
            return false;
        }
        true
    }
    pub(super) fn load_component(
        &mut self,
        source: Option<&Source>,
        kind: NavigationKind,
    ) -> Result<bool, Box<dyn Error>> {
        let Some(grant) = self.ex2.as_ref().filter(|g| Some(&g.source) == source) else {
            return Ok(false);
        };
        self.loader
            .as_ref()
            .ok_or("document loader is unavailable")?
            .request_component_preflight(self.load_id, grant.source.clone(), grant.request())?;
        self.pending_ex2 = Some(self.load_id);
        self.pending_load = Some(PendingLoad {
            id: self.load_id,
            source: grant.source.clone(),
            kind,
        });
        self.load_status = Some("Preparing authorized local component".into());
        self.update_title();
        Ok(true)
    }
}
