use super::Tabs;
use crate::{App, development, persistence::atomic_write, source::Location};
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fs::File,
    io::{ErrorKind, Read},
    path::PathBuf,
};

const MAX_BYTES: usize = 1024 * 1024;
const MAX_TABS: usize = 128;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Session {
    documents: Vec<Location>,
    selected: usize,
}

fn path(app: &App) -> Result<PathBuf> {
    Ok(app
        .store
        .as_ref()
        .ok_or("Session storage unavailable")?
        .root()?
        .join("session.json"))
}

impl Session {
    pub(super) fn read(app: &App) -> Result<Option<Self>> {
        let file = match File::open(path(app)?) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            result => result?,
        };
        if !file.metadata()?.is_file() {
            return Err("Expected a regular session file".into());
        }
        let mut bytes = Vec::new();
        file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() > MAX_BYTES {
            return Err("Session exceeds 1 MiB".into());
        }
        let session: Self = serde_json::from_slice(&bytes)?;
        if session.documents.len() > MAX_TABS || session.selected >= session.documents.len() {
            return Err("Invalid tab count or selected tab in saved session".into());
        }
        Ok(Some(session))
    }
}

impl Tabs {
    pub(super) fn save_session(&self) -> Result<()> {
        if self.entries.len() > MAX_TABS {
            return Err("Session exceeds 128 tabs".into());
        }
        let session = Session {
            documents: self
                .entries
                .iter()
                .map(|tab| Location::current(tab.app.source.as_ref()))
                .collect(),
            selected: self.selected,
        };
        let bytes = serde_json::to_vec(&session)?;
        if bytes.len() > MAX_BYTES {
            return Err("Session exceeds 1 MiB".into());
        }
        atomic_write(&path(&self.entries[self.selected].app)?, &bytes)?;
        Ok(())
    }

    pub(super) fn restore_previous(&mut self) {
        let Some(previous) = self.previous.take() else {
            return;
        };
        let start = self.entries.len();
        let current = &self.entries[self.selected].app;
        let replace_demo = start == 1
            && current.source.is_none()
            && current.pending_load.is_none()
            && current.document_generation == 1
            && current.engine.metrics().state_write_count == 0;
        let mut closest = None;
        let mut distance = usize::MAX;
        self.restore_notice.clear();
        for (index, location) in previous.documents.iter().enumerate() {
            match location
                .source(&development::Session::Off)
                .and_then(|source| self.create_tab(source, crate::NavigationKind::Push))
            {
                Ok(app) => {
                    if index.abs_diff(previous.selected) < distance {
                        closest = Some(self.entries.len());
                        distance = index.abs_diff(previous.selected);
                    }
                    self.push(app);
                }
                Err(error) => {
                    let label = location.label();
                    eprintln!("Session restore skipped {label}: {error}");
                    if self.restore_notice.is_empty() {
                        self.restore_notice = label;
                    }
                }
            }
        }
        let skipped = previous.documents.len() - (self.entries.len() - start);
        if skipped > 0 {
            self.restore_notice = format!(
                "Could not reopen {skipped} of {}. Skipped: {}",
                previous.documents.len(),
                self.restore_notice
            );
        }
        if let Some(selected) = closest {
            self.select(selected);
            if replace_demo {
                self.entries.remove(0).app.invalidate_session();
                self.selected -= 1;
            }
        } else {
            // Keep the live window and allow another attempt after a file is repaired.
            self.previous = Some(previous);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Source,
        persistence::Store,
        reload_tests::{DocumentFile, app},
    };
    use std::fs;

    #[test]
    fn snapshot_keeps_order_duplicates_and_selection_and_rejects_invalid_index() {
        let file = DocumentFile::new(&serde_json::from_str(crate::DEMO).unwrap());
        let root = file.0.with_extension("session-test");
        let mut first = app(Some(file.0.clone()));
        first.store = Some(Store::at(root.clone()));
        let mut tabs = Tabs::new(first);
        tabs.push(app(None));
        tabs.push(app(Some(file.0.clone())));
        tabs.select(2);
        tabs.active().store = Some(Store::at(root.clone()));
        tabs.save_session().unwrap();
        let mut saved = Session::read(tabs.active()).unwrap().unwrap();
        let file_location = Location::current(Some(&Source::File(file.0.clone())));
        assert!(saved.documents == [file_location.clone(), Location::Demo, file_location]);
        assert_eq!(saved.selected, 2);
        saved.selected = 3;
        fs::write(
            root.join("session.json"),
            serde_json::to_vec(&saved).unwrap(),
        )
        .unwrap();
        assert!(Session::read(tabs.active()).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
