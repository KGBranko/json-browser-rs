use super::*;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) struct DocumentFile(pub(super) PathBuf);
impl DocumentFile {
    pub(super) fn new(document: &Value) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "json-browser-reload-{}-{stamp}-{}.json",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        use std::io::Write;
        file.write_all(document.to_string().as_bytes()).unwrap();
        Self(path)
    }
    pub(super) fn write(&self, text: &str) {
        std::fs::write(&self.0, text).unwrap();
    }
}
impl Drop for DocumentFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn document() -> Value {
    json!({"version":1,"title":"Reload fixture","state":{"count":0,"name":"Ada"},"root":{"type":"container","layout":{"gap":12,"padding":20},"children":[{"id":"paragraph","type":"text","text":"Long text wrapping into several lines. ".repeat(40)},{"id":"field","type":"input","value":{"state":"name"}},{"id":"button","type":"button","text":"Add","onClick":{"action":"add","path":"count","value":1}},{"id":"counter","type":"text","text":{"state":"count"}}]}})
}

#[test]
fn missing_local_font_preserves_the_open_document_and_scroll() {
    let mut app = app(None);
    let before = app.engine.root();
    let generation = app.document_generation;
    let mut candidate = document();
    candidate["fonts"] = json!({"Display":"missing-font/face.ttf"});
    let file = DocumentFile::new(&candidate);
    let scroll = app.view.scroll_y();
    let error = app
        .navigate(file.0.to_str().unwrap())
        .unwrap_err()
        .to_string();
    assert!(error.contains("missing-font/face.ttf"), "{error}");
    assert_eq!(app.document_generation, generation);
    assert_eq!(app.engine.root(), before);
    assert_eq!(app.view.scroll_y(), scroll);
}
pub(super) fn app(source: Option<PathBuf>) -> App {
    let mut engine = load(source.as_deref()).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 320.0, 160.0).unwrap();
    App {
        engine,
        view,
        source: source.clone().map(Source::File),
        watch: None,
        development: development::Session::default(),
        loader: None,
        image_loader: None,
        image_busy: None,
        api_loader: None,
        api_busy: None,
        store: None,
        persistence: None,
        storage_status: None,
        load_id: 0,
        document_generation: 1,
        external: Default::default(),
        #[cfg(feature = "ex2")]
        ex2: None,
        #[cfg(feature = "ex2")]
        pending_ex2: None,
        #[cfg(feature = "ex2")]
        component_worker: None,
        #[cfg(feature = "ex2")]
        component_status: None,
        #[cfg(feature = "component-pilot")]
        pilot: None,
        #[cfg(feature = "ex1")]
        ex1: None,
        #[cfg(feature = "ex1")]
        pending_ex1: None,
        #[cfg(feature = "ex1")]
        calculation_worker: None,
        #[cfg(feature = "ex1")]
        calculation_status: None,
        pending_load: None,
        load_status: None,
        clipboard: clipboard::Clipboard::default(),
        clipboard_status: None,
        history: History::new(source.map(Source::File)),
        bar: BrowserBar::new().unwrap(),
        bar_focus: false,
        tab_command: None,
        renderer: CpuBackend::new(),
        native: None,
        accessibility: Default::default(),
        pointer: PointerInput::default(),
        error: None,
        debug: false,
    }
}
pub(super) fn pixels(app: &mut App) -> Vec<u8> {
    app.renderer
        .render(
            &app.view,
            &app.engine,
            (320, 160),
            1.0,
            app.pointer.hovered,
            app.pointer.pressed,
        )
        .unwrap()
        .data_as_u8_slice()
        .to_vec()
}

