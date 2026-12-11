use crate::{
    App,
    clipboard::{Clipboard, MAX_CLIPBOARD_BYTES, TestClipboard},
    reload_tests::{self, DocumentFile},
};
use parley::{Affinity, Cursor, Selection};
use serde_json::{Value, json};
use winit::{
    event::ElementState,
    keyboard::{Key, ModifiersState, NamedKey},
};

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../examples/textarea.json")).unwrap()
}
fn app(doc: &Value) -> App {
    let file = DocumentFile::new(doc);
    let mut app = reload_tests::app(Some(file.0.clone()));
    app.clipboard = Clipboard::Test(TestClipboard::default());
    app.sync_views(360.0, 500.0).unwrap();
    app
}
fn memory(app: &mut App) -> &mut TestClipboard {
    let Clipboard::Test(memory) = &mut app.clipboard else {
        panic!("test clipboard required")
    };
    memory
}

#[test]
fn document_actions_focus_and_copy_from_the_clicked_row() {
    let doc = serde_json::from_str(include_str!("../../../examples/packing-list.json")).unwrap();
    let mut app = app(&doc);
    let repeat = app.engine.find("items").unwrap();
    let rename = app.engine.find_repeated(repeat, "map", "rename").unwrap();
    let name = app.engine.find_repeated(repeat, "map", "name").unwrap();
    let copy = app.engine.find_repeated(repeat, "map", "copy").unwrap();
    app.view.activate_control(&mut app.engine, rename).unwrap();
    assert!(app.handle_document_actions());
    assert_eq!(app.view.input.focused, Some(name));
    app.view.activate_control(&mut app.engine, copy).unwrap();
    app.handle_document_actions();
    app.handle_document_actions();
    assert_eq!(memory(&mut app).text, "1 × Map");
    assert_eq!(memory(&mut app).writes, 1);
    assert_eq!(memory(&mut app).reads, 0);
    app.engine
        .write_item(
            "items",
            "map",
            "name",
            json!("x".repeat(MAX_CLIPBOARD_BYTES)),
        )
        .unwrap();
    app.view.activate_control(&mut app.engine, copy).unwrap();
    app.handle_document_actions();
    assert_eq!(memory(&mut app).text, "1 × Map");
    assert_eq!(memory(&mut app).writes, 1);
    assert!(app.clipboard_status.as_deref().unwrap().contains("2 MiB"));
}
fn key(
    app: &mut App,
    key: Key,
    modifiers: ModifiersState,
    state: ElementState,
    repeat: bool,
) -> bool {
    app.sync_views(360.0, 500.0).unwrap();
    app.view.input.modifiers = modifiers;
    let changed = app.keyboard_input(&key, None, state, repeat);
    app.sync_views(360.0, 500.0).unwrap();
    changed
}
fn shortcut(app: &mut App, c: &str) -> bool {
    key(
        app,
        Key::Character(c.into()),
        ModifiersState::CONTROL,
        ElementState::Pressed,
        false,
    )
}
fn focus(app: &mut App, author: &str) {
    app.sync_views(360.0, 500.0).unwrap();
    app.bar_focus = false;
    app.bar.view.set_focus(&app.bar.engine, None, false);
    app.view
        .set_focus(&app.engine, app.engine.find(author), true);
}
fn select(app: &mut App, start: usize, end: usize) {
    let id = app.view.input.focused.unwrap();
    let p = &app.view.text(id).unwrap().paragraph;
    app.view.input.selection = Selection::new(
        Cursor::from_byte_index(p, start, Affinity::Downstream),
        Cursor::from_byte_index(p, end, Affinity::Upstream),
    );
}

fn point_at(view: &crate::view::View, id: json_browser_engine::NodeId, index: usize) -> (f64, f64) {
    let paragraph = &view.text(id).unwrap().paragraph;
    let caret =
        Cursor::from_byte_index(paragraph, index, Affinity::Downstream).geometry(paragraph, 1.0);
    let field = view.rects[&id];
    let padding = f64::from(crate::view::BUTTON_PADDING);
    let offset = if view.input.focused == Some(id) {
        view.input.offset_x
    } else {
        0.0
    };
    (
        field.x0 + padding + caret.x0 + 0.1 - offset,
        view.origin_y - view.scroll_y() + field.y0 + padding + (caret.y0 + caret.y1) / 2.0,
    )
}

