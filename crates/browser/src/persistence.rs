//! Bounded, document-owned local state. No document-selected filesystem paths.
use crate::{App, source::Source};
use json_browser_engine::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const MAX_STATE_BYTES: usize = 2 * 1024 * 1024;
pub const SAVE_DELAY: Duration = Duration::from_millis(250);

pub struct Store {
    root: Result<PathBuf, String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedState<T> {
    version: u32,
    document: String,
    state: T,
}

impl Store {
    pub fn from_environment() -> Self {
        let root = (|| {
            if let Some(path) = std::env::var_os("JSON_BROWSER_DATA_DIR") {
                if path.is_empty() {
                    return Err("JSON_BROWSER_DATA_DIR is empty".into());
                }
                return std::path::absolute(path).map_err(|e| e.to_string());
            }
            #[cfg(target_os = "windows")]
            let root =
                std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("JSON Browser"));
            #[cfg(target_os = "macos")]
            let root = std::env::var_os("HOME")
                .map(|p| PathBuf::from(p).join("Library/Application Support/JSON Browser"));
            #[cfg(not(any(target_os = "windows", target_os = "macos")))]
            let root = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
                .map(|p| p.join("json-browser"));
            root.filter(|p| p.is_absolute())
                .map(|p| p.join("state"))
                .ok_or_else(|| "application data directory is unavailable".into())
        })();
        Self { root }
    }
    #[cfg(test)]
    pub fn at(root: PathBuf) -> Self {
        Self { root: Ok(root) }
    }
    pub(crate) fn root(&self) -> Result<&Path, String> {
        self.root.as_deref().map_err(Clone::clone)
    }
    fn path(&self, identity: &str) -> Result<PathBuf, String> {
        let root = self.root()?;
        Ok(root.join(format!("{:x}.json", Sha256::digest(identity.as_bytes()))))
    }
    fn load(&self, identity: &str) -> Result<Option<Map<String, Value>>, String> {
        let path = self.path(identity)?;
        let file = match fs::File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.to_string()),
        };
        if !file.metadata().map_err(|e| e.to_string())?.is_file() {
            return Err("expected a regular saved-state file".into());
        }
        let mut bytes = Vec::new();
        file.take(MAX_STATE_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > MAX_STATE_BYTES {
            return Err("saved state exceeds 2 MiB".into());
        }
        let saved: SavedState<Map<String, Value>> =
            serde_json::from_slice(&bytes).map_err(|e| format!("invalid saved JSON: {e}"))?;
        if saved.version != 1 || saved.document != identity {
            return Err("saved-state version or document identity does not match".into());
        }
        Ok(Some(saved.state))
    }
    fn save(&self, identity: &str, engine: &Engine) -> Result<(), String> {
        let target = self.path(identity)?;
        let mut writer = BoundedJson(Vec::new());
        let values: BTreeMap<_, _> = engine.persistent_values().collect();
        serde_json::to_writer(
            &mut writer,
            &SavedState {
                version: 1,
                document: identity.to_owned(),
                state: values,
            },
        )
        .map_err(|e| e.to_string())?;
        atomic_write(&target, &writer.0).map_err(|e| e.to_string())
    }
    fn reset(&self, identity: &str) -> Result<(), String> {
        match fs::remove_file(self.path(identity)?) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }
}

pub fn identity(source: &Source) -> Result<String, String> {
    match source {
        Source::Https(url) => Ok(format!(
            "https:{}{}",
            url.origin().ascii_serialization(),
            url.path()
        )),
        Source::Loopback(url) => Ok(format!(
            "development:{}{}",
            url.origin().ascii_serialization(),
            url.path()
        )),
        Source::File(path) => {
            let mut normalized = PathBuf::new();
            for component in std::path::absolute(path)
                .map_err(|e| e.to_string())?
                .components()
            {
                match component {
                    Component::CurDir => {}
                    Component::ParentDir => {
                        if matches!(
                            normalized.components().next_back(),
                            Some(Component::Normal(_))
                        ) {
                            normalized.pop();
                        }
                    }
                    other => normalized.push(other.as_os_str()),
                }
            }
            // Lossless path encoding prevents non-Unicode paths sharing a key.
            // Windows ASCII path aliases share storage without resolving symlinks.
            let bytes = normalized.as_os_str().as_encoded_bytes();
            let encoded: String = bytes
                .iter()
                .map(|byte| {
                    format!(
                        "{:02x}",
                        if cfg!(windows) {
                            byte.to_ascii_lowercase()
                        } else {
                            *byte
                        }
                    )
                })
                .collect();
            Ok(format!("file:{encoded}"))
        }
    }
}

