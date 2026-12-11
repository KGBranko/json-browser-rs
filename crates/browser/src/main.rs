mod accessibility;
#[cfg(test)]
mod accessibility_tests;
mod api;
mod bookmarks;
mod clipboard;
mod confirmation;
mod development;
#[cfg(test)]
mod development_tests;
mod document_check;
#[cfg(feature = "ex1")]
mod ex1;
#[cfg(all(test, feature = "ex1"))]
mod ex1_tests;
#[cfg(feature = "ex1")]
mod ex1_worker;
#[cfg(feature = "ex2")]
mod ex2;
#[cfg(all(test, feature = "ex2"))]
mod ex2_package_tests;
#[cfg(all(test, feature = "ex2"))]
mod ex2_signed_package_tests;
#[cfg(all(test, feature = "ex2"))]
mod ex2_tests;
#[cfg(feature = "ex2")]
mod ex2_worker;
#[cfg(all(test, feature = "ex4"))]
mod ex4_package_tests;
#[cfg(all(test, feature = "ex4"))]
mod ex4_signed_package_tests;
mod external;
mod file_picker;
mod find;
mod fonts;
#[cfg(test)]
mod https_tests;
mod images;
mod input;
mod inspector;
mod last_action;
mod load_feedback;
mod loader;
#[cfg(any(feature = "ex1", feature = "ex2"))]
mod local_package;
#[cfg(all(test, feature = "ex1"))]
mod local_package_tests;
#[cfg(test)]
mod navigation_tests;
mod package_check;
mod persistence;
#[cfg(feature = "component-pilot")]
mod pilot;
#[cfg(feature = "component-pilot")]
mod pilot_worker;
mod recent;
#[cfg(test)]
mod reload_tests;
mod render;
#[cfg(all(test, feature = "ex1"))]
mod signed_package_tests;
mod source;
mod svg;
mod tabs;
#[cfg(test)]
mod tests;
mod undo;
mod view;
mod watch;

use browser::{BrowserBar, History, NavigationKind, PendingLoad};
use json_browser_engine::Engine;
use loader::{DocumentLoader, LoadEvent};
use render::{CpuBackend, Layer};
use source::{Source, resolve_navigation};
#[cfg(test)]
use std::path::PathBuf;
use std::{error::Error, num::NonZeroU32, rc::Rc};
use view::{PointerInput, View};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, ModifiersState, NamedKey},
    window::{CursorIcon, Window, WindowId},
};
const DEMO: &str = include_str!("../../../examples/hello.json");
const SCROLL_LINE_PIXELS: f64 = 40.0;