#[test]
fn watch_coalesces_saves_recovers_after_errors_and_stops_on_navigation() {
    let file = DocumentFile::new(&document());
    let mut app = app(Some(file.0.clone()));
    let now = std::time::Instant::now();
    assert!(app.poll_watch(now).is_none());
    app.watch = watch::FileWatch::from_args(&["--watch".into(), file.0.clone().into()]).unwrap();
    let mut tick = app.poll_watch(now).unwrap();
    let mut next = |app: &mut App| tick = app.poll_watch(tick).unwrap();
    let generation = app.document_generation;
    app.engine.write_state("count", json!(17)).unwrap();
    file.write("{");
    next(&mut app);
    file.write("{ bad json");
    next(&mut app);
    assert!(app.load_status.is_none());
    next(&mut app);
    assert!(app.load_status.as_ref().unwrap().contains("Load failed"));
    assert_eq!(app.document_generation, generation);
    assert_eq!(app.engine.state("count"), Some(&json!(17)));
    let attempt = app.load_id;
    next(&mut app);
    assert_eq!(app.load_id, attempt);

    let mut repaired = document();
    repaired["title"] = json!("Saved by replacement");
    let replacement = DocumentFile::new(&repaired);
    std::fs::rename(&replacement.0, &file.0).unwrap();
    next(&mut app);
    next(&mut app);
    assert_eq!(app.engine.title, "Saved by replacement");
    assert!(app.load_status.is_none());
    assert_eq!(app.document_generation, generation + 1);
    assert_eq!(app.engine.state("count"), Some(&json!(0)));

    file.write(&document().to_string());
    next(&mut app);
    app.reload().unwrap();
    next(&mut app);
    assert_eq!(app.document_generation, generation + 2);
    app.open_document(None, "open demo").unwrap();
    assert!(app.poll_watch(tick).is_none());
}

#[test]
fn watch_launch_requires_one_local_document() {
    for args in [
        vec!["--watch"],
        vec!["--watch", "--validate"],
        vec!["--watch", "a.json", "b.json"],
        vec!["--watch", "https://example.com/app.json"],
        vec!["--watch", "http://127.0.0.1/app.json"],
    ] {
        let args = args.into_iter().map(Into::into).collect::<Vec<_>>();
        assert!(watch::FileWatch::from_args(&args).is_err());
    }
}

#[test]
fn successful_file_reload_resets_state_scroll_focus_and_held_input_before_releases() {
    let file = DocumentFile::new(&document());
    let mut app = app(Some(file.0.clone()));
    app.engine.write_state("count", json!(42)).unwrap();
    app.view.sync(&mut app.engine, 320.0, 160.0).unwrap();
    assert!(app.view.scroll_by(10_000.0));
    let button = app.engine.find("button").unwrap();
    app.view.set_focus(&app.engine, Some(button), true);
    assert!(app.keyboard_input(
        &Key::Named(NamedKey::Space),
        None,
        ElementState::Pressed,
        false
    ));
    app.pointer.position = Some((0.0, 0.0));
    app.pointer.hovered = Some(button);
    app.pointer.press();
    let before = pixels(&mut app);
    let mut replacement = document();
    replacement["title"] = json!("Reloaded title");
    replacement["state"]["count"] = json!(7);
    replacement["state"]["name"] = json!("Fresh");
    replacement["root"]["children"][0]["text"] = json!("Replacement");
    file.write(&replacement.to_string());
    assert!(app.keyboard_input(
        &Key::Named(NamedKey::F5),
        None,
        ElementState::Pressed,
        false
    ));
    assert_eq!(app.engine.title, "Reloaded title");
    assert_eq!(app.engine.state("count"), Some(&json!(7)));
    assert_eq!(app.engine.state("name"), Some(&json!("Fresh")));
    assert_eq!(app.source, Some(Source::File(file.0.clone())));
    assert_eq!(app.view.scroll_y(), 0.0);
    assert_eq!(app.view.viewport_rect().width(), 320.0);
    assert_eq!(app.view.viewport_rect().height(), 160.0);
    assert!(app.view.input.focused.is_none() && app.view.input.held.is_none());
    assert!(app.pointer.pressed.is_none());
    assert_eq!(app.pointer.position, Some((0.0, 0.0)));
    assert!(!app.keyboard_input(
        &Key::Named(NamedKey::Space),
        None,
        ElementState::Released,
        false
    ));
    assert!(!app.mouse_input(ElementState::Released));
    assert_eq!(app.engine.state("count"), Some(&json!(7)));
    assert_ne!(before, pixels(&mut app));
    assert!(app.error.is_none());
    // The replacement still uses the normal selective mutation path.
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    app.engine
        .click(app.engine.find("button").unwrap())
        .unwrap();
    assert_eq!(
        app.engine
            .metrics()
            .bindings_recomputed_for_last_change
            .len(),
        1
    );
    assert_eq!(
        app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        ids
    );
}