struct BoundedJson(Vec<u8>);
impl Write for BoundedJson {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if bytes.len() > MAX_STATE_BYTES - self.0.len() {
            return Err(std::io::Error::other("saved state exceeds 2 MiB"));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
pub(crate) fn atomic_write(target: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let directory = target
        .parent()
        .ok_or_else(|| std::io::Error::other("saved-state directory is unavailable"))?;
    fs::create_dir_all(directory)?;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temp_path = directory.join(format!(
        ".state-{}-{stamp}-{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp_path)?;
    let temp = Temporary(temp_path);
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    result?;
    // Same-directory replacement; never remove the old destination as fallback.
    fs::rename(&temp.0, target)?;
    Ok(())
}
struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub struct Session {
    identity: String,
    observed: u64,
    saved: u64,
    pub due: Option<Instant>,
}
pub fn open(
    store: Option<&Store>,
    source: Option<&Source>,
    engine: &mut Engine,
) -> (Option<Session>, Option<String>) {
    if engine.persistent_defaults().is_empty() || store.is_none() {
        return (None, None);
    }
    let Some(source) = source else {
        return (
            None,
            Some("Local state unavailable for embedded documents".into()),
        );
    };
    let identity = match identity(source) {
        Ok(identity) => identity,
        Err(e) => return (None, Some(format!("Local state unavailable: {e}"))),
    };
    let result = store.unwrap().load(&identity).and_then(|values| {
        if let Some(values) = values {
            engine
                .restore_persistent_state(values)
                .map_err(|e| e.to_string())?;
            Ok("Restored local state".to_owned())
        } else {
            Ok("No saved local state; using authored defaults".to_owned())
        }
    });
    let status = match result {
        Ok(status) => status,
        Err(error) => format!("Local state ignored; using authored defaults: {error}"),
    };
    let revision = engine.persistent_revision();
    (
        Some(Session {
            identity,
            observed: revision,
            saved: revision,
            due: None,
        }),
        Some(status),
    )
}

impl App {
    pub(super) fn observe_persistence(&mut self, now: Instant) {
        if let Some(session) = &mut self.persistence {
            let revision = self.engine.persistent_revision();
            if session.observed != revision {
                session.observed = revision;
                session.due = Some(now + SAVE_DELAY);
            }
        }
    }
    pub(super) fn flush_persistence(&mut self) -> Result<(), String> {
        let Some(session) = &mut self.persistence else {
            return Ok(());
        };
        if session.saved == self.engine.persistent_revision() {
            session.due = None;
            return Ok(());
        }
        session.due = None; // Retry on a later edit, explicit transition or close; never spin.
        let result = self
            .store
            .as_ref()
            .ok_or("local store is unavailable")?
            .save(&session.identity, &self.engine);
        match result {
            Ok(()) => {
                session.observed = self.engine.persistent_revision();
                session.saved = session.observed;
                self.storage_status = Some("Saved local state".into());
            }
            Err(error) => {
                self.storage_status = Some(format!("Local save failed: {error}"));
                self.update_title();
                eprintln!("{}", self.storage_status.as_ref().unwrap());
                return Err(error);
            }
        }
        self.update_title();
        Ok(())
    }
    pub(super) fn handle_persistent_reset(&mut self) -> bool {
        if !self.engine.take_persistent_reset_request() {
            return false;
        }
        let result = (|| -> Result<(), String> {
            let session = self
                .persistence
                .as_mut()
                .ok_or("local persistence is unavailable")?;
            let values = self.engine.persistent_defaults().clone();
            self.engine
                .validate_persistent_state(&values)
                .map_err(|e| e.to_string())?;
            self.store
                .as_ref()
                .ok_or("local store is unavailable")?
                .reset(&session.identity)?;
            self.engine
                .restore_persistent_state(values)
                .map_err(|e| e.to_string())?;
            session.observed = self.engine.persistent_revision();
            session.saved = session.observed;
            session.due = None;
            Ok(())
        })();
        let status = match result {
            Ok(()) => "Reset local state to authored defaults".into(),
            Err(e) => format!("Local reset failed: {e}"),
        };
        if let Some(action) = &mut self.view.last_action {
            action.finish(&status);
        }
        self.storage_status = Some(status);
        eprintln!("{}", self.storage_status.as_ref().unwrap());
        self.update_title();
        true
    }
}

#[cfg(test)]
#[path = "persistence_tests.rs"]
mod tests;