fn read_document(
    path: Option<&std::path::Path>,
) -> Result<json_browser_protocol::Document, Box<dyn Error>> {
    let document = if let Some(path) = path {
        let json = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        json_browser_protocol::parse(&json, &path.display().to_string())?
    } else {
        json_browser_protocol::parse(DEMO, "embedded hello.json")?
    };
    Ok(document)
}
fn load(path: Option<&std::path::Path>) -> Result<Engine, Box<dyn Error>> {
    Ok(Engine::new(read_document(path)?)?)
}
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let Some(status) = document_check::run(&args) {
        std::process::exit(status);
    }
    if let Some(status) = package_check::run(&args) {
        std::process::exit(status);
    }
    if let Err(error) = run(args) {
        eprintln!("JSON Browser: {error}");
        std::process::exit(1);
    }
}
fn startup_source(args: Vec<std::ffi::OsString>) -> Result<Option<Source>, Box<dyn Error>> {
    if args.len() > 1 {
        return Err("usage: json-browser [local-document.json | https://host/app.json]".into());
    }
    // Keep the lexical absolute path: replacing the file must not change its source.
    args.first()
        .map(|argument| Source::from_argument(argument))
        .transpose()
}
fn run(mut args: Vec<std::ffi::OsString>) -> Result<(), Box<dyn Error>> {
    let watch = watch::FileWatch::from_args(&args)?;
    if watch.is_some() {
        args.remove(0);
    }
    let (args, development_source) = if args.first().is_some_and(|arg| arg == "--dev-loopback") {
        if args.len() != 2 {
            return Err("usage: json-browser --dev-loopback http://127.0.0.1:8080/app.json".into());
        }
        let text = args[1].to_str().ok_or("development URL must be Unicode")?;
        (Vec::new(), Some(development::starting_source(text)?))
    } else {
        (args, None)
    };
    #[cfg(feature = "component-pilot")]
    let (args, pilot_grant) = pilot::launch(args)?;
    #[cfg(feature = "ex2")]
    let (args, component_grant) = ex2::launch(args)?;
    #[cfg(feature = "ex1")]
    let (source, grant) = ex1::launch(args)?;
    #[cfg(not(feature = "ex1"))]
    let source = startup_source(args)?;
    let development = development_source
        .clone()
        .map_or_else(development::Session::default, development::Session::Launch);
    let source = development_source.or(source);
    let initial_source = source
        .as_ref()
        .filter(|source| {
            #[cfg(feature = "ex2")]
            if component_grant.is_some() {
                return false;
            }
            #[cfg(feature = "ex1")]
            if grant.is_some() {
                return false;
            }
            matches!(source, Source::File(_))
        })
        .cloned();
    let path = match &initial_source {
        Some(Source::File(path)) => Some(path.as_path()),
        _ => None,
    };
    let (engine, startup_error) = match load(path) {
        Ok(engine) => (engine, None),
        Err(error) if watch.is_some() => {
            // Keep the launch address for Refresh and the watcher. The waiting
            // page has no persistent state or actions belonging to that address.
            let waiting = json_browser_protocol::parse(
                r#"{"version":1,"title":"Waiting for document","root":{"type":"text","text":"Fix the file and save to retry."}}"#,
                "watch startup",
            )?;
            (Engine::new(waiting)?, Some(error))
        }
        Err(error) => return Err(error),
    };
    let event_loop = EventLoop::<AppEvent>::with_user_event().build()?;
    let proxy = event_loop.create_proxy();
    let mut app = App::new(engine, initial_source.clone(), proxy.clone().into())?;
    app.accessibility.proxy = Some(proxy.clone());
    app.development = development;
    app.watch = watch;
    #[cfg(feature = "ex2")]
    if component_grant.is_some() {
        app.component_worker = Some(ex2_worker::ComponentWorker::new(proxy.clone())?);
        app.ex2 = component_grant;
    }
    #[cfg(feature = "component-pilot")]
    {
        app.pilot = pilot_grant
            .map(|g| pilot::Session::new(g, proxy.clone()))
            .transpose()?;
    }
    #[cfg(feature = "ex1")]
    if grant.is_some() {
        app.calculation_worker = Some(ex1_worker::CalculationWorker::new(proxy.clone())?);
        app.ex1 = grant;
    }
    #[cfg(feature = "component-pilot")]
    app.start_pilot()?;
    if let (Some(error), Some(source)) = (startup_error, initial_source.as_ref()) {
        app.document_error(&source.label(), &error);
        app.report_load_error("watch", error);
    } else {
        app.remember_recent();
    }
    if source != initial_source {
        app.open_document(source, "open")?;
    }
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut window = tabs::Tabs::new(app);
    event_loop.run_app(&mut window)?;
    if let Some(error) = window.active().error.take() {
        return Err(error.into());
    }
    Ok(())
}
struct Native {
    window: Rc<Window>,
    surface: softbuffer::Surface<Rc<Window>, Rc<Window>>,
}
enum AppEvent {
    Tab(u64, Box<AppEvent>),
    #[cfg(feature = "component-pilot")]
    Pilot(Box<pilot_worker::Event>),
    FilePicked(file_picker::Selection),
    External(external::Outcome),
    #[cfg(all(test, feature = "ex2"))]
    RemoveFocusedComponent,
    #[cfg(feature = "ex2")]
    ComponentPreflight(Box<ex2::PreflightEvent>),
    #[cfg(feature = "ex2")]
    Component(ex2_worker::ComponentEvent),
    Accessibility(accesskit_winit::Event),
    Api(api::ApiEvent),
    Document(Box<LoadEvent>),
    Image(images::ImageEvent),
    #[cfg(feature = "ex1")]
    Preflight(Box<ex1::PreflightEvent>),
    #[cfg(feature = "ex1")]
    Calculation(ex1_worker::CalculationEvent),
}
struct App {
    #[cfg(feature = "component-pilot")]
    pilot: Option<pilot::Session>,
    engine: Engine,
    view: View,
    renderer: CpuBackend,
    native: Option<Native>,
    accessibility: accessibility::Bridge,
    external: external::Launcher,
    pointer: PointerInput,
    error: Option<String>,
    debug: bool,
    source: Option<Source>,
    watch: Option<watch::FileWatch>,
    development: development::Session,
    document_generation: u64,
    #[cfg(feature = "ex2")]
    ex2: Option<ex2::LocalGrant>,
    #[cfg(feature = "ex2")]
    pending_ex2: Option<u64>,
    #[cfg(feature = "ex2")]
    component_worker: Option<ex2_worker::ComponentWorker>,
    #[cfg(feature = "ex2")]
    component_status: Option<String>,
    #[cfg(feature = "ex1")]
    ex1: Option<ex1::LocalGrant>,
    #[cfg(feature = "ex1")]
    pending_ex1: Option<u64>,
    #[cfg(feature = "ex1")]
    calculation_worker: Option<ex1_worker::CalculationWorker>,
    #[cfg(feature = "ex1")]
    calculation_status: Option<String>,
    loader: Option<DocumentLoader>,
    image_loader: Option<images::ImageLoader>,
    image_busy: Option<(u64, String)>,
    api_loader: Option<api::ApiLoader>,
    api_busy: Option<(u64, u64)>,
    store: Option<persistence::Store>,
    persistence: Option<persistence::Session>,
    storage_status: Option<String>,
    load_id: u64,
    pending_load: Option<PendingLoad>,
    load_status: Option<String>,
    clipboard: clipboard::Clipboard,
    clipboard_status: Option<String>,
    history: History,
    bar: BrowserBar,
    bar_focus: bool,
    tab_command: Option<tabs::Command>,
}
impl App {
    fn new(
        mut engine: Engine,
        initial_source: Option<Source>,
        events: tabs::Events,
    ) -> Result<Self, Box<dyn Error>> {
        let store = persistence::Store::from_environment();
        let (persistence, storage_status) =
            persistence::open(Some(&store), initial_source.as_ref(), &mut engine);
        let fonts = fonts::context(&engine.fonts, initial_source.as_ref(), Default::default())?;
        let view = View::with_fonts(&mut engine, fonts)?;
        let mut app = Self {
            engine,
            view,
            renderer: CpuBackend::new(),
            native: None,
            accessibility: Default::default(),
            external: Default::default(),
            pointer: PointerInput::default(),
            error: None,
            debug: std::env::var_os("JSON_BROWSER_DEBUG").is_some(),
            source: initial_source.clone(),
            watch: None,
            development: Default::default(),
            document_generation: 1,
            #[cfg(feature = "ex2")]
            pending_ex2: None,
            #[cfg(feature = "ex2")]
            component_worker: None,
            #[cfg(feature = "ex2")]
            component_status: None,
            #[cfg(feature = "component-pilot")]
            pilot: None,
            #[cfg(feature = "ex2")]
            ex2: None,
            #[cfg(feature = "ex1")]
            pending_ex1: None,
            #[cfg(feature = "ex1")]
            calculation_worker: None,
            #[cfg(feature = "ex1")]
            calculation_status: None,
            #[cfg(feature = "ex1")]
            ex1: None,
            loader: None,
            image_loader: None,
            image_busy: None,
            api_loader: None,
            api_busy: None,
            store: Some(store),
            persistence,
            storage_status,
            load_id: 0,
            pending_load: None,
            load_status: None,
            clipboard: clipboard::Clipboard::default(),
            clipboard_status: None,
            history: History::new(initial_source.clone()),
            bar: BrowserBar::new()?,
            bar_focus: false,
            tab_command: None,
        };
        app.connect_loaders(events)?;
        app.bar.update(app.source.as_ref(), &app.history);
        Ok(app)
    }
    fn connect_loaders(&mut self, events: tabs::Events) -> Result<(), Box<dyn Error>> {
        let loader = DocumentLoader::new(events.clone())?;
        let image_loader = images::ImageLoader::new(events.clone())?;
        let api_loader = api::ApiLoader::new(events.clone())?;
        self.loader = Some(loader);
        self.image_loader = Some(image_loader);
        self.api_loader = Some(api_loader);
        self.external.events = Some(events.clone());
        self.bar.picker.proxy = Some(events);
        Ok(())
    }
    fn reload(&mut self) -> Result<(), Box<dyn Error>> {
        self.load_document(self.source.clone(), "reload", NavigationKind::Reload)
    }
    fn navigate(&mut self, destination: &str) -> Result<(), Box<dyn Error>> {
        match resolve_navigation(self.source.as_ref(), destination) {
            Ok(source) => self.open_document(Some(source), "navigate"),
            Err(error) => {
                self.invalidate_load();
                self.document_error(destination, &error);
                Err(error)
            }
        }
    }
    fn handle_document_actions(&mut self) -> bool {
        let mut changed = false;
        while let Some(message) = self.engine.confirmation_message() {
            let preview = self.engine.removal_preview();
            let empty = preview.is_some_and(|p| p.items.is_empty());
            let accepted = self.native.as_ref().is_some_and(|native| {
                confirmation::review(message, preview, |body, buttons| {
                    rfd::MessageDialog::new()
                        .set_parent(native.window.as_ref())
                        .set_title("JSON Browser — Confirm action")
                        .set_description(body.replace('\0', "�"))
                        .set_buttons(buttons)
                        .show()
                        == rfd::MessageDialogResult::Ok
                })
            });
            let outcome = match self.engine.finish_confirmation(accepted) {
                Ok(result) => {
                    changed |= result.view_changed;
                    if empty {
                        "No matching items".into()
                    } else if accepted {
                        "Confirmed".into()
                    } else {
                        "Cancelled".into()
                    }
                }
                Err(error) => {
                    eprintln!("confirm: {error}");
                    format!("Error: {error}")
                }
            };
            if let Some(report) = &mut self.view.last_action {
                report.finish(&outcome);
            }
        }
        if let Some(message) = self.engine.take_alert_message()
            && let Some(native) = &self.native
        {
            // Native dialog backends treat NUL as a terminator. Keep the rest of the text visible.
            let message = message.replace('\0', "�");
            rfd::MessageDialog::new()
                .set_parent(native.window.as_ref())
                .set_title("JSON Browser — Document alert")
                .set_description(message)
                .set_buttons(rfd::MessageButtons::Ok)
                .show();
        }
        if let Some(request) = self.engine.take_focus() {
            let id = request.target;
            let from_y = self.view.scroll_y();
            self.bar_focus = false;
            self.bar.view.set_focus(&self.bar.engine, None, false);
            changed |= self.view.set_focus(&self.engine, Some(id), true);
            changed |= self.view.reveal_focused_control(&self.engine, id);
            if let Some(link) = request.section_link {
                self.history
                    .push_section(self.document_generation, link, id, from_y, &self.view);
                self.finish_section_navigation();
                changed = true;
            }
            if let Some(report) = &mut self.view.last_action {
                report.finish("Focused");
            }
        }
        if let Some(target) = self.engine.take_external_request()
            && let Err(error) =
                self.external
                    .start(self.source.clone(), &target, self.document_generation)
        {
            self.bar
                .feedback
                .failure("Could not open external link", &target, &error.to_string());
            self.bar.refresh_feedback();
            changed = true;
        }
        if let Some(text) = self.engine.take_clipboard_text() {
            let outcome = match self.write_clipboard_text(&text) {
                Ok(()) => "Copied text".to_owned(),
                Err(error) => format!("Error: {error}"),
            };
            if let Some(report) = &mut self.view.last_action {
                report.finish(&outcome);
            }
        }
        #[cfg(feature = "component-pilot")]
        self.drive_pilot();
        #[cfg(feature = "ex2")]
        self.handle_component();
        let reset = self.handle_persistent_reset();
        let requested = self.handle_application_request() || reset || changed;
        #[cfg(feature = "ex1")]
        self.handle_calculation();
        let Some(request) = self.engine.take_navigation() else {
            return requested;
        };
        use json_browser_engine::NavigationRequest;
        let (destination, from_button) = match request {
            NavigationRequest::Button(path) => (path, true),
            NavigationRequest::Link(path) => (path, false),
        };
        match self.navigate(&destination) {
            Ok(()) => true,
            Err(error) => {
                if from_button && let Some(action) = &mut self.view.last_action {
                    action.finish(&format!("Error: {error}"));
                }
                self.report_load_error("navigate", error);
                false
            }
        }
    }
    fn open_document(
        &mut self,
        source: Option<Source>,
        operation: &str,
    ) -> Result<(), Box<dyn Error>> {
        self.load_document(source, operation, NavigationKind::Push)
    }
    fn invalidate_load(&mut self) {
        self.development.cancel_pending();
        self.load_id += 1;
        self.pending_load = None;
        #[cfg(feature = "ex2")]
        {
            self.pending_ex2 = None;
        }
        #[cfg(feature = "ex1")]
        {
            self.pending_ex1 = None;
        }
        if let Some(loader) = &self.loader {
            loader.cancel_pending();
        }
    }
    fn load_document(
        &mut self,
        source: Option<Source>,
        operation: &str,
        kind: NavigationKind,
    ) -> Result<(), Box<dyn Error>> {
        self.invalidate_load();
        self.clear_document_feedback();
        #[cfg(feature = "ex2")]
        if kind != NavigationKind::Bookmark && self.load_component(source.as_ref(), kind)? {
            return Ok(());
        }
        #[cfg(feature = "ex1")]
        if kind != NavigationKind::Bookmark
            && let Some(grant) = self
                .ex1
                .as_ref()
                .filter(|grant| Some(&grant.source) == source.as_ref())
        {
            let loader = self
                .loader
                .as_ref()
                .ok_or("document loader is unavailable")?;
            loader.request_preflight(self.load_id, grant.source.clone(), grant.request())?;
            self.pending_ex1 = Some(self.load_id);
            self.pending_load = Some(PendingLoad {
                id: self.load_id,
                source: grant.source.clone(),
                kind,
            });
            self.load_status = Some("Preparing authorized local application".into());
            self.update_title();
            return Ok(());
        }
        let attempted = source
            .as_ref()
            .map_or_else(|| "Embedded demo".into(), Source::label);
        self.document_loading(&attempted);
        let policy = match self.development.document(self.load_id, source.as_ref()) {
            Ok(policy) => policy,
            Err(error) => {
                self.document_error(&attempted, &error);
                return Err(error.into());
            }
        };
        if let Some(remote) = source.as_ref().filter(|source| source.url().is_some()) {
            let result = self
                .loader
                .as_ref()
                .ok_or_else(|| "document loader is unavailable".to_owned())
                .and_then(|loader| loader.request(self.load_id, remote.clone(), policy));
            if let Err(error) = result {
                self.development.cancel_pending();
                self.document_error(&attempted, &error);
                return Err(error.into());
            }
            self.pending_load = Some(PendingLoad {
                id: self.load_id,
                source: remote.clone(),
                kind,
            });
            self.load_status = Some(format!("Loading {}", remote.label()));
            self.update_title();
            return Ok(());
        }
        let path = match source.as_ref() {
            Some(Source::File(path)) => Some(path.as_path()),
            _ => None,
        };
        if let Some(watch) = &mut self.watch {
            watch.acknowledge(source.as_ref());
        }
        let engine = match load(path) {
            Ok(engine) => engine,
            Err(error) => {
                self.document_error(&attempted, &error);
                return Err(error);
            }
        };
        // Storage/candidate-commit diagnostics keep their existing channels.
        self.clear_document_feedback();
        self.commit_document(engine, source, operation, kind)
    }
    fn commit_document(
        &mut self,
        engine: Engine,
        source: Option<Source>,
        operation: &str,
        kind: NavigationKind,
    ) -> Result<(), Box<dyn Error>> {
        self.commit_document_view(
            engine,
            source,
            operation,
            kind,
            Default::default(),
            |_, _| Ok(()),
        )
    }
    fn commit_document_view(
        &mut self,
        mut engine: Engine,
        source: Option<Source>,
        operation: &str,
        kind: NavigationKind,
        font_files: fonts::Files,
        prepare_view: impl FnOnce(&mut View, &Engine) -> Result<(), Box<dyn Error>>,
    ) -> Result<(), Box<dyn Error>> {
        // Build and lay out the complete candidate before touching the live document.
        self.flush_persistence()
            .map_err(|e| format!("could not save the current application: {e}"))?;
        let (persistence, storage_status) =
            persistence::open(self.store.as_ref(), source.as_ref(), &mut engine);
        let fonts = fonts::context(&engine.fonts, source.as_ref(), font_files)?;
        let mut view = View::with_fonts(&mut engine, fonts)?;
        prepare_view(&mut view, &engine)?;
        view.zoom_percent = self.view.zoom_percent;
        view.origin_y = self.view.origin_y;
        view.document_scrollbar = self.view.document_scrollbar;
        let viewport = self.view.outer_rect();
        view.sync(
            &mut engine,
            viewport.width() as f32,
            viewport.height() as f32,
        )?;
        view.input.modifiers = self.view.input.modifiers;
        let mut pointer = PointerInput {
            position: self.pointer.position,
            ..Default::default()
        };
        let scale = self
            .native
            .as_ref()
            .map_or(1.0, |native| native.window.scale_factor());
        pointer.update_hit(&view, &engine, scale);

        let generation = self
            .document_generation
            .checked_add(1)
            .ok_or("document generation exhausted")?;
        #[cfg(feature = "ex2")]
        {
            if let Some(worker) = &self.component_worker {
                worker.cancel();
            }
            self.engine.cancel_component_event();
            self.component_status = None;
            if kind != NavigationKind::Bookmark
                && self
                    .ex2
                    .as_ref()
                    .is_some_and(|g| Some(&g.source) == source.as_ref())
            {
                self.ex2.as_mut().unwrap().instance = None;
            } else {
                self.ex2 = None;
            }
        }
        #[cfg(feature = "ex1")]
        {
            if let Some(worker) = &self.calculation_worker {
                worker.cancel();
            }
            self.calculation_status = None;
        }
        #[cfg(feature = "ex1")]
        if kind == NavigationKind::Bookmark
            || !self
                .ex1
                .as_ref()
                .is_some_and(|grant| Some(&grant.source) == source.as_ref())
        {
            self.ex1 = None;
        }
        self.engine.revoke_calculation_authority();
        self.development.commit(self.load_id, source.as_ref());
        self.close_find();
        self.engine = engine;
        self.document_generation = generation;
        self.history
            .commit(source.clone(), kind, self.view.scroll_y());
        view.last_action = self.view.last_action.take();
        self.view = view;
        self.pointer = pointer;
        if self.source != source {
            self.watch = None;
        }
        self.source = source;
        #[cfg(feature = "component-pilot")]
        self.pilot_document_committed(kind);
        self.persistence = persistence;
        self.storage_status = storage_status;
        self.bar.show_bookmarks(false);
        self.bar.show_recent(false);
        self.remember_recent();
        self.clear_document_feedback();
        self.bar.update(self.source.as_ref(), &self.history);
        self.bar.view.edit_history.clear();
        self.bar.view.set_focus(&self.bar.engine, None, false);
        self.bar.pointer.pressed = None;
        self.bar_focus = false;
        self.load_status = None;
        self.clipboard_status = None;
        self.update_title();
        self.update_cursor();
        if self.debug {
            let source = self
                .source
                .as_ref()
                .map_or_else(|| "embedded hello.json".into(), Source::label);
            eprintln!("{operation}: loaded {source}; {:?}", self.engine.metrics());
        }
        Ok(())
    }
    fn finish_load(&mut self, event: LoadEvent) -> bool {
        if !self
            .pending_load
            .as_ref()
            .is_some_and(|pending| pending.id == event.id)
        {
            return false; // A later navigation/reload owns the window now.
        }
        let PendingLoad { source, kind, .. } = self.pending_load.take().unwrap();
        let result = event
            .result
            .map_err(|error| -> Box<dyn Error> { error.into() })
            .and_then(|document| {
                self.commit_document_view(
                    Engine::new(document)?,
                    Some(source.clone()),
                    "network",
                    kind,
                    event.font_files,
                    |_, _| Ok(()),
                )
            });
        if let Err(error) = result {
            self.document_error(&source.label(), &error);
            self.development.cancel_pending();
            self.report_load_error(&source.label(), error);
            return false;
        }
        true
    }
    fn report_load_error(&mut self, operation: &str, error: impl std::fmt::Display) {
        eprintln!("{operation}: {error}");
        self.load_status = Some(format!("Load failed: {error}"));
        self.update_title();
        if self.bar.update(self.source.as_ref(), &self.history) {
            self.request_redraw();
        }
    }
    fn update_title(&self) {
        if let Some(native) = &self.native {
            let status = self.load_status.as_ref().or(self.clipboard_status.as_ref());
            #[cfg(feature = "ex2")]
            let status = status.or(self.component_status.as_ref());
            #[cfg(feature = "ex1")]
            let status = status.or(self.calculation_status.as_ref());
            let status = status.or(self.storage_status.as_ref());
            let title = match status {
                Some(status) => format!(
                    "{} — {}",
                    self.engine.title,
                    status.chars().take(240).collect::<String>()
                ),
                None => self.engine.title.clone(),
            };
            let title = if self.view.zoom_percent == 100 {
                title
            } else {
                format!("{title} — {}%", self.view.zoom_percent)
            };
            let development = self.development.status();
            native.window.set_title(&if development.is_empty() {
                title
            } else {
                format!("{title} — {development}")
            });
        }
    }
    fn fail(&mut self, event_loop: &ActiveEventLoop, error: impl std::fmt::Display) {
        self.error = Some(error.to_string());
        event_loop.exit();
    }
    fn invalidate_session(&mut self) {
        #[cfg(feature = "component-pilot")]
        {
            self.pilot = None;
        }
        self.development = development::Session::Off;
        self.bar.picker.close();
        #[cfg(feature = "ex2")]
        {
            if let Some(worker) = &self.component_worker {
                worker.cancel();
            }
            self.engine.cancel_component_event();
            self.pending_ex2 = None;
            self.ex2 = None;
            self.component_status = None;
        }
        self.pending_load = None;
        self.image_busy = None;
        self.image_loader = None;
        self.api_loader = None;
        self.api_busy = None;
        self.engine.cancel_application_request();
        #[cfg(feature = "ex1")]
        {
            if let Some(worker) = &self.calculation_worker {
                worker.cancel();
            }
            self.calculation_status = None;
            self.pending_ex1 = None;
            self.ex1 = None;
        }
        self.engine.revoke_calculation_authority();
        if let Some(loader) = &self.loader {
            loader.cancel_pending();
        }
    }
    fn prepare(&mut self) -> Result<bool, Box<dyn Error>> {
        let Some(native) = &self.native else {
            return Ok(false);
        };
        let logical = native
            .window
            .inner_size()
            .to_logical::<f32>(native.window.scale_factor());
        let scale = native.window.scale_factor();
        self.sync_views(logical.width, logical.height)?;
        let pointer_changed = self.pointer.update_hit(&self.view, &self.engine, scale);
        self.bar.pointer.position = self.pointer.position;
        let bar_changed = self
            .bar
            .pointer
            .update_hit(&self.bar.view, &self.bar.engine, scale);
        self.update_cursor();
        Ok(pointer_changed || bar_changed)
    }
    fn sync_views(&mut self, width: f32, height: f32) -> Result<(), Box<dyn Error>> {
        let status = self.development.status();
        self.bar
            .engine
            .write_state("development", (!status.is_empty()).into())?;
        self.bar
            .engine
            .write_state("developmentStatus", status.into())?;
        let bar_height = self.bar.sync(width, height)?;
        self.view.document_scrollbar = true;
        let zoom = self.view.zoom();
        self.view.origin_y = f64::from(bar_height) / zoom;
        self.view.sync(
            &mut self.engine,
            width / zoom as f32,
            (height - bar_height).max(0.0) / zoom as f32,
        )?;
        self.history.restore_scroll(&mut self.view);
        if self.sync_find() && self.bar.sync(width, height)? != bar_height {
            // At a narrow width, the updated result count can wrap the toolbar.
            return self.sync_views(width, height);
        }
        self.schedule_image();
        Ok(())
    }
    fn schedule_image(&mut self) {
        let Some(loader) = &self.image_loader else {
            return;
        };
        if self.image_busy.is_some() {
            return;
        }
        while let Some(source) = self.view.next_image(&self.engine) {
            let result = self
                .development
                .resource(self.source.as_ref())
                .and_then(|policy| {
                    let resolved = images::resolve_image(self.source.as_ref(), &source)?;
                    loader.request(
                        self.document_generation,
                        source.clone(),
                        resolved,
                        images::MAX_CACHE_BYTES - self.view.images.bytes(),
                        policy,
                    )
                });
            match result {
                Ok(()) => {
                    self.image_busy = Some((self.document_generation, source));
                    break;
                }
                Err(error) => {
                    self.view.images.finish(&source, Err(error));
                }
            }
        }
    }
    fn finish_image(&mut self, event: images::ImageEvent) -> bool {
        if self.image_busy.as_ref() != Some(&(event.generation, event.source.clone())) {
            return false;
        }
        self.image_busy = None;
        // A removed source or a replaced document cannot receive a late image.
        if event.generation == self.document_generation {
            if !self.engine.pending_work().structural.is_empty() {
                self.view.images.reconcile(&self.engine, &self.view.order);
            }
            self.view.images.finish(&event.source, event.result);
        }
        // The requested redraw lays out any changes before choosing the next image.
        true
    }
    fn finish_section_navigation(&mut self) {
        // A superseded remote navigation must not commit into this history branch.
        if self.pending_load.is_some() {
            self.invalidate_load();
            self.load_status = None;
            self.clear_document_feedback();
            self.update_title();
        }
        self.bar.update(self.source.as_ref(), &self.history);
    }
    fn history_step(&mut self, reverse: bool) -> Result<(), Box<dyn Error>> {
        let position = if reverse {
            self.history.position.checked_sub(1)
        } else {
            self.history
                .position
                .checked_add(1)
                .filter(|position| *position < self.history.entries.len())
        };
        let Some(position) = position else {
            return Ok(());
        };
        if self.history.traverse_section(
            position,
            self.document_generation,
            &self.engine,
            &mut self.view,
        ) {
            self.bar_focus = false;
            self.bar.view.set_focus(&self.bar.engine, None, false);
            self.pointer.pressed = None;
            self.bar.pointer.pressed = None;
            self.finish_section_navigation();
            return Ok(());
        }
        self.load_document(
            self.history.entries[position].source.clone(),
            "history",
            NavigationKind::History(position),
        )
    }
    fn submit_address(&mut self) -> Result<(), Box<dyn Error>> {
        let address = self
            .bar
            .engine
            .state("address")
            .and_then(|value| value.as_str())
            .unwrap()
            .to_owned();
        let result = self.open_argument(std::ffi::OsStr::new(&address), "address");
        // The field displays the live source, including during an asynchronous load.
        self.bar.update(self.source.as_ref(), &self.history);
        result
    }
    fn handle_bar_command(&mut self) -> bool {
        let command = self.bar.take_command();
        let result = match command.as_str() {
            cmd if cmd.starts_with("tab-") => {
                self.tab_command = tabs::Command::from_bar(cmd);
                return self.tab_command.is_some();
            }
            cmd if cmd.starts_with("bookmark-") => return self.bookmark_command(cmd),
            cmd if cmd.starts_with("recent-") => return self.recent_command(cmd),
            cmd if cmd.starts_with("inspect-") => return self.inspector_command(cmd),
            "find-close" => return self.close_find(),
            "find-next" => return self.step_find(false),
            "find-previous" => return self.step_find(true),
            "open" => return self.open_file(),
            "copy-load-details" => return self.copy_load_details(),
            "dismiss-load-feedback" => return self.dismiss_load_feedback(),
            "back" => self.history_step(true),
            "forward" => self.history_step(false),
            "refresh" => self.reload(),
            _ => return false,
        };
        if let Err(error) = result {
            self.report_load_error(&command, error);
        }
        true
    }
    fn drag_pointer(&mut self, scale: f64) -> bool {
        if self.drag_scrollbar(scale) {
            return true;
        }
        if self.bar_focus {
            return self
                .bar
                .view
                .drag_selection(&self.bar.engine, &self.bar.pointer, scale);
        }
        let changed = self.view.drag_selection(&self.engine, &self.pointer, scale);
        if changed && let Some(paragraph) = self.view.input.document_text {
            // Once dragging selects prose, releasing over the link must not navigate.
            self.pointer.pressed = Some(paragraph);
        }
        changed
    }

