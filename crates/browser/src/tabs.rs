//! Each tab owns a live App. The foreground tab borrows the window, renderer and
//! accessibility adapter. Worker callbacks carry the ID of the tab that issued them.
mod session;
use crate::{App, AppEvent, NavigationKind, Source, load};
use serde_json::json;
use std::{error::Error, mem::swap, path::PathBuf};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy},
    keyboard::{Key, ModifiersState, NamedKey},
    window::WindowId,
};

#[derive(Clone)]
pub struct Events {
    id: u64,
    proxy: EventLoopProxy<AppEvent>,
}

impl From<EventLoopProxy<AppEvent>> for Events {
    fn from(proxy: EventLoopProxy<AppEvent>) -> Self {
        Self { id: 0, proxy }
    }
}

impl Events {
    pub fn send(&self, event: AppEvent) -> bool {
        let event = if self.id == 0 {
            event
        } else {
            AppEvent::Tab(self.id, Box::new(event))
        };
        self.proxy.send_event(event).is_ok()
    }
}

pub enum Command {
    New,
    OpenLink(Source),
    Reopen,
    Restore,
    DismissRestoreNotice,
    Close,
    Step(bool),
    Select(u64),
}

impl Command {
    pub fn from_bar(command: &str) -> Option<Self> {
        match command {
            "tab-new" => Some(Self::New),
            "tab-restore" => Some(Self::Restore),
            "tab-dismiss-restore" => Some(Self::DismissRestoreNotice),
            "tab-close" => Some(Self::Close),
            _ => command
                .strip_prefix("tab-select-")?
                .parse()
                .ok()
                .map(Self::Select),
        }
    }

    pub fn shortcut(key: &Key, modifiers: ModifiersState) -> Option<Self> {
        if !(modifiers.control_key() || modifiers.super_key()) || modifiers.alt_key() {
            return None;
        }
        match key {
            Key::Named(NamedKey::Tab) => Some(Self::Step(modifiers.shift_key())),
            Key::Character(c) if c.eq_ignore_ascii_case("t") => Some(if modifiers.shift_key() {
                Self::Reopen
            } else {
                Self::New
            }),
            Key::Character(c) if !modifiers.shift_key() && c.eq_ignore_ascii_case("w") => {
                Some(Self::Close)
            }
            _ => None,
        }
    }
}

struct Tab {
    id: u64,
    app: App,
    generation: u64,
}

pub struct Tabs {
    entries: Vec<Tab>,
    selected: usize,
    next_id: u64,
    previous: Option<session::Session>,
    restore_notice: String,
    dropped_files: Vec<PathBuf>,
    last_closed: Option<(usize, Tab)>,
}

impl Tabs {
    pub fn new(app: App) -> Self {
        let (previous, restore_notice) = match session::Session::read(&app) {
            Ok(previous) => (previous, String::new()),
            Err(error) => (
                None,
                format!("Could not read the previous session: {error}"),
            ),
        };
        let mut tabs = Self {
            entries: vec![Tab {
                id: 0,
                generation: app.document_generation,
                app,
            }],
            selected: 0,
            next_id: 1,
            previous,
            restore_notice,
            dropped_files: Vec::new(),
            last_closed: None,
        };
        tabs.update_strip();
        tabs
    }

    pub fn active(&mut self) -> &mut App {
        &mut self.entries[self.selected].app
    }

    fn update_strip(&mut self) {
        // Keep the strip usable in a small window. Selecting a neighbor reveals
        // the next tab in that direction; the keyboard cycles across all tabs.
        let first = self.selected.saturating_sub(1);
        let end = (self.selected + 2).min(self.entries.len());
        let mut rows = Vec::new();
        for i in first..end {
            let tab = &self.entries[i];
            let title: String = tab
                .app
                .engine
                .title
                .chars()
                .filter(|c| json_browser_protocol::is_input_character(*c))
                .take(24)
                .collect();
            rows.push(json!({
                "id": tab.id.to_string(),
                "label": format!("{}. {title}", i + 1),
                "active": i == self.selected,
            }));
        }
        let can_restore = self.previous.is_some();
        let notice = self.restore_notice.clone();
        let app = self.active();
        for (key, value) in [
            ("canRestore", can_restore.into()),
            ("hasRestoreNotice", (!notice.is_empty()).into()),
            ("restoreNotice", notice.into()),
        ] {
            app.bar
                .engine
                .write_state(key, value)
                .expect("session controls");
        }
        app.bar
            .engine
            .write_state("tabStrip", true.into())
            .expect("browser tab strip");
        app.bar
            .engine
            .write_state("tabs", rows.into())
            .expect("browser tab list");
        app.request_redraw();
    }

