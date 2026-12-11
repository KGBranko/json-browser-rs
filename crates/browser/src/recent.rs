//! Recently opened local files, shared by windows in the same browser profile.
use crate::{App, BrowserBar, NavigationKind, Source, persistence::atomic_write};
use serde_json::json;
use std::{
    error::Error,
    ffi::{OsStr, OsString},
    fs::{self, File},
    io::{ErrorKind, Read},
    path::Path,
};

const LIMIT: usize = 5;
const MAX_BYTES: usize = 1024 * 1024;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn read(root: &Path) -> Result<Vec<OsString>> {
    let file = match File::open(root.join("recent.json")) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        other => other?,
    };
    if !file.metadata()?.is_file() {
        return Err("Expected a regular recent documents file".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        return Err("Recent documents file exceeds 1 MiB".into());
    }
    let entries: Vec<OsString> = serde_json::from_slice(&bytes)?;
    if entries.len() > LIMIT || entries.iter().any(|p| !Path::new(p).is_absolute()) {
        return Err("Invalid recent documents list".into());
    }
    Ok(entries)
}

fn record(root: &Path, path: &OsStr) -> Result<()> {
    fs::create_dir_all(root)?;
    let lock = File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(root.join("recent.lock"))?;
    lock.try_lock()?;
    let mut entries = read(root)?;
    if entries.first().is_some_and(|first| first == path) {
        return Ok(());
    }
    entries.retain(|entry| entry != path);
    entries.insert(0, path.to_owned());
    entries.truncate(LIMIT);
    let bytes = serde_json::to_vec(&entries)?;
    if bytes.len() > MAX_BYTES {
        return Err("Recent documents file exceeds 1 MiB".into());
    }
    Ok(atomic_write(&root.join("recent.json"), &bytes)?)
}

impl BrowserBar {
    pub(crate) fn show_recent(&mut self, visible: bool) {
        self.engine
            .write_state("recentOpen", visible.into())
            .unwrap();
    }
}

impl App {
    pub(crate) fn remember_recent(&self) {
        if let (Some(Source::File(path)), Some(store)) = (&self.source, &self.store)
            && let Err(error) = store
                .root()
                .map_err(Into::into)
                .and_then(|root| record(root, path.as_os_str()))
        {
            eprintln!("Could not save recent documents: {error}");
        }
    }

    pub(crate) fn recent_command(&mut self, command: &str) -> bool {
        if command == "recent-toggle" {
            if self
                .bar
                .engine
                .state("recentOpen")
                .and_then(|v| v.as_bool())
                == Some(true)
            {
                self.bar.show_recent(false);
                return true;
            }
            let entries = self
                .store
                .as_ref()
                .ok_or_else(|| "Recent documents storage unavailable".into())
                .and_then(|s| s.root().map_err(Into::into))
                .and_then(read);
            let (entries, message) = match entries {
                Ok(entries) => (entries, "No recent documents".to_owned()),
                Err(error) => (Vec::new(), error.to_string()),
            };
            let rows: Vec<_> = entries
                .iter()
                .enumerate()
                .map(|(index, path)| {
                    let name = Path::new(path).file_name();
                    let ambiguous = entries
                        .iter()
                        .any(|other| other != path && Path::new(other).file_name() == name);
                    let label = if ambiguous {
                        path.as_os_str()
                    } else {
                        name.unwrap_or(path)
                    };
                    json!({"id":index.to_string(), "label":label.to_string_lossy()})
                })
                .collect();
            self.bar.recent = entries;
            self.bar
                .engine
                .write_state("recentEntries", rows.into())
                .unwrap();
            self.bar
                .engine
                .write_state("recentMessage", message.into())
                .unwrap();
            self.bar.show_bookmarks(false);
            self.bar.show_recent(true);
        } else if let Some(path) = command
            .strip_prefix("recent-open-")
            .and_then(|i| i.parse::<usize>().ok())
            .and_then(|i| self.bar.recent.get(i))
            .cloned()
        {
            self.bar.show_recent(false);
            let result = Source::from_argument(&path).and_then(|source| {
                self.load_document(Some(source), "recent", NavigationKind::Bookmark)
            });
            if let Err(error) = result {
                self.document_error(&path.to_string_lossy(), &error);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reload_tests::DocumentFile;

    #[test]
    fn keeps_five_distinct_files_in_recency_order() {
        let fixture = DocumentFile::new(&json!({}));
        let root = fixture.0.with_extension("recent-test");
        let paths: Vec<_> = (0..6)
            .map(|i| root.join(format!("{i}.json")).into_os_string())
            .collect();
        assert!(read(&root).unwrap().is_empty());
        for path in &paths {
            record(&root, path).unwrap();
        }
        record(&root, &paths[2]).unwrap();
        record(&root, &paths[2]).unwrap();
        let expected = [2, 5, 4, 3, 1].map(|i| paths[i].clone());
        assert_eq!(read(&root).unwrap(), expected);
        fs::remove_dir_all(root).unwrap();
    }
}