#[test]
fn failed_reload_preserves_live_state_nodes_bindings_layout_input_pixels_and_pending_work() {
    let file = DocumentFile::new(&document());
    let mut app = app(Some(file.0.clone()));
    let field = app.engine.find("field").unwrap();
    app.engine.edit_text(field, "Unsaved name".into()).unwrap();
    app.view.sync(&mut app.engine, 320.0, 160.0).unwrap();
    app.view.scroll_by(10_000.0);
    app.view.set_focus(&app.engine, Some(field), true);
    app.view.input.modifiers = ModifiersState::CONTROL;
    app.keyboard_input(
        &Key::Character("a".into()),
        None,
        ElementState::Pressed,
        false,
    );
    let button = app.engine.find("button").unwrap();
    app.pointer.position = Some((12.0, 20.0));
    app.pointer.hovered = Some(button);
    app.pointer.press();
    // Queued work from an earlier state mutation must survive a failed reload too.
    app.engine.write_state("count", json!(9)).unwrap();
    let nodes: Vec<_> = app
        .engine
        .nodes()
        .map(|(id, node)| {
            (
                id,
                node.text.as_ref().map(|text| text.as_ptr()),
                node.bindings.clone(),
            )
        })
        .collect();
    let engine_metrics = format!("{:?}", app.engine.metrics());
    let dirty = format!("{:?}", app.engine.pending_work());
    let rects = app.view.rects.clone();
    let order = app.view.order.clone();
    let view_metrics = app.view.metrics;
    let scroll = app.view.scroll_y();
    let offset = app.view.input.offset_x;
    let selection = (
        app.view.input.selection.anchor(),
        app.view.input.selection.focus(),
    );
    let shapes: Vec<_> = app
        .view
        .order
        .iter()
        .filter_map(|id| {
            app.view
                .text(*id)
                .map(|text| (*id, text.shape_count, text as *const view::TextBox))
        })
        .collect();
    let before = pixels(&mut app);
    let mut invalid = document();
    invalid["root"]["children"][2]["onClick"]["path"] = json!("missing");
    for contents in [
        "{broken".to_owned(),
        invalid.to_string(),
        json!({"version":999,"title":"Bad","root":{"type":"text","text":"wrong"}}).to_string(),
    ] {
        file.write(&contents);
        assert!(!app.keyboard_input(
            &Key::Character("r".into()),
            Some("r"),
            ElementState::Pressed,
            false
        ));
        assert_eq!(app.engine.title, "Reload fixture");
        assert_eq!(app.engine.state("count"), Some(&json!(9)));
        assert_eq!(app.engine.state("name"), Some(&json!("Unsaved name")));
        assert_eq!(
            app.engine
                .nodes()
                .map(|(id, node)| (
                    id,
                    node.text.as_ref().map(|text| text.as_ptr()),
                    node.bindings.clone()
                ))
                .collect::<Vec<_>>(),
            nodes
        );
        assert_eq!(format!("{:?}", app.engine.metrics()), engine_metrics);
        assert_eq!(format!("{:?}", app.engine.pending_work()), dirty);
        assert_eq!(app.view.rects, rects);
        assert_eq!(app.view.order, order);
        assert_eq!(app.view.metrics, view_metrics);
        assert_eq!(app.view.scroll_y(), scroll);
        assert_eq!(app.view.input.focused, Some(field));
        assert_eq!(app.view.input.offset_x, offset);
        assert_eq!(
            (
                app.view.input.selection.anchor(),
                app.view.input.selection.focus()
            ),
            selection
        );
        assert_eq!(app.pointer.hovered, Some(button));
        assert_eq!(app.pointer.pressed, Some(button));
        assert_eq!(app.pointer.position, Some((12.0, 20.0)));
        assert_eq!(
            app.view
                .order
                .iter()
                .filter_map(|id| app.view.text(*id).map(|text| (
                    *id,
                    text.shape_count,
                    text as *const view::TextBox
                )))
                .collect::<Vec<_>>(),
            shapes
        );
        assert_eq!(before, pixels(&mut app));
        assert!(app.error.is_none());
    }
    std::fs::remove_file(&file.0).unwrap();
    let error = app.reload().unwrap_err().to_string();
    assert!(error.contains(file.0.to_str().unwrap()));
    assert_eq!(format!("{:?}", app.engine.pending_work()), dirty);
    assert_eq!(app.engine.state("count"), Some(&json!(9)));
    app.source = Some(Source::File(std::env::temp_dir()));
    assert!(app.reload().is_err());
    assert_eq!(app.view.input.focused, Some(field));
    // Recover after errors using the same original file path.
    app.source = Some(Source::File(file.0.clone()));
    file.write(&document().to_string());
    app.reload().unwrap();
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
}