    fn select(&mut self, index: usize) {
        if self.selected == index {
            return;
        }
        let [old, new] = self
            .entries
            .get_disjoint_mut([self.selected, index])
            .expect("two live tabs");
        let (old, new) = (&mut old.app, &mut new.app);
        let modifiers = old.view.input.modifiers;
        let position = old.pointer.position;
        let _ = old.flush_persistence();
        old.clear_input();
        old.view.select_popup = None;
        old.bar.show_bookmarks(false);
        old.bar.show_recent(false);
        if old.bar.inspector.is_some() {
            old.bar.show_inspector(false);
            new.bar.show_inspector(true);
        }
        new.native = old.native.take();
        swap(&mut new.renderer, &mut old.renderer);
        swap(&mut new.clipboard, &mut old.clipboard);
        swap(&mut new.accessibility, &mut old.accessibility);
        // Preserve the adapter's monotonic ID counter. Old actions cannot target
        // a node in the incoming document, even if its runtime ID happens to match.
        new.accessibility.tree.ids.clear();
        new.accessibility.tree.reset();
        new.pointer.position = position;
        new.view.input.modifiers = modifiers;
        new.bar.view.input.modifiers = modifiers;
        new.update_title();
        self.selected = index;
    }

    fn next_tab_events(&self) -> Result<Events, Box<dyn Error>> {
        let proxy = self.entries[self.selected]
            .app
            .accessibility
            .proxy
            .clone()
            .ok_or("tab window unavailable")?;
        Ok(Events {
            id: self.next_id,
            proxy,
        })
    }

    fn create_tab(
        &self,
        source: Option<Source>,
        kind: NavigationKind,
    ) -> Result<App, Box<dyn Error>> {
        let events = self.next_tab_events()?;
        if source.as_ref().is_some_and(|s| s.url().is_some()) {
            let mut app = App::new(load(None)?, None, events)?;
            app.load_document(source, "open tab", kind)?;
            return Ok(app);
        }
        let path = match &source {
            Some(Source::File(path)) => Some(path.as_path()),
            _ => None,
        };
        App::new(load(path)?, source, events)
    }

    fn push(&mut self, app: App) {
        self.insert_tab(self.entries.len(), app);
    }

    fn insert_tab(&mut self, index: usize, app: App) {
        app.remember_recent();
        let id = self.next_id;
        self.next_id += 1;
        self.entries.insert(
            index,
            Tab {
                id,
                generation: app.document_generation,
                app,
            },
        );
    }

    fn finish_file_drop(&mut self) {
        let files = std::mem::take(&mut self.dropped_files);
        let path = match files.as_slice() {
            [] => return,
            [path] => path,
            _ => {
                self.active()
                    .document_error("File drop", &"Drop one JSON file at a time.");
                return;
            }
        };
        let result = (|| {
            if !std::fs::metadata(path)?.is_file() {
                return Err("Drop a regular JSON file.".into());
            }
            self.create_tab(
                Some(Source::File(std::path::absolute(path)?)),
                NavigationKind::Push,
            )
        })();
        match result {
            Ok(app) => {
                self.push(app);
                self.select(self.entries.len() - 1);
                self.update_strip();
            }
            Err(error) => self
                .active()
                .document_error(&path.to_string_lossy(), &error),
        }
    }

    // Returns true only when the user closes the last tab.
    fn command(&mut self, command: Command) -> Result<bool, Box<dyn Error>> {
        match command {
            Command::OpenLink(source) => {
                let label = source.label();
                match self.create_tab(Some(source), NavigationKind::Initial) {
                    Ok(app) => self.insert_tab(self.selected + 1, app),
                    Err(error) => self.active().document_error(&label, &error),
                }
            }
            Command::New => {
                let app = self.create_tab(None, NavigationKind::Push)?;
                self.push(app);
                self.select(self.entries.len() - 1);
                let app = self.active();
                app.prepare()?;
                app.bar_focus = true;
                app.bar
                    .view
                    .set_focus(&app.bar.engine, app.bar.engine.find("address"), true);
            }
            Command::Restore => self.restore_previous(),
            Command::Reopen => {
                let Some((index, mut tab)) = self.last_closed.take() else {
                    return Ok(false);
                };
                // Retain the undo slot on failure. Old worker messages cannot
                // reach the reopened tab because it receives a fresh ID.
                if let Err(error) = self
                    .next_tab_events()
                    .and_then(|events| tab.app.connect_loaders(events))
                {
                    self.last_closed = Some((index, tab));
                    return Err(error);
                }
                tab.id = self.next_id;
                self.next_id += 1;
                let index = index.min(self.entries.len());
                if let Some(watch) = &mut tab.app.watch {
                    watch.acknowledge(tab.app.source.as_ref());
                }
                self.entries.insert(index, tab);
                if self.selected >= index {
                    self.selected += 1;
                }
                self.select(index);
            }
            Command::DismissRestoreNotice => self.restore_notice.clear(),
            Command::Select(id) => {
                if let Some(index) = self.entries.iter().position(|tab| tab.id == id) {
                    self.select(index);
                }
            }
            Command::Step(reverse) => {
                let count = self.entries.len();
                self.select((self.selected + if reverse { count - 1 } else { 1 }) % count);
            }
            Command::Close => {
                self.active().flush_persistence()?;
                if self.entries.len() == 1 {
                    return Ok(true);
                }
                let closed = self.selected;
                let neighbor = if closed + 1 == self.entries.len() {
                    closed - 1
                } else {
                    closed + 1
                };
                self.select(neighbor);
                let mut removed = self.entries.remove(closed);
                removed.app.park_closed_tab();
                self.last_closed = Some((closed, removed));
                self.selected = if neighbor > closed {
                    neighbor - 1
                } else {
                    neighbor
                };
            }
        }
        self.update_strip();
        Ok(false)
    }