fn move_pointer(app: &mut App, position: (f64, f64)) -> bool {
    app.pointer.position = Some(position);
    app.bar.pointer.position = Some(position);
    app.pointer.update_hit(&app.view, &app.engine, 1.0);
    app.bar
        .pointer
        .update_hit(&app.bar.view, &app.bar.engine, 1.0);
    app.drag_pointer(1.0)
}

#[test]
fn drag_selection_in_either_direction_copies_replaces_and_undoes_in_one_field() {
    let mut doc = fixture();
    doc["state"]["notes"] = json!(
        "First line\nSecond line with enough words to wrap across several visual lines at this width."
    );
    for (field, anchor, end) in [("title", 1, 8), ("notes", 3, 73), ("notes", 73, 3)] {
        let mut app = app(&doc);
        let id = app.engine.find(field).unwrap();
        app.view.reveal_control(id);
        let original = app.engine.node(id).unwrap().text.clone().unwrap();
        let start = point_at(&app.view, id, anchor);
        let finish = point_at(&app.view, id, end);
        let metrics = app.engine.metrics().binding_evaluation_count;
        move_pointer(&mut app, start);
        app.mouse_input(ElementState::Pressed);
        assert!(move_pointer(&mut app, finish));
        app.mouse_input(ElementState::Released);
        assert!(!move_pointer(&mut app, start));
        let selection = app.view.input.selection;
        assert_eq!(
            (selection.anchor().index(), selection.focus().index()),
            (anchor, end)
        );
        assert_eq!(app.engine.metrics().binding_evaluation_count, metrics);
        let range = anchor.min(end)..anchor.max(end);
        shortcut(&mut app, "c");
        assert_eq!(memory(&mut app).text, original[range.clone()]);
        app.view.input.modifiers = ModifiersState::empty();
        assert!(app.keyboard_input(
            &Key::Character("X".into()),
            Some("X"),
            ElementState::Pressed,
            false
        ));
        let mut replaced = original.clone();
        replaced.replace_range(range, "X");
        assert_eq!(app.engine.state(field), Some(&json!(replaced)));
        assert!(shortcut(&mut app, "z"));
        assert_eq!(app.engine.state(field), Some(&json!(original)));
        let restored = app.view.input.selection;
        assert_eq!(
            (restored.anchor(), restored.focus()),
            (selection.anchor(), selection.focus())
        );
    }
}

#[test]
fn document_text_copies_one_wrapped_block_in_either_direction() {
    let mut doc = fixture();
    let text = "Café with several words that wrap across the viewport.\nSecond line ends here.";
    doc["state"]["notes"] = json!(text);
    for (anchor, end) in [(2, 68), (68, 2)] {
        let mut app = app(&doc);
        let id = app.engine.find("mirror").unwrap();
        app.view.reveal_control(id);
        let p = &app.view.text(id).unwrap().paragraph;
        assert!(p.len() >= 3);
        // Document text has no field padding.
        let position = |index| {
            let caret = Cursor::from_byte_index(p, index, Affinity::Downstream).geometry(p, 1.0);
            let rect = app.view.rects[&id];
            (
                rect.x0 + caret.x0 + 0.1,
                app.view.origin_y - app.view.scroll_y() + rect.y0 + (caret.y0 + caret.y1) / 2.0,
            )
        };
        let start = position(anchor);
        let finish = position(end);
        move_pointer(&mut app, start);
        app.mouse_input(ElementState::Pressed);
        assert!(move_pointer(&mut app, finish));
        app.mouse_input(ElementState::Released);
        assert!(!move_pointer(&mut app, start));
        assert_eq!(app.view.input.focused, None);
        shortcut(&mut app, "c");
        assert_eq!(memory(&mut app).text, text[2..68]);
        shortcut(&mut app, "x");
        shortcut(&mut app, "v");
        assert_eq!(memory(&mut app).writes, 1);
        assert_eq!(memory(&mut app).reads, 0);
        assert_eq!(app.engine.state("notes"), Some(&json!(text)));
        if anchor == 2 {
            let blank = (1.0, app.view.origin_y + 1.0);
            move_pointer(&mut app, blank);
            app.mouse_input(ElementState::Pressed);
            app.mouse_input(ElementState::Released);
        } else {
            app.engine.write_state("notes", json!("短")).unwrap();
        }
        shortcut(&mut app, "c");
        assert_eq!(app.view.input.document_text, None);
        assert_eq!(memory(&mut app).writes, 1);
    }
}