    /// Layout/hit testing is prepared by the caller before dispatching the click.
    fn mouse_input(&mut self, state: ElementState) -> bool {
        let scale = self
            .native
            .as_ref()
            .map_or(1.0, |native| native.window.scale_factor());
        if self
            .view
            .scrollbar_input(self.pointer.position, scale, state)
        {
            if state == ElementState::Pressed {
                self.view.input.document_text = None;
            }
            self.cancel_scroll_activation(scale);
            return true;
        }
        if self.pick_pointer(state, scale) {
            return true;
        }
        if let Some(result) =
            self.view
                .select_popup_mouse(&mut self.engine, self.pointer.position, scale, state)
        {
            self.pointer.pressed = None;
            return result.unwrap_or_else(|error| {
                eprintln!("select: {error}");
                true
            });
        }
        let over_bar = self
            .pointer
            .position
            .is_some_and(|(_, y)| y >= 0.0 && y / scale < self.bar.view.outer_rect().y1);
        if over_bar || self.bar.pointer.pressed.is_some() {
            self.pointer.pressed = None;
            let before = self.bar.pointer.visual_state();
            if state == ElementState::Pressed {
                self.view.set_focus(&self.engine, None, false);
                self.pointer.pressed = None;
                self.bar_focus = true;
                if let Some(position) = self.pointer.position {
                    self.bar
                        .view
                        .focus_at_pointer(&self.bar.engine, position, scale);
                }
                self.bar.pointer.press();
                return true;
            }
            if let Some(id) = self.bar.pointer.release() {
                if let Err(error) = self.bar.engine.click(id) {
                    self.report_load_error("browser control", error);
                }
                self.handle_bar_command();
                return true;
            }
            return before != self.bar.pointer.visual_state();
        }
        let before = self.pointer.visual_state();
        let mut view_changed = false;
        if state == ElementState::Pressed {
            self.bar.view.set_focus(&self.bar.engine, None, false);
            self.bar.pointer.pressed = None;
            self.bar_focus = false;
            self.pointer.press();
            if let Some(position) = self.pointer.position {
                view_changed |= self.view.focus_at_pointer(&self.engine, position, scale);
                if let Some(hit) = self.view.element_at(position, scale, |_| true) {
                    let node = self.engine.node(hit).unwrap();
                    let paragraph = if self.view.inline_link_rects.contains_key(&hit) {
                        node.parent
                    } else if matches!(
                        node.kind,
                        json_browser_engine::Kind::Text | json_browser_engine::Kind::Paragraph(_)
                    ) {
                        Some(hit)
                    } else {
                        None
                    };
                    if let Some(paragraph) = paragraph {
                        self.view.select_document_text(paragraph, position, scale);
                        self.pointer.pressed.get_or_insert(paragraph);
                    }
                }
            }
        } else if let Some(id) = self.pointer.release() {
            let modifiers = self.view.input.modifiers;
            if (modifiers.control_key() || modifiers.super_key())
                && let Some(json_browser_protocol::LinkDestination::Document(href)) = self
                    .engine
                    .node(id)
                    .and_then(|node| node.kind.link_destination())
            {
                let href = href.clone();
                match resolve_navigation(self.source.as_ref(), &href) {
                    Ok(source) => self.tab_command = Some(tabs::Command::OpenLink(source)),
                    Err(error) => self.document_error(&href, &error),
                }
                return true;
            }
            match self.view.activate_control(&mut self.engine, id) {
                Ok(result) => {
                    view_changed |= result;
                    if self.debug {
                        eprintln!("update: {:?}", self.engine.metrics());
                    }
                }
                Err(error) => {
                    eprintln!("action: {error}");
                    #[cfg(feature = "ex1")]
                    self.report_calculation_action_error(&error.to_string());
                    #[cfg(feature = "ex2")]
                    self.report_component_error(&error.to_string());
                }
            }
            view_changed |= self.handle_document_actions();
        }
        view_changed || before != self.pointer.visual_state()
    }
    /// The caller synchronizes layout before applying wheel/trackpad input.
    fn mouse_wheel(&mut self, delta: MouseScrollDelta, scale: f64) -> bool {
        if self
            .pointer
            .position
            .is_some_and(|(_, y)| y / scale < self.bar.view.outer_rect().y1)
        {
            return false;
        }
        let y = match delta {
            MouseScrollDelta::LineDelta(_, y) => f64::from(y) * SCROLL_LINE_PIXELS,
            MouseScrollDelta::PixelDelta(position) => position.y / (scale * self.view.zoom()),
        };
        if self.view.select_popup.is_some() {
            if y == 0.0 {
                return false;
            }
            return self
                .view
                .select_key(
                    &mut self.engine,
                    self.view.input.focused.unwrap(),
                    if y < 0.0 {
                        NamedKey::ArrowDown
                    } else {
                        NamedKey::ArrowUp
                    },
                )
                .unwrap_or(false);
        }
        let changed = self.view.scroll_by(-y);
        if changed {
            self.cancel_scroll_activation(scale);
        }
        changed
    }
    fn update_cursor(&self) {
        if let Some(native) = &self.native {
            if self.view.autoscroll.is_some() {
                native.window.set_cursor(CursorIcon::NsResize);
                return;
            }
            let node = self
                .bar
                .pointer
                .hovered
                .and_then(|id| self.bar.engine.node(id))
                .or_else(|| self.pointer.hovered.and_then(|id| self.engine.node(id)));
            let cursor = match node {
                Some(node) if node.kind.is_text_editable() => CursorIcon::Text,
                Some(_) => CursorIcon::Pointer,
                None => CursorIcon::Default,
            };
            native.window.set_cursor(cursor);
        }
    }
    fn clear_input(&mut self) -> bool {
        let autoscroll_changed = self.stop_autoscroll();
        let scrollbar_changed = self.view.cancel_scrollbar();
        let pointer_changed = self.pointer.clear();
        let focus_changed = self.view.set_focus(&self.engine, None, false);
        self.view.input.modifiers = Default::default();
        let bar_pointer_changed = self.bar.pointer.clear();
        let bar_focus_changed = self.bar.view.set_focus(&self.bar.engine, None, false);
        self.bar.view.input.modifiers = Default::default();
        self.bar_focus = false;
        autoscroll_changed
            || scrollbar_changed
            || pointer_changed
            || focus_changed
            || bar_pointer_changed
            || bar_focus_changed
    }
    fn keyboard_input(
        &mut self,
        key: &Key,
        text: Option<&str>,
        state: ElementState,
        repeat: bool,
    ) -> bool {
        self.bar.view.input.modifiers = self.view.input.modifiers;
        if state == ElementState::Pressed
            && self.stop_autoscroll()
            && key == &Key::Named(NamedKey::Escape)
        {
            return true;
        }
        let modifiers = self.view.input.modifiers;
        if let Some(changed) = self.find_key(key, state, repeat) {
            return changed;
        }
        if key == &Key::Named(NamedKey::Escape)
            && self.picking_element()
            && state == ElementState::Pressed
        {
            return self.inspector_command("inspect-pick");
        }
        #[cfg(feature = "component-pilot")]
        if let Some(changed) = self.pilot_key(key, state, repeat) {
            return changed;
        }
        let shortcut = modifiers.control_key() || modifiers.super_key();
        if shortcut
            && !modifiers.alt_key()
            && let Key::Character(c) = key
        {
            let current = self.view.zoom_percent;
            let zoom = match c.as_str() {
                "+" | "=" => Some((current + 25).min(200)),
                "-" => Some((current - 25).max(50)),
                "0" => Some(100),
                _ => None,
            };
            if let Some(zoom) = zoom {
                if state != ElementState::Pressed || zoom == current {
                    return false;
                }
                self.view.zoom_percent = zoom;
                self.update_title();
                return true;
            }
        }
        if let Some(command) = tabs::Command::shortcut(key, modifiers) {
            if state == ElementState::Pressed && !repeat {
                self.tab_command = Some(command);
                return true;
            }
            return false;
        }
        if matches!(key, Key::Character(c) if c.eq_ignore_ascii_case("d"))
            && shortcut
            && !modifiers.alt_key()
            && !modifiers.shift_key()
        {
            return state == ElementState::Pressed
                && !repeat
                && self.bookmark_command("bookmark-save");
        }
        if file_picker::is_open_shortcut(key, modifiers) {
            return state == ElementState::Pressed && !repeat && self.open_file();
        }
        if let Some(action) = clipboard::Action::from_key(key, modifiers) {
            if state != ElementState::Pressed || repeat {
                return false;
            }
            let result = if self.bar_focus {
                self.bar
                    .view
                    .clipboard_action(&mut self.bar.engine, &mut self.clipboard, action)
            } else {
                self.view
                    .clipboard_action(&mut self.engine, &mut self.clipboard, action)
            };
            let changed = match result {
                Ok(changed) => {
                    self.clipboard_status = None;
                    changed
                }
                Err(error) => {
                    eprintln!("clipboard: {error}");
                    self.clipboard_status = Some(format!("Clipboard: {error}"));
                    false
                }
            };
            self.update_title();
            return changed;
        }
        if matches!(key, Key::Character(character) if character.eq_ignore_ascii_case("l"))
            && shortcut
            && !modifiers.alt_key()
            && !modifiers.shift_key()
        {
            if state == ElementState::Pressed && !repeat {
                self.view.set_focus(&self.engine, None, false);
                self.pointer.pressed = None;
                self.bar_focus = true;
                let address = self.bar.engine.find("address").unwrap();
                self.bar
                    .view
                    .set_focus(&self.bar.engine, Some(address), true);
                self.bar
                    .view
                    .keyboard_input(
                        &mut self.bar.engine,
                        &Key::Character("a".into()),
                        None,
                        ElementState::Pressed,
                        false,
                    )
                    .expect("select browser address");
                return true;
            }
            return false;
        }
        if key == &Key::Named(NamedKey::Tab) && !shortcut && !modifiers.alt_key() {
            return state == ElementState::Pressed
                && !repeat
                && self.focus_step(modifiers.shift_key());
        }
        if is_reload_shortcut(key, self.view.input.modifiers) {
            if state == ElementState::Pressed && !repeat {
                match self.reload() {
                    Ok(()) => return true,
                    Err(error) => self.report_load_error("reload", error),
                }
            }
            return false;
        }
        if let Some(changed) = self.page_navigation(key, state) {
            return changed;
        }
        if self.bar_focus {
            if key == &Key::Named(NamedKey::Enter)
                && self.bar.view.input.focused == self.bar.engine.find("address")
            {
                if state == ElementState::Pressed && !repeat {
                    if let Err(error) = self.submit_address() {
                        self.report_load_error("address", error);
                    }
                    return true;
                }
                return false;
            }
            if key == &Key::Named(NamedKey::Escape) && state == ElementState::Pressed {
                self.bar.update(self.source.as_ref(), &self.history);
                self.bar.view.edit_history.clear();
            }
            let changed =
                self.bar
                    .view
                    .keyboard_input(&mut self.bar.engine, key, text, state, repeat);
            let command = self.handle_bar_command();
            return match changed {
                Ok(changed) => changed || command,
                Err(error) => {
                    self.report_load_error("browser keyboard", error);
                    true
                }
            };
        }
        match self
            .view
            .keyboard_input(&mut self.engine, key, text, state, repeat)
        {
            Ok(changed) => {
                if changed && self.debug {
                    eprintln!("keyboard: {:?}", self.engine.metrics());
                }
                let dispatched = self.handle_document_actions();
                changed || dispatched
            }
            Err(error) => {
                eprintln!("keyboard: {error}");
                #[cfg(feature = "ex1")]
                self.report_calculation_action_error(&error.to_string());
                #[cfg(feature = "ex2")]
                self.report_component_error(&error.to_string());
                true
            }
        }
    }
    fn focus_step(&mut self, reverse: bool) -> bool {
        let controls: Vec<_> = self
            .bar
            .view
            .order
            .iter()
            .copied()
            .filter(|id| self.bar.engine.is_interactive(*id))
            .map(|id| (true, id))
            .chain(
                self.view
                    .order
                    .iter()
                    .copied()
                    .filter(|id| {
                        self.engine.is_interactive(*id)
                            || self.view.input.focused == Some(*id)
                                && self.engine.is_focus_target(*id)
                    })
                    .map(|id| (false, id)),
            )
            .collect();
        if controls.is_empty() {
            return false;
        }
        let focused = if self.bar_focus {
            self.bar.view.input.focused.map(|id| (true, id))
        } else {
            self.view.input.focused.map(|id| (false, id))
        };
        let current = controls
            .iter()
            .position(|control| Some(*control) == focused);
        let index = match (current, reverse) {
            (None, false) => 0,
            (None, true) => controls.len() - 1,
            (Some(index), false) => (index + 1) % controls.len(),
            (Some(index), true) => (index + controls.len() - 1) % controls.len(),
        };
        let (bar, id) = controls[index];
        self.bar_focus = bar;
        self.pointer.pressed = None;
        self.bar.pointer.pressed = None;
        self.bar
            .view
            .set_focus(&self.bar.engine, if bar { Some(id) } else { None }, true);
        self.view
            .set_focus(&self.engine, if bar { None } else { Some(id) }, true);
        if !bar {
            if matches!(
                self.engine.node(id).unwrap().kind,
                json_browser_engine::Kind::Textarea(_)
            ) {
                self.view.reveal_caret(id);
            } else {
                self.view.reveal_control(id);
            }
        }
        true
    }
    fn redraw(&mut self) -> Result<(), Box<dyn Error>> {
        self.refresh_inspector();
        self.prepare()?;
        self.publish_accessibility();
        let Some(native) = &mut self.native else {
            return Ok(());
        };
        let size = native.window.inner_size();
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return Ok(());
        };
        if native.window.is_minimized() == Some(true) {
            return Ok(());
        }
        native.surface.resize(width, height)?;
        let pixmap = self.renderer.render_layers(
            &[
                Layer {
                    view: &self.view,
                    engine: &self.engine,
                    hover: self.pointer.hovered,
                    pressed: self.pointer.pressed,
                },
                Layer {
                    view: &self.bar.view,
                    engine: &self.bar.engine,
                    hover: self.bar.pointer.hovered,
                    pressed: self.bar.pointer.pressed,
                },
            ],
            (size.width, size.height),
            native.window.scale_factor(),
        )?;
        let mut buffer = native.surface.buffer_mut()?;
        for (target, pixel) in buffer.iter_mut().zip(pixmap.data()) {
            *target = (pixel.r as u32) << 16 | (pixel.g as u32) << 8 | pixel.b as u32;
        }
        buffer.present()?;
        if self.debug {
            eprintln!(
                "presentation: scroll_y={}, max_scroll_y={}, view={:?}, render={:?}, images: attempts={}, decoded={}, bytes={}",
                self.view.scroll_y(),
                self.view.max_scroll_y(),
                self.view.metrics,
                self.renderer.metrics,
                self.view.images.attempts,
                self.view.images.decoded,
                self.view.images.bytes(),
            );
        }
        Ok(())
    }
    fn request_redraw(&self) {
        if let Some(native) = &self.native {
            native.window.request_redraw();
        }
    }
}
fn is_reload_shortcut(key: &Key, modifiers: ModifiersState) -> bool {
    key == &Key::Named(NamedKey::F5) && modifiers.is_empty()
        || matches!(key, Key::Character(character) if character.eq_ignore_ascii_case("r"))
            && (modifiers.control_key() || modifiers.super_key())
            && !modifiers.alt_key()
            && !modifiers.shift_key()
}
impl App {
    fn next_wake(&mut self) -> Option<std::time::Instant> {
        #[cfg(feature = "component-pilot")]
        self.drive_pilot();
        let now = std::time::Instant::now();
        self.observe_persistence(now);
        let mut wake = self.persistence.as_ref().and_then(|session| session.due);
        if wake.is_some_and(|due| due <= now) {
            let _ = self.flush_persistence();
            wake = None;
        }
        if let Some(next) = self.autoscroll_wake(now) {
            wake = Some(wake.map_or(next, |due| due.min(next)));
        }
        if let Some(next) = self.poll_watch(now) {
            wake = Some(wake.map_or(next, |due| due.min(next)));
        }
        #[cfg(feature = "ex1")]
        if let Some(worker) = &self.calculation_worker
            && worker.is_busy()
        {
            worker.tick();
            let tick = now + ex1_worker::EPOCH_INTERVAL;
            wake = Some(wake.map_or(tick, |due| due.min(tick)));
        }
        #[cfg(feature = "ex2")]
        if let Some(worker) = &self.component_worker
            && worker.is_busy()
        {
            worker.tick();
            let tick = now + ex2_worker::EPOCH_INTERVAL;
            wake = Some(wake.map_or(tick, |due| due.min(tick)));
        }
        #[cfg(feature = "component-pilot")]
        if let Some(s) = &self.pilot
            && (s.worker.busy() || s.pending.is_some())
        {
            json_browser_component_pilot_host::tick_preflight();
            s.worker.tick();
            let tick = now + std::time::Duration::from_millis(10);
            wake = Some(wake.map_or(tick, |due| due.min(tick)));
        }
        let action_changed = self.publish_last_action();
        if self.inspector_needs_refresh() || (action_changed && self.bar.inspector.is_some()) {
            self.request_redraw();
        }
        wake
    }
    fn handle_event(&mut self, event: AppEvent) {
        let changed = match event {
            AppEvent::Tab(..) => return, // Routed by the tab window.
            #[cfg(feature = "component-pilot")]
            AppEvent::Pilot(event) => self.finish_pilot(*event),
            AppEvent::External(outcome) => {
                self.external.pending = false;
                if outcome.generation == self.document_generation
                    && let Some(error) = outcome.error
                {
                    self.bar.feedback.failure(
                        "Could not open external link",
                        &outcome.target,
                        &error,
                    );
                    self.bar.refresh_feedback();
                    true
                } else {
                    false
                }
            }
            AppEvent::FilePicked(selection) => self.finish_file_selection(selection),
            #[cfg(all(test, feature = "ex2"))]
            AppEvent::RemoveFocusedComponent => self.test_remove_focused_component(),
            #[cfg(feature = "ex2")]
            AppEvent::ComponentPreflight(event) => self.finish_component_preflight(*event),
            #[cfg(feature = "ex2")]
            AppEvent::Component(event) => self.finish_component(event),
            AppEvent::Accessibility(event) => self.accessibility_event(event),
            AppEvent::Api(event) => self.finish_application_request(event),
            AppEvent::Document(event) => self.finish_load(*event),
            AppEvent::Image(event) => self.finish_image(event),
            #[cfg(feature = "ex1")]
            AppEvent::Preflight(event) => self.finish_preflight(*event),
            #[cfg(feature = "ex1")]
            AppEvent::Calculation(event) => self.finish_calculation(event),
        };
        if changed {
            self.request_redraw();
        }
    }
}
impl ApplicationHandler<AppEvent> for App {
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(
            self.next_wake()
                .map_or(ControlFlow::Wait, ControlFlow::WaitUntil),
        );
    }
    fn exiting(&mut self, _: &ActiveEventLoop) {
        let _ = self.flush_persistence();
        self.invalidate_session();
    }
    fn user_event(&mut self, _: &ActiveEventLoop, event: AppEvent) {
        self.handle_event(event);
    }
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.native.is_some() {
            return;
        }
        let result = (|| -> Result<Native, Box<dyn Error>> {
            let window = Rc::new(
                event_loop.create_window(
                    Window::default_attributes()
                        .with_visible(false)
                        .with_title(&self.engine.title)
                        .with_inner_size(LogicalSize::new(720.0, 420.0)),
                )?,
            );
            self.accessibility.attach(event_loop, &window);
            let context = softbuffer::Context::new(window.clone())?;
            let surface = softbuffer::Surface::new(&context, window.clone())?;
            Ok(Native { window, surface })
        })();
        match result {
            Ok(native) => {
                native.window.set_visible(true);
                self.native = Some(native);
                self.update_title();
                self.request_redraw();
            }
            Err(error) => self.fail(event_loop, error),
        }
    }
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.accessibility.adapter = None;
        self.accessibility.tree.reset();
        self.native = None;
        self.clear_input();
    }
    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if !self
            .native
            .as_ref()
            .is_some_and(|native| native.window.id() == window_id)
        {
            return;
        }
        if let Some(adapter) = &mut self.accessibility.adapter {
            adapter.process_event(&self.native.as_ref().unwrap().window, &event);
        }
        match event {
            WindowEvent::CloseRequested => {
                self.bar.picker.close();
                self.clear_input();
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.redraw() {
                    self.fail(event_loop, error);
                }
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                self.stop_autoscroll();
                self.request_redraw()
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.view.input.modifiers = modifiers.state();
                self.bar.view.input.modifiers = modifiers.state();
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => match self.prepare() {
                Ok(pointer_changed) => {
                    let changed = self.keyboard_input(
                        &event.logical_key,
                        event.text.as_deref(),
                        event.state,
                        event.repeat,
                    );
                    if pointer_changed || changed {
                        self.request_redraw();
                    }
                }
                Err(error) => self.fail(event_loop, error),
            },
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer.position = Some((position.x, position.y));
                match self.prepare() {
                    Ok(pointer_changed) => {
                        let scale = self.native.as_ref().unwrap().window.scale_factor();
                        let dragged = self.drag_pointer(scale);
                        if pointer_changed || dragged {
                            self.request_redraw();
                        }
                    }
                    Err(error) => self.fail(event_loop, error),
                }
            }
            WindowEvent::MouseWheel { delta, .. } => match self.prepare() {
                Ok(pointer_changed) => {
                    self.stop_autoscroll();
                    let scale = self.native.as_ref().unwrap().window.scale_factor();
                    let scrolled = self.mouse_wheel(delta, scale);
                    if scrolled {
                        self.update_cursor();
                    }
                    if pointer_changed || scrolled {
                        self.request_redraw();
                    }
                }
                Err(error) => self.fail(event_loop, error),
            },
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                ..
            } if self.stop_autoscroll() => {}
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Middle,
                ..
            } => match self.prepare() {
                Ok(pointer_changed) => {
                    let scale = self.native.as_ref().unwrap().window.scale_factor();
                    if self.start_autoscroll(scale) || pointer_changed {
                        self.request_redraw();
                    }
                }
                Err(error) => self.fail(event_loop, error),
            },
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                // Fresh layout handles input arriving ahead of a scheduled redraw.
                match self.prepare() {
                    Ok(pointer_changed) => {
                        // Dispatch even if preparation already changed pointer feedback.
                        let input_changed = self.mouse_input(state);
                        if pointer_changed || input_changed {
                            self.request_redraw();
                        }
                    }
                    Err(error) => self.fail(event_loop, error),
                }
            }
            WindowEvent::Focused(false) => {
                if self.clear_input() {
                    self.request_redraw();
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.stop_autoscroll();
                let scrollbar_changed = self.view.cancel_scrollbar();
                let pointer_changed = self.pointer.clear();
                let bar_changed = self.bar.pointer.clear();
                if scrollbar_changed || pointer_changed || bar_changed {
                    self.request_redraw();
                }
            }
            _ => {}
        }
    }
}
mod browser;
#[cfg(test)]
mod browser_tests;