    fn deliver(&mut self, event: AppEvent) {
        let (id, event) = match event {
            AppEvent::Tab(id, event) => (id, *event),
            AppEvent::Accessibility(_) => (self.entries[self.selected].id, event),
            event => (0, event),
        };
        if let Some(tab) = self.entries.iter_mut().find(|tab| tab.id == id) {
            tab.app.handle_event(event);
        }
    }

    fn dispatch_command(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(command) = self.active().tab_command.take() {
            match self.command(command) {
                Ok(true) => event_loop.exit(),
                Ok(false) => {}
                Err(e) => self.active().report_load_error("tabs", e),
            }
        }
    }
}

impl App {
    fn park_closed_tab(&mut self) {
        if self.pending_load.is_some() {
            self.load_status = None;
            self.clear_document_feedback();
        }
        if let Some((generation, id)) = self.api_busy
            && generation == self.document_generation
        {
            let _ = self
                .engine
                .complete_application_request(id, Err("Request cancelled when tab closed".into()));
        }
        if self.image_busy.is_some() {
            self.view.images.retry_loading();
        }
        #[cfg(feature = "component-pilot")]
        if let Some(session) = &self.pilot {
            for root in session.entries.iter().filter_map(|entry| entry.root) {
                let _ = self.engine.remove_subtree(root);
            }
        }
        #[cfg(feature = "ex2")]
        if let Some(instance) = self.ex2.as_ref().and_then(|grant| grant.instance.as_ref()) {
            let _ = self.engine.remove_component(instance);
        }
        self.invalidate_session();
        self.loader = None;
        #[cfg(feature = "ex1")]
        {
            self.calculation_worker = None;
            self.calculation_status = None;
        }
        #[cfg(feature = "ex2")]
        {
            self.component_worker = None;
        }
        #[cfg(feature = "component-pilot")]
        self.pilot_status();
    }
}

