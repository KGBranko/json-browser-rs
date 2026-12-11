//! Host-gesture-only local file selection; never reachable from application JSON.
use crate::{App, AppEvent, Source};
use std::path::PathBuf;
use winit::keyboard::{Key, ModifiersState};

#[derive(Default)]
pub struct Picker {
    pub proxy: Option<crate::tabs::Events>,
    next_id: u64,
    pending: Option<Pending>,
}

#[derive(Clone, Copy)]
struct Pending {
    id: u64,
    load_id: u64,
    generation: u64,
}

pub struct Selection {
    pub id: u64,
    pub path: Option<PathBuf>,
}

impl Picker {
    pub(crate) fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    fn begin(&mut self, load_id: u64, generation: u64) -> Result<Option<u64>, &'static str> {
        if self.pending.is_some() {
            return Ok(None);
        }
        self.next_id = self
            .next_id
            .checked_add(1)
            .ok_or("file picker IDs exhausted")?;
        self.pending = Some(Pending {
            id: self.next_id,
            load_id,
            generation,
        });
        Ok(Some(self.next_id))
    }

    pub fn close(&mut self) {
        self.pending = None;
        self.proxy = None;
    }
}

pub fn is_open_shortcut(key: &Key, modifiers: ModifiersState) -> bool {
    matches!(key, Key::Character(c) if c.eq_ignore_ascii_case("o"))
        && (modifiers.control_key() || modifiers.super_key())
        && !modifiers.alt_key()
        && !modifiers.shift_key()
}

impl App {
    pub(crate) fn request_open_file(&mut self) -> Result<bool, Box<dyn std::error::Error>> {
        if self.bar.picker.pending.is_some() {
            return Ok(false);
        }
        let native = self
            .native
            .as_ref()
            .ok_or("file picker requires a native window")?;
        let proxy = self
            .bar
            .picker
            .proxy
            .clone()
            .ok_or("file picker is unavailable")?;
        let mut dialog = rfd::FileDialog::new()
            .set_title("Open JSON application")
            .add_filter("JSON applications", &["json"])
            .add_filter("All files", &["*"])
            .set_parent(native.window.as_ref());
        if let Some(Source::File(path)) = &self.source
            && let Some(directory) = path.parent()
        {
            dialog = dialog.set_directory(directory);
        }
        let Some(id) = self
            .bar
            .picker
            .begin(self.load_id, self.document_generation)?
        else {
            return Ok(false);
        };
        if let Err(error) = std::thread::Builder::new()
            .name("json-file-picker".into())
            .spawn(move || {
                let path = dialog.pick_file();
                proxy.send(AppEvent::FilePicked(Selection { id, path }));
            })
        {
            self.bar.picker.pending = None;
            return Err(error.into());
        }
        Ok(true)
    }

    pub(crate) fn finish_file_selection(&mut self, selection: Selection) -> bool {
        let Some(pending) = self.bar.picker.pending else {
            return false;
        };
        if selection.id != pending.id {
            return false;
        }
        self.bar.picker.pending = None;
        if pending.load_id != self.load_id || pending.generation != self.document_generation {
            return false;
        }
        let Some(path) = selection.path else {
            return false; // Cancellation leaves even the current address edit untouched.
        };
        let result = self.open_argument(path.as_os_str(), "open file");
        if let Err(error) = result {
            self.report_load_error("open file", error);
        }
        true
    }

    pub(crate) fn open_file(&mut self) -> bool {
        match self.request_open_file() {
            Ok(changed) => changed,
            Err(error) => {
                self.report_load_error("open file", error);
                false
            }
        }
    }
}

#[cfg(test)]
#[path = "file_picker_tests.rs"]
mod tests;