#[test]
fn reload_shortcuts_ignore_repeats_releases_modified_keys_and_plain_typing() {
    let file = DocumentFile::new(&document());
    let mut app = app(Some(file.0.clone()));
    app.engine.write_state("count", json!(5)).unwrap();
    for (key, state, repeat, modifiers) in [
        (
            Key::Named(NamedKey::F5),
            ElementState::Pressed,
            true,
            ModifiersState::empty(),
        ),
        (
            Key::Named(NamedKey::F5),
            ElementState::Released,
            false,
            ModifiersState::empty(),
        ),
        (
            Key::Named(NamedKey::F5),
            ElementState::Pressed,
            false,
            ModifiersState::SHIFT,
        ),
        (
            Key::Character("r".into()),
            ElementState::Pressed,
            false,
            ModifiersState::CONTROL | ModifiersState::ALT,
        ),
        (
            Key::Character("r".into()),
            ElementState::Pressed,
            false,
            ModifiersState::CONTROL | ModifiersState::SHIFT,
        ),
    ] {
        app.view.input.modifiers = modifiers;
        assert!(!app.keyboard_input(&key, None, state, repeat));
        assert_eq!(app.engine.state("count"), Some(&json!(5)));
    }
    let field = app.engine.find("field").unwrap();
    app.view.set_focus(&app.engine, Some(field), true);
    app.view.input.modifiers = ModifiersState::empty();
    assert!(app.keyboard_input(
        &Key::Character("r".into()),
        Some("r"),
        ElementState::Pressed,
        false
    ));
    assert_eq!(app.engine.state("name"), Some(&json!("Adar")));
    app.view.input.modifiers = ModifiersState::CONTROL;
    assert!(app.keyboard_input(
        &Key::Character("R".into()),
        Some("R"),
        ElementState::Pressed,
        false
    ));
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
    assert_eq!(app.view.input.modifiers, ModifiersState::CONTROL);
    app.engine.write_state("count", json!(3)).unwrap();
    app.view.input.modifiers = ModifiersState::SUPER;
    assert!(app.keyboard_input(
        &Key::Character("r".into()),
        None,
        ElementState::Pressed,
        false
    ));
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
}

#[test]
fn embedded_reload_uses_compiled_demo_and_discards_dynamic_session_content() {
    let mut app = app(None);
    app.engine.write_state("count", json!(12)).unwrap();
    let node =
        serde_json::from_value(json!({"id":"session-only","type":"text","text":"Added"})).unwrap();
    app.engine.append_child(app.engine.root(), node).unwrap();
    app.reload().unwrap();
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
    assert!(app.engine.find("session-only").is_none());
    assert!(app.source.is_none());
    assert_eq!(app.engine.metrics().nodes_created, 6);
}