impl ApplicationHandler<AppEvent> for Tabs {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.active().resumed(event_loop);
    }
    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        self.active().suspended(event_loop);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window: WindowId, event: WindowEvent) {
        if let WindowEvent::DroppedFile(path) = event {
            // Explorer supplies one event per file in the drop. Two paths suffice
            // to reject a multi-file gesture before opening any document.
            if self.dropped_files.len() < 2
                && self
                    .active()
                    .native
                    .as_ref()
                    .is_some_and(|n| n.window.id() == window)
            {
                self.dropped_files.push(path);
            }
            return;
        }
        self.active().window_event(event_loop, window, event);
        self.dispatch_command(event_loop);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvent) {
        self.deliver(event);
        self.dispatch_command(event_loop);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.finish_file_drop();
        let mut changed = false;
        let next = self
            .entries
            .iter_mut()
            .filter_map(|tab| {
                let next = tab.app.next_wake();
                if tab.generation != tab.app.document_generation {
                    tab.generation = tab.app.document_generation;
                    changed = true;
                }
                next
            })
            .min();
        if changed {
            self.update_strip();
        }
        event_loop.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        if self.active().error.is_none()
            && let Err(error) = self.save_session()
        {
            eprintln!("Could not save browser session: {error}");
        }
        for tab in &mut self.entries {
            tab.app.exiting(event_loop);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        DEMO, Source,
        browser::{NavigationKind, PendingLoad},
        loader::LoadEvent,
        reload_tests,
    };

    impl Tabs {
        fn insert(&mut self, app: App) {
            self.push(app);
            self.select(self.entries.len() - 1);
        }
    }

    #[test]
    fn closing_again_replaces_the_undo_slot_and_reopen_failure_preserves_it() {
        let mut tabs = Tabs::new(reload_tests::app(None));
        tabs.insert(reload_tests::app(None));
        tabs.insert(reload_tests::app(None));
        tabs.command(Command::Close).unwrap();
        assert_eq!(tabs.last_closed.as_ref().unwrap().1.id, 2);
        tabs.active().engine.write_state("count", json!(7)).unwrap();
        tabs.command(Command::Close).unwrap();
        // Headless tabs have no native event proxy to reconnect the loaders.
        assert!(tabs.command(Command::Reopen).is_err());
        let (position, tab) = tabs.last_closed.as_ref().unwrap();
        assert_eq!((*position, tab.id), (1, 1));
        assert_eq!(tab.app.engine.state("count"), Some(&json!(7)));
        assert_eq!(tabs.entries.len(), 1);
        assert_eq!(tabs.active().engine.state("count"), Some(&json!(0)));
    }

    #[test]
    fn multi_file_drop_rejects_the_whole_batch_and_keeps_the_live_document() {
        let mut tabs = Tabs::new(reload_tests::app(None));
        tabs.active().engine.write_state("count", json!(5)).unwrap();
        let generation = tabs.active().document_generation;
        tabs.dropped_files = vec!["first.json".into(), "second.json".into()];
        tabs.finish_file_drop();
        assert!(tabs.dropped_files.is_empty());
        assert_eq!(tabs.entries.len(), 1);
        assert_eq!(tabs.active().document_generation, generation);
        assert_eq!(tabs.active().engine.state("count"), Some(&json!(5)));
        assert!(
            tabs.active()
                .bar
                .feedback
                .details(None)
                .unwrap()
                .contains("one JSON file")
        );
    }

    #[test]
    fn late_loads_only_reach_the_tab_that_requested_them() {
        let source = Source::https("https://example.com/doc.json").unwrap();
        let waiting = || {
            let mut app = reload_tests::app(None);
            app.pending_load = Some(PendingLoad {
                id: 1,
                source: source.clone(),
                kind: NavigationKind::Push,
            });
            app
        };
        let loaded = || {
            AppEvent::Document(Box::new(LoadEvent {
                font_files: Default::default(),
                id: 1,
                result: json_browser_protocol::parse(DEMO, "tab test").map_err(|e| e.to_string()),
            }))
        };
        let mut tabs = Tabs::new(waiting());
        tabs.insert(waiting());
        // Both tabs have the same local request ID. Completing the first while
        // the second is visible must only advance the first tab's history.
        tabs.deliver(loaded());
        assert!(tabs.active().pending_load.is_some());
        assert_eq!(tabs.active().history.entries.len(), 1);
        tabs.command(Command::Select(0)).unwrap();
        assert_eq!(tabs.active().source.as_ref(), Some(&source));
        assert_eq!(tabs.active().history.entries.len(), 2);
        tabs.command(Command::Step(false)).unwrap();
        tabs.command(Command::Close).unwrap();
        tabs.insert(waiting());
        tabs.deliver(AppEvent::Tab(1, Box::new(loaded())));
        assert!(tabs.active().pending_load.is_some());
        tabs.deliver(AppEvent::Tab(2, Box::new(loaded())));
        assert!(tabs.active().pending_load.is_none());
        assert_eq!(tabs.active().source.as_ref(), Some(&source));
    }

    #[test]
    fn switching_preserves_live_edits_scroll_and_history() {
        let mut doc = serde_json::from_str::<serde_json::Value>(include_str!(
            "../../../examples/inputs.json"
        ))
        .unwrap();
        let paragraphs = doc["root"]["children"].as_array_mut().unwrap();
        for _ in 0..30 {
            paragraphs.push(json!({"type":"text","text":"Scroll content"}));
        }
        let file = reload_tests::DocumentFile::new(&doc);
        let mut tabs = Tabs::new(reload_tests::app(None));
        let a = tabs.active();
        a.navigate(file.0.to_str().unwrap()).unwrap();
        a.sync_views(420.0, 340.0).unwrap();
        let field = a.engine.find("name").unwrap();
        a.engine.edit_text(field, "Alpha".into()).unwrap();
        assert!(a.view.scroll_by(120.0));
        let before = a.view.scroll_y();
        let generation = a.document_generation;
        tabs.insert(reload_tests::app(Some(file.0.clone())));
        let b = tabs.active();
        b.engine
            .edit_text(b.engine.find("name").unwrap(), "Beta".into())
            .unwrap();
        tabs.command(Command::Select(0)).unwrap();
        let a = tabs.active();
        assert_eq!(a.engine.node(field).unwrap().text.as_deref(), Some("Alpha"));
        assert_eq!(a.view.scroll_y(), before);
        assert_eq!(a.document_generation, generation);
        assert_eq!(a.history.entries.len(), 2);
        tabs.command(Command::Close).unwrap();
        assert_eq!(tabs.active().engine.state("name"), Some(&json!("Beta")));
        assert_eq!(tabs.active().history.entries.len(), 1);
        assert!(tabs.command(Command::Close).unwrap());
    }
}