#[test]
fn drag_from_inline_link_copies_paragraph_text_without_activating_it() {
    let doc = json!({"version":1,"title":"Reader","root":{"type":"paragraph","id":"p","runs":[
        "See ", {"text":"the lengthy bilingual arrival information", "external":"https://example.org/arrival"},
        " before ", {"text":"the meeting", "href":"meeting.json"}, "."
    ]}});
    let mut app = app(&doc);
    let p = app.engine.find("p").unwrap();
    let links = &app.engine.node(p).unwrap().children;
    let first = links[0];
    let second = links[1];
    assert!(app.view.text(first).is_none());
    assert!(app.view.text(second).is_none());
    let point = |index| {
        let layout = &app.view.text(p).unwrap().paragraph;
        let caret =
            Cursor::from_byte_index(layout, index, Affinity::Downstream).geometry(layout, 1.);
        let rect = app.view.rects[&p];
        (
            rect.x0 + caret.x0 + 0.1,
            rect.y0 + app.view.origin_y + (caret.y0 + caret.y1) / 2.,
        )
    };
    let (start, end) = (point(8), point(0));
    move_pointer(&mut app, start);
    assert_eq!(app.pointer.hovered, Some(first));
    app.mouse_input(ElementState::Pressed);
    move_pointer(&mut app, end);
    app.mouse_input(ElementState::Released);
    shortcut(&mut app, "c");
    assert_eq!(memory(&mut app).text, "See the ");
    assert!(app.engine.take_external_request().is_none());
    app.engine.click(second).unwrap();
    assert_eq!(
        app.engine.take_navigation_request().as_deref(),
        Some("meeting.json")
    );
}

#[test]
fn dragging_from_the_address_across_the_document_keeps_the_original_field() {
    let mut app = app(&fixture());
    app.bar
        .engine
        .write_state("address", "saved address".into())
        .unwrap();
    app.sync_views(360.0, 500.0).unwrap();
    let address = app.bar.engine.find("address").unwrap();
    let start = point_at(&app.bar.view, address, 2);
    move_pointer(&mut app, start);
    app.mouse_input(ElementState::Pressed);
    let button = app.engine.find("enable").unwrap();
    app.view.reveal_control(button);
    let center = app.view.rects[&button].center();
    let outside = (center.x, center.y + app.view.origin_y - app.view.scroll_y());
    assert!(move_pointer(&mut app, outside));
    app.mouse_input(ElementState::Released);
    assert!(app.bar_focus);
    assert_eq!(app.bar.view.input.focused, Some(address));
    assert_eq!(app.bar.view.input.selection.anchor().index(), 2);
    assert_eq!(app.engine.state("enabled"), Some(&json!(true)));
    assert!(!move_pointer(&mut app, start));
}

#[test]
fn clipboard_shortcuts_require_one_explicit_press_on_an_enabled_editable_target() {
    let mut app = app(&fixture());
    memory(&mut app).text = "synthetic sentinel".into();
    assert!(!shortcut(&mut app, "v")); // No focus.
    focus(&mut app, "enable");
    assert!(!shortcut(&mut app, "v")); // Button.
    focus(&mut app, "notes");
    assert!(!shortcut(&mut app, "c")); // Collapsed selection.
    for (state, repeat, modifiers) in [
        (ElementState::Released, false, ModifiersState::CONTROL),
        (ElementState::Pressed, true, ModifiersState::CONTROL),
        (
            ElementState::Pressed,
            false,
            ModifiersState::CONTROL | ModifiersState::ALT,
        ),
        (
            ElementState::Pressed,
            false,
            ModifiersState::CONTROL | ModifiersState::SHIFT,
        ),
    ] {
        assert!(!key(
            &mut app,
            Key::Character("v".into()),
            modifiers,
            state,
            repeat
        ));
    }
    assert_eq!((memory(&mut app).reads, memory(&mut app).writes), (0, 0));
    app.engine.write_state("enabled", json!(false)).unwrap();
    assert!(!shortcut(&mut app, "v"));
    assert!(app.view.input.focused.is_none());
    app.engine.write_state("enabled", json!(true)).unwrap();
    focus(&mut app, "notes");
    app.engine.write_state("visible", json!(false)).unwrap();
    assert!(!shortcut(&mut app, "v"));
    assert_eq!(memory(&mut app).reads, 0);
    app.engine.write_state("visible", json!(true)).unwrap();
    focus(&mut app, "notes");
    shortcut(&mut app, "a");
    let before = app.engine.metrics().binding_evaluation_count;
    assert!(!key(
        &mut app,
        Key::Character("C".into()),
        ModifiersState::SUPER,
        ElementState::Pressed,
        false
    ));
    assert_eq!(memory(&mut app).text, "First line\nSecond line");
    assert_eq!(app.engine.metrics().binding_evaluation_count, before);
    assert_eq!(memory(&mut app).writes, 1);
    // Conventional Insert/Delete alternatives use the same once-on-press path.
    assert!(!key(
        &mut app,
        Key::Named(NamedKey::Insert),
        ModifiersState::CONTROL,
        ElementState::Pressed,
        false
    ));
    assert!(key(
        &mut app,
        Key::Named(NamedKey::Delete),
        ModifiersState::SHIFT,
        ElementState::Pressed,
        false
    ));
    assert_eq!(app.engine.state("notes"), Some(&json!("")));
    assert!(key(
        &mut app,
        Key::Named(NamedKey::Insert),
        ModifiersState::SHIFT,
        ElementState::Pressed,
        false
    ));
    assert_eq!(
        app.engine.state("notes"),
        Some(&json!("First line\nSecond line"))
    );
    let notes = app.engine.find("notes").unwrap();
    app.engine.remove_subtree(notes).unwrap();
    let reads = memory(&mut app).reads;
    assert!(!shortcut(&mut app, "v"));
    assert_eq!(memory(&mut app).reads, reads);
}

