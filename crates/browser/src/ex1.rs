//! Explicit local development grant and immutable component preflight, opt-in only.
use crate::{App, Source, startup_source};
use json_browser_engine::{CalculationAuthority, Engine};
use json_browser_ex1_host::PreparedModule;
use json_browser_protocol::Document;
use std::{error::Error, ffi::OsString, fmt, fmt::Write, path::PathBuf, sync::Arc};

/// Stop formatting at the character limit; do not allocate a full error chain
/// first. Diagnostics are one line even when a guest/runtime error contains
/// newlines or terminal control characters.
pub(super) fn diagnostic(message: impl fmt::Display, limit: usize) -> String {
    struct Text {
        value: String,
        remaining: usize,
    }
    impl fmt::Write for Text {
        fn write_str(&mut self, value: &str) -> fmt::Result {
            for ch in value.chars() {
                if self.remaining == 0 {
                    return Err(fmt::Error);
                }
                self.value.push(if ch.is_control() { ' ' } else { ch });
                self.remaining -= 1;
            }
            Ok(())
        }
    }
    let mut text = Text {
        value: String::new(),
        remaining: limit,
    };
    let _ = write!(text, "{message}");
    text.value
}

pub struct LocalGrant {
    pub source: Source,
    pub module: String,
    pub location: ModuleLocation,
    pub snapshot: Option<Arc<PreparedModule>>,
}

#[derive(Clone)]
pub enum ModuleLocation {
    Component(PathBuf),
    Package(PathBuf),
    SignedPackage {
        manifest: PathBuf,
        signature: PathBuf,
        public_key: [u8; 32],
    },
}

#[derive(Clone)]
pub struct PreflightRequest {
    pub module: String,
    pub location: ModuleLocation,
    pub snapshot: Option<Arc<PreparedModule>>,
}
pub struct Candidate {
    pub document: Document,
    pub snapshot: Arc<PreparedModule>,
}
pub struct PreflightEvent {
    pub id: u64,
    pub result: Result<Candidate, String>,
}

pub fn launch(args: Vec<OsString>) -> Result<(Option<Source>, Option<LocalGrant>), Box<dyn Error>> {
    if args.first().is_some_and(|arg| {
        arg == "--ex1-local" || arg == "--ex1-package" || arg == "--ex1-signed-package"
    }) {
        let package = args[0] == "--ex1-package";
        let signed = args[0] == "--ex1-signed-package";
        if args.len() != if signed { 6 } else { 4 } {
            return Err("usage: json-browser --ex1-local DOCUMENT MODULE_ID COMPONENT.wasm | --ex1-package DOCUMENT MODULE_ID MANIFEST.json | --ex1-signed-package DOCUMENT MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX".into());
        }
        let source = Source::from_argument(&args[1])?;
        if !matches!(source, Source::File(_)) {
            return Err("EX1 requires a selected local document".into());
        }
        let module = args[2].to_str().ok_or("module identifier must be UTF-8")?;
        json_browser_protocol::validate_calculation_module_id(module)?;
        // Module paths obey the same explicit local-source syntax, never JSON paths.
        let Source::File(component_path) = Source::from_argument(&args[3])? else {
            return Err("EX1 requires a local component or package manifest file".into());
        };
        let location = if signed {
            let Source::File(signature) = Source::from_argument(&args[4])? else {
                return Err("EX1 requires a local package signature file".into());
            };
            let key = args[5]
                .to_str()
                .ok_or("public key must be UTF-8 hexadecimal")?;
            ModuleLocation::SignedPackage {
                manifest: component_path,
                signature,
                public_key: crate::local_package::public_key(key)?,
            }
        } else if package {
            ModuleLocation::Package(component_path)
        } else {
            ModuleLocation::Component(component_path)
        };
        let grant = LocalGrant {
            source: source.clone(),
            module: module.into(),
            location,
            snapshot: None,
        };
        return Ok((Some(source), Some(grant)));
    }
    Ok((startup_source(args)?, None))
}

impl LocalGrant {
    pub fn request(&self) -> PreflightRequest {
        PreflightRequest {
            module: self.module.clone(),
            location: self.location.clone(),
            snapshot: self.snapshot.clone(),
        }
    }
    fn authority(&self, generation: u64) -> CalculationAuthority {
        // One host-owned grant; package reloads commit a new immutable snapshot.
        CalculationAuthority {
            document_generation: generation,
            grant_id: 1,
            module_snapshot_id: match self.location {
                ModuleLocation::Component(_) => 1,
                ModuleLocation::Package(_) | ModuleLocation::SignedPackage { .. } => generation,
            },
            module: self.module.clone(),
        }
    }
}

