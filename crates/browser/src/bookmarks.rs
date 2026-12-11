//! Browser-owned shortcuts to document locations.
use crate::{App, BrowserBar, NavigationKind, persistence::atomic_write, source::Location};
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fs::{self, File},
    io::{ErrorKind, Read},
    path::Path,
};

const MAX_BOOKMARKS: usize = 128;
const MAX_BYTES: usize = 1024 * 1024;
const NAME_CHARS: usize = 128;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Bookmark {
    name: String,
    location: Location,
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name.chars().count() <= NAME_CHARS
        && name.chars().all(json_browser_protocol::is_input_character)
}

fn read_list(path: &Path) -> Result<Vec<Bookmark>> {
    let file = match File::open(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        result => result?,
    };
    if !file.metadata()?.is_file() {
        return Err("Expected a regular bookmark file".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        return Err("Bookmark file exceeds 1 MiB".into());
    }
    let entries: Vec<Bookmark> = serde_json::from_slice(&bytes)?;
    if entries.len() > MAX_BOOKMARKS || entries.iter().any(|e| !valid_name(&e.name)) {
        return Err("Invalid bookmark count or name".into());
    }
    Ok(entries)
}

#[derive(Default)]
pub(crate) struct Panel {
    entries: Vec<Bookmark>,
    index: usize,
}

impl Panel {
    fn selected(&self) -> Result<&Bookmark> {
        self.entries
            .get(self.index)
            .ok_or_else(|| "Choose a bookmark first".into())
    }

    // Re-read under a separate lock so two browser windows can edit different entries.
    fn edit(
        &mut self,
        root: &Path,
        change: impl FnOnce(&mut Vec<Bookmark>) -> Result<usize>,
    ) -> Result<()> {
        fs::create_dir_all(root)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(root.join("bookmarks.lock"))?;
        lock.try_lock()?;
        let path = root.join("bookmarks.json");
        let mut entries = read_list(&path)?;
        let index = change(&mut entries)?;
        let bytes = serde_json::to_vec(&entries)?;
        if bytes.len() > MAX_BYTES {
            return Err("Bookmark file exceeds 1 MiB".into());
        }
        atomic_write(&path, &bytes)?;
        self.index = index.min(entries.len().saturating_sub(1));
        self.entries = entries;
        Ok(())
    }
}

impl BrowserBar {
    pub(crate) fn show_bookmarks(&mut self, visible: bool) {
        self.engine
            .write_state("bookmarksOpen", visible.into())
            .unwrap();
    }

    fn present_bookmark(&mut self) {
        let Panel { entries, index } = &self.bookmarks;
        let selected = entries.get(*index);
        let status = selected.map_or_else(
            || "No bookmarks".into(),
            |entry| {
                let label = entry.location.label();
                let mut short: String = label.chars().take(80).collect();
                if short.len() < label.len() {
                    short.push('…');
                }
                format!("{} of {} · {short}", index + 1, entries.len())
            },
        );
        for (key, value) in [
            ("bookmarkName", selected.map_or("", |e| &e.name).into()),
            ("bookmarkSelected", selected.is_some().into()),
            ("bookmarkPrevious", (*index > 0).into()),
            ("bookmarkNext", (*index + 1 < entries.len()).into()),
            ("bookmarkStatus", status.into()),
        ] {
            self.engine.write_state(key, value).unwrap();
        }
    }
}

impl App {
    pub(crate) fn bookmark_command(&mut self, command: &str) -> bool {
        if command == "bookmark-toggle"
            && self
                .bar
                .engine
                .state("bookmarksOpen")
                .and_then(|v| v.as_bool())
                == Some(true)
        {
            self.bar.show_bookmarks(false);
            return true;
        }
        self.bar.show_bookmarks(true);
        self.bar.show_recent(false);
        if let Err(e) = self.apply_bookmark(command) {
            self.bar
                .engine
                .write_state("bookmarkStatus", e.to_string().into())
                .unwrap();
        }
        true
    }

    fn apply_bookmark(&mut self, command: &str) -> Result<()> {
        let root = self
            .store
            .as_ref()
            .ok_or("Bookmark storage unavailable")?
            .root()?;
        let panel = &mut self.bar.bookmarks;
        match command {
            "bookmark-toggle" => {
                panel.entries = read_list(&root.join("bookmarks.json"))?;
                panel.index = panel.index.min(panel.entries.len().saturating_sub(1));
            }
            "bookmark-save" => {
                let location = Location::current(self.source.as_ref());
                let name: String = self
                    .engine
                    .title
                    .trim()
                    .chars()
                    .filter(|&c| json_browser_protocol::is_input_character(c))
                    .take(NAME_CHARS)
                    .collect();
                panel.edit(root, |entries| {
                    if let Some(i) = entries.iter().position(|e| e.location == location) {
                        return Ok(i);
                    }
                    if entries.len() >= MAX_BOOKMARKS {
                        return Err("Bookmark limit reached (128)".into());
                    }
                    entries.push(Bookmark {
                        name: if name.trim().is_empty() {
                            "Untitled".into()
                        } else {
                            name
                        },
                        location,
                    });
                    Ok(entries.len() - 1)
                })?;
            }
            "bookmark-previous" => panel.index = panel.index.saturating_sub(1),
            "bookmark-next" if panel.index + 1 < panel.entries.len() => panel.index += 1,
            "bookmark-rename" | "bookmark-remove" => {
                let location = panel.selected()?.location.clone();
                let name = self
                    .bar
                    .engine
                    .state("bookmarkName")
                    .and_then(|v| v.as_str())
                    .unwrap()
                    .trim();
                panel.edit(root, |entries| {
                    let index = entries.iter().position(|e| e.location == location).ok_or(
                        "Bookmark was removed in another window. Reopen Bookmarks to refresh.",
                    )?;
                    if command == "bookmark-remove" {
                        entries.remove(index);
                    } else {
                        if !valid_name(name) {
                            return Err("Enter a bookmark name of 1 to 128 characters".into());
                        }
                        entries[index].name = name.into();
                    }
                    Ok(index)
                })?;
            }
            "bookmark-open" => {
                let source = panel.selected()?.location.source(&self.development)?;
                self.load_document(source, "bookmark", NavigationKind::Bookmark)?;
                return Ok(());
            }
            _ => return Ok(()),
        }
        self.bar.present_bookmark();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Source, development,
        persistence::Store,
        reload_tests::{DocumentFile, app},
    };
    use serde_json::json;
    use winit::{
        event::ElementState,
        keyboard::{Key, ModifiersState},
    };

    fn click(app: &mut App, button: &str) {
        app.bar
            .engine
            .click(app.bar.engine.find(button).unwrap())
            .unwrap();
        assert!(app.handle_bar_command());
    }

    #[test]
    fn chrome_saves_committed_location_and_reopens_after_restart() {
        let file = DocumentFile::new(&json!({"version":1,"title":"Journal","state":{},
            "root":{"type":"text","text":"Local journal"}}));
        let root = file.0.with_extension("bookmarks-test");
        let mut first = app(Some(file.0.clone()));
        first.store = Some(Store::at(root.clone()));
        first
            .bar
            .engine
            .write_state("address", "unsubmitted.json".into())
            .unwrap();
        first.view.input.modifiers = ModifiersState::CONTROL;
        assert!(first.keyboard_input(
            &Key::Character("d".into()),
            None,
            ElementState::Pressed,
            false
        ));
        assert_eq!(first.bar.bookmarks.selected().unwrap().name, "Journal");
        for width in [240.0, 720.0] {
            first.sync_views(width, 420.0).unwrap();
            for id in [
                "bookmarks",
                "bookmark-name",
                "bookmark-open",
                "bookmark-rename",
                "bookmark-remove",
            ] {
                let rect = first.bar.view.rects[&first.bar.engine.find(id).unwrap()];
                assert!(
                    rect.width() > 0.0 && rect.x1 <= f64::from(width) + 0.01,
                    "{id} {width} {rect:?}"
                );
            }
        }
        first
            .bar
            .engine
            .write_state("bookmarkName", "My reading".into())
            .unwrap();
        click(&mut first, "bookmark-rename");
        click(&mut first, "bookmark-save");
        assert_eq!(first.bar.bookmarks.entries.len(), 1);
        assert_eq!(first.bar.bookmarks.selected().unwrap().name, "My reading");
        let mut second = app(None);
        second.store = Some(Store::at(root.clone()));
        click(&mut second, "bookmarks");
        assert_eq!(second.bar.bookmarks.selected().unwrap().name, "My reading");
        click(&mut second, "bookmark-save"); // Embedded demo is a separate location.
        click(&mut second, "bookmark-previous");
        click(&mut second, "bookmark-open");
        assert_eq!(second.source, Some(Source::File(file.0.clone())));
        assert_eq!(second.history.position, 1);
        click(&mut second, "bookmarks");
        click(&mut second, "bookmark-remove");
        assert_eq!(second.bar.bookmarks.entries.len(), 1);
        assert!(matches!(
            second.bar.bookmarks.selected().unwrap().location,
            Location::Demo
        ));
        // A stale first window must preserve the newer window's changes.
        click(&mut first, "bookmark-rename");
        assert!(
            first
                .bar
                .engine
                .state("bookmarkStatus")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("removed")
        );
        assert_eq!(read_list(&root.join("bookmarks.json")).unwrap().len(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejected_bookmarks_preserve_the_live_document_and_existing_file() {
        let file = DocumentFile::new(&json!({"version":1,"title":"Live","state":{},
            "root":{"type":"text","text":"Live"}}));
        let root = file.0.with_extension("bookmarks-test");
        let mut window = app(Some(file.0.clone()));
        window.store = Some(Store::at(root.clone()));
        window.bookmark_command("bookmark-save");
        let generation = window.document_generation;
        file.write("malformed");
        click(&mut window, "bookmark-open");
        assert_eq!(window.document_generation, generation);
        assert_eq!(window.history.position, 0);
        window
            .bar
            .engine
            .write_state("bookmarkName", " ".into())
            .unwrap();
        click(&mut window, "bookmark-rename");
        assert_eq!(window.bar.bookmarks.selected().unwrap().name, "Live");
        let path = root.join("bookmarks.json");
        fs::write(&path, "broken").unwrap();
        click(&mut window, "bookmark-remove");
        assert_eq!(fs::read_to_string(path).unwrap(), "broken");
        fs::remove_dir_all(root).unwrap();
        let off = development::Session::Off;
        assert!(Location::File("relative.json".into()).source(&off).is_err());
        let url = "https://example.com/doc.json?q=1";
        assert_eq!(
            Location::Url(url.into()).source(&off).unwrap(),
            Some(Source::https(url).unwrap())
        );
        let loopback = development::starting_source("http://127.0.0.1:8080/doc").unwrap();
        let bookmark = Location::current(Some(&loopback));
        assert!(bookmark.source(&off).is_err());
        let active =
            development::Session::Active(development::Origin::of(loopback.url().unwrap()).unwrap());
        assert_eq!(bookmark.source(&active).unwrap(), Some(loopback));
        assert!(
            Location::Url("http://127.0.0.1:8081/other".into())
                .source(&active)
                .is_err()
        );
    }

    #[cfg(feature = "ex1")]
    #[test]
    fn opening_the_same_bookmarked_file_drops_its_explicit_extension_grant() {
        let (mut window, file, _module, events) = crate::ex1_tests::configured();
        crate::ex1_tests::open(&mut window, &file, &events);
        assert!(window.ex1.is_some());
        let root = file.0.with_extension("bookmarks-test");
        window.store = Some(Store::at(root.clone()));
        window.bookmark_command("bookmark-save");
        let generation = window.document_generation;
        click(&mut window, "bookmark-open");
        // This document requires an EX1 grant. Ordinary validation rejects it,
        // preserving the already-running instance on a failed navigation.
        assert_eq!(window.document_generation, generation);
        assert!(window.ex1.is_some());
        assert!(window.pending_load.is_none());
        assert!(
            window
                .bar
                .feedback
                .details(window.source.as_ref())
                .unwrap()
                .contains("authorization")
        );
        file.write(crate::DEMO);
        click(&mut window, "bookmark-open");
        assert_eq!(window.document_generation, generation + 1);
        assert!(window.ex1.is_none());
        assert!(window.pending_load.is_none());
        assert_eq!(window.source, Some(Source::File(file.0.clone())));
        fs::remove_dir_all(root).unwrap();
    }
}