#[test]
fn clipboard_cut_paste_unicode_selection_and_failures_preserve_identity_and_exact_work() {
    let mut app = app(&fixture());
    app.engine
        .write_state("notes", json!("Aé🦀e\u{301}Z"))
        .unwrap();
    app.sync_views(360.0, 500.0).unwrap();
    focus(&mut app, "notes");
    let ids = app.view.ids.clone();
    let title = app.engine.find("title").unwrap();
    select(&mut app, 1, "Aé🦀e\u{301}".len());
    memory(&mut app).fail_write = true;
    let selected = app.view.input.selection.text_range();
    assert!(!shortcut(&mut app, "x"));
    assert_eq!(app.engine.state("notes"), Some(&json!("Aé🦀e\u{301}Z")));
    assert_eq!(app.view.input.selection.text_range(), selected);
    assert!(
        app.clipboard_status
            .as_ref()
            .unwrap()
            .contains("could not write")
    );
    memory(&mut app).fail_write = false;
    assert!(shortcut(&mut app, "x"));
    assert_eq!(memory(&mut app).text, "é🦀e\u{301}");
    assert_eq!(app.engine.state("notes"), Some(&json!("AZ")));
    assert_eq!(app.view.input.selection.focus().index(), 1);
    assert_eq!(
        app.engine
            .metrics()
            .bindings_recomputed_for_last_change
            .len(),
        2
    );
    assert!(app.clipboard_status.is_none());
    memory(&mut app).fail_read = true;
    assert!(!shortcut(&mut app, "v"));
    assert_eq!(app.engine.state("notes"), Some(&json!("AZ")));
    memory(&mut app).fail_read = false;
    assert!(shortcut(&mut app, "v"));
    assert_eq!(app.engine.state("notes"), Some(&json!("Aé🦀e\u{301}Z")));
    assert_eq!(
        app.view.input.selection.focus().index(),
        "Aé🦀e\u{301}".len()
    );
    assert_eq!(app.view.ids, ids);
    assert_eq!(app.view.text(title).unwrap().shape_count, 1);
    let metrics = app.view.metrics;
    let evaluations = app.engine.metrics().binding_evaluation_count;
    shortcut(&mut app, "a");
    shortcut(&mut app, "c");
    assert!(shortcut(&mut app, "v")); // Equal replacement collapses selection only.
    assert_eq!(app.engine.metrics().binding_evaluation_count, evaluations);
    assert!(
        app.engine
            .metrics()
            .bindings_recomputed_for_last_change
            .is_empty()
    );
    assert_eq!(app.view.metrics, metrics);
    assert_eq!(app.view.ids, ids);
}