/// Runs on the existing loader thread. Compilation/link preflight does not
/// instantiate a guest. Selected bytes are retained with the compiled snapshot.
pub fn preflight(source: &Source, request: PreflightRequest) -> Result<Candidate, String> {
    let Source::File(path) = source else {
        return Err("EX1 requires a selected local document".into());
    };
    let document = crate::read_document(Some(path)).map_err(|error| error.to_string())?;
    document
        .root
        .validate_calculation_module(Some(&request.module))
        .map_err(|error| error.to_string())?;
    let snapshot = match request.location {
        ModuleLocation::SignedPackage {
            manifest,
            signature,
            public_key,
        } => Arc::new(
            crate::local_package::prepare_signed(
                &manifest,
                &request.module,
                &signature,
                &public_key,
            )
            .map_err(|error| diagnostic(error, 2048))?,
        ),
        ModuleLocation::Package(path) => Arc::new(
            crate::local_package::prepare(&path, &request.module)
                .map_err(|error| diagnostic(error, 2048))?,
        ),
        ModuleLocation::Component(path) => match request.snapshot {
            Some(snapshot) => snapshot,
            None => Arc::new(
                PreparedModule::from_file(&path)
                    .map_err(|error| diagnostic(format_args!("EX1 preflight: {error:#}"), 2048))?,
            ),
        },
    };
    Ok(Candidate { document, snapshot })
}

impl App {
    fn calculation_status(&mut self, status: Option<String>) {
        self.calculation_status = status.map(|status| diagnostic(status, 240));
        if self.pending_load.is_none() {
            self.load_status = None;
        }
        self.update_title();
    }

    pub(super) fn report_calculation_action_error(&mut self, error: &str) {
        if error.starts_with("ex1calculate:") || error.starts_with("ex1calculate.") {
            self.calculation_status(Some(error.into()));
        }
    }

    pub(super) fn handle_calculation(&mut self) {
        let Some(request) = self.engine.take_calculation_request() else {
            return;
        };
        let identity = request.identity.clone();
        let result = (|| {
            let module = self
                .ex1
                .as_ref()
                .filter(|grant| grant.authority(self.document_generation) == identity.authority)
                .and_then(|grant| grant.snapshot.clone())
                .ok_or("Calculation authorization is unavailable")?;
            self.calculation_worker
                .as_mut()
                .ok_or("Calculation worker is unavailable")?
                .submit(request, module)
        })();
        if let Err(error) = result {
            let _ = self
                .engine
                .complete_calculation(&identity, Err(error.into()));
            self.calculation_status(Some(error.into()));
        } else {
            self.calculation_status(Some("Calculating summary".into()));
        }
    }

    pub(super) fn finish_calculation(
        &mut self,
        event: crate::ex1_worker::CalculationEvent,
    ) -> bool {
        if !self
            .calculation_worker
            .as_mut()
            .is_some_and(|worker| worker.finish(&event.identity))
        {
            return false;
        }
        if event.identity.authority.document_generation != self.document_generation
            || self.ex1.is_none()
        {
            return false;
        }
        if let Err(error) = &event.result {
            eprintln!("EX1 calculation: {}", diagnostic(error, 2048));
        }
        match self
            .engine
            .complete_calculation(&event.identity, event.result)
        {
            Ok(result) => {
                self.calculation_status(None);
                if self.debug {
                    eprintln!(
                        "EX1 calculation: {}",
                        diagnostic(format_args!("{:?}", self.engine.metrics()), 2048)
                    );
                }
                result.view_changed
            }
            Err(error) => {
                self.calculation_status(Some(format!("Calculation failed: {error}")));
                false
            }
        }
    }

    pub fn finish_preflight(&mut self, event: PreflightEvent) -> bool {
        if self.pending_ex1 != Some(event.id)
            || !self
                .pending_load
                .as_ref()
                .is_some_and(|pending| pending.id == event.id)
        {
            return false;
        }
        self.pending_ex1 = None;
        let pending = self.pending_load.take().expect("matched preflight");
        let result = (|| -> Result<(), Box<dyn Error>> {
            let candidate = event
                .result
                .map_err(|error| -> Box<dyn Error> { error.into() })?;
            let grant = self
                .ex1
                .as_ref()
                .filter(|grant| grant.source == pending.source)
                .ok_or("EX1 authorization no longer matches")?;
            let generation = self
                .document_generation
                .checked_add(1)
                .ok_or("document generation exhausted")?;
            let engine = Engine::new_with_calculation_authority(
                candidate.document,
                grant.authority(generation),
            )?;
            self.commit_document(
                engine,
                Some(pending.source.clone()),
                "EX1 local",
                pending.kind,
            )?;
            self.ex1
                .as_mut()
                .expect("same-source commit retains grant")
                .snapshot = Some(candidate.snapshot);
            Ok(())
        })();
        if let Err(error) = result {
            self.report_load_error("EX1 preflight", error);
            return false;
        }
        true
    }
}