#[test]
fn clipboard_normalizes_external_text_bounds_edits_and_preserves_rejected_selections() {
    let mut app = app(&fixture());
    focus(&mut app, "notes");
    shortcut(&mut app, "a");
    memory(&mut app).text = "é\r\n🦀\rthird\nfourth\u{2028}fifth\u{2029}sixth\tend\0\u{7f}".into();
    assert!(shortcut(&mut app, "v"));
    assert_eq!(
        app.engine.state("notes"),
        Some(&json!("é\n🦀\nthird\nfourth\nfifth\nsixth end"))
    );
    shortcut(&mut app, "a");
    shortcut(&mut app, "c");
    focus(&mut app, "title");
    shortcut(&mut app, "a");
    assert!(shortcut(&mut app, "v"));
    assert_eq!(
        app.engine.state("title"),
        Some(&json!("é 🦀 third fourth fifth sixth end"))
    );
    shortcut(&mut app, "a");
    let value = app.engine.state("title").cloned();
    let selection = app.view.input.selection.text_range();
    for empty in ["", "\0\u{7f}"] {
        memory(&mut app).text = empty.into();
        assert!(!shortcut(&mut app, "v"));
        assert_eq!(app.engine.state("title").cloned(), value);
        assert_eq!(app.view.input.selection.text_range(), selection);
    }
    memory(&mut app).text = "x".repeat(MAX_CLIPBOARD_BYTES + 1);
    assert!(!shortcut(&mut app, "v"));
    assert_eq!(app.engine.state("title").cloned(), value);
    assert_eq!(app.view.input.selection.text_range(), selection);
    assert!(app.clipboard_status.as_ref().unwrap().contains("2 MiB"));
    // Result bound is checked before constructing the replacement string.
    memory(&mut app).text = "x".repeat(MAX_CLIPBOARD_BYTES);
    select(&mut app, 0, 0);
    assert!(!shortcut(&mut app, "v"));
    assert_eq!(app.engine.state("title").cloned(), value);
    let mut shared = fixture();
    shared["root"]["children"]
        .as_array_mut()
        .unwrap()
        .push(json!({"type":"input","value":{"state":"notes"}}));
    shared["state"]["notes"] = json!("single line");
    let mut app = self::app(&shared);
    focus(&mut app, "notes");
    shortcut(&mut app, "a");
    memory(&mut app).text = "two\nlines".into();
    assert!(!shortcut(&mut app, "v"));
    assert_eq!(app.engine.state("notes"), Some(&json!("single line")));
    assert_eq!(app.view.input.selection.text_range(), 0..11);
}

#[test]
fn clipboard_task_notes_are_selective_and_address_paste_never_navigates_implicitly() {
    let doc: Value =
        serde_json::from_str(include_str!("../../../examples/task-manager.json")).unwrap();
    let mut app = app(&doc);
    app.engine.write_state("showNotes", json!(true)).unwrap();
    app.sync_views(360.0, 500.0).unwrap();
    let cards = app.engine.find("task-cards").unwrap();
    let notes = app.engine.find_repeated(cards, "plan", "notes").unwrap();
    app.view.set_focus(&app.engine, Some(notes), true);
    shortcut(&mut app, "a");
    let ids = app.view.ids.clone();
    let progress = app.engine.find("progress").unwrap();
    let shape_count = app.view.text(progress).unwrap().shape_count;
    let original_tasks = app.engine.state("tasks").unwrap().clone();
    memory(&mut app).text = "First\r\nSecond".into();
    let revision = app.engine.persistent_revision();
    assert!(shortcut(&mut app, "v"));
    assert_eq!(
        app.engine.state("tasks").unwrap()[0]["notes"],
        json!("First\nSecond")
    );
    assert_eq!(app.engine.state("tasks").unwrap()[1], original_tasks[1]);
    assert_eq!(app.engine.persistent_revision(), revision + 1);
    assert_eq!(app.view.text(progress).unwrap().shape_count, shape_count);
    assert_eq!(app.view.ids, ids);
    assert_eq!(
        app.engine
            .metrics()
            .bindings_recomputed_for_last_change
            .len(),
        2
    );
    app.engine
        .validate_persistent_state(
            &json!({"tasks":app.engine.state("tasks").unwrap()})
                .as_object()
                .unwrap()
                .clone(),
        )
        .unwrap();
    shortcut(&mut app, "c"); // Collapsed selection: clipboard stays external.
    assert!(shortcut(&mut app, "l"));
    let doc_evals = app.engine.metrics().binding_evaluation_count;
    let doc_view = app.view.metrics;
    let source = app.source.clone();
    let history_len = app.history.entries.len();
    memory(&mut app).text = "https://example.com/app.json\r\n".into();
    assert!(shortcut(&mut app, "v"));
    assert_eq!(
        app.bar.engine.state("address"),
        Some(&json!("https://example.com/app.json "))
    );
    assert_eq!(app.source, source);
    assert_eq!(app.history.entries.len(), history_len);
    assert_eq!(app.engine.metrics().binding_evaluation_count, doc_evals);
    assert_eq!(app.view.metrics, doc_view);
    assert_eq!(app.view.ids, ids);
}
