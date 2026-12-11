use crate::{
    App,
    clipboard::{Clipboard, TestClipboard},
    reload_tests::{self, DocumentFile},
};
use json_browser_protocol::Node;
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
    sync(&mut app);
    app
}
fn sync(app: &mut App) {
    app.sync_views(360.0, 400.0).unwrap();
}
fn focus(app: &mut App, author: &str) {
    sync(app);
    app.bar_focus = false;
    app.bar.view.set_focus(&app.bar.engine, None, false);
    app.view
        .set_focus(&app.engine, app.engine.find(author), true);
}
fn key(app: &mut App, key: Key, text: Option<&str>, mods: ModifiersState) -> bool {
    sync(app);
    app.view.input.modifiers = mods;
    let changed = app.keyboard_input(&key, text, ElementState::Pressed, false);
    sync(app);
    changed
}
fn chord(app: &mut App, c: &str) -> bool {
    key(app, Key::Character(c.into()), None, ModifiersState::CONTROL)
}
fn typed(app: &mut App, text: &str) -> bool {
    key(
        app,
        Key::Character(text.into()),
        Some(text),
        ModifiersState::empty(),
    )
}
fn select(app: &mut App, anchor: usize, focus: usize) {
    let id = app.view.input.focused.unwrap();
    let p = &app.view.text(id).unwrap().paragraph;
    app.view.input.selection = Selection::new(
        Cursor::from_byte_index(p, anchor, Affinity::Downstream),
        Cursor::from_byte_index(p, focus, Affinity::Upstream),
    );
}
fn memory(app: &mut App) -> &mut TestClipboard {
    let Clipboard::Test(memory) = &mut app.clipboard else {
        panic!("test clipboard required")
    };
    memory
}

#[test]
fn numeric_input_normalizes_digits_and_keeps_selection_on_rejected_edits() {
    let doc = json!({"version":1,"title":"Pages","state":{"pages":0},
        "root":{"id":"page-count","type":"number","value":{"state":"pages"}}});
    let mut app = app(&doc);
    focus(&mut app, "page-count");
    let ids = app.view.ids.clone();
    assert!(typed(&mut app, "12"));
    select(&mut app, 2, 0);
    let evaluations = app.engine.metrics().binding_evaluation_count;
    for rejected in ["abc", "-1", "+1", "1.5", "18446744073709551616", "1\n2"] {
        memory(&mut app).text = rejected.into();
        chord(&mut app, "v");
        assert_eq!(app.engine.state("pages"), Some(&json!(12)));
        assert_eq!(app.view.input.selection.text_range(), 0..2);
    }
    assert_eq!(app.engine.metrics().binding_evaluation_count, evaluations);
    memory(&mut app).text = "00042".into();
    chord(&mut app, "v");
    assert_eq!(app.engine.state("pages"), Some(&json!(42)));
    assert_eq!(app.view.input.selection.focus().index(), 2);
    assert!(chord(&mut app, "z"));
    assert_eq!(app.engine.state("pages"), Some(&json!(12)));
    assert_eq!(app.view.input.selection.anchor().index(), 2);
    assert_eq!(app.view.input.selection.focus().index(), 0);
    key(
        &mut app,
        Key::Named(NamedKey::Delete),
        None,
        ModifiersState::empty(),
    );
    assert_eq!(app.engine.state("pages"), Some(&json!(0)));
    assert!(typed(&mut app, "7"));
    assert_eq!(app.engine.state("pages"), Some(&json!(7)));
    assert!(chord(&mut app, "z"));
    assert!(chord(&mut app, "y"));
    assert_eq!(app.engine.state("pages"), Some(&json!(7)));
    assert_eq!(app.view.ids, ids);
}

#[test]
fn undo_redo_restores_unicode_selection_and_deletion_carets_without_rebuilding() {
    let mut doc = fixture();
    doc["state"]["notes"] = json!("Aé🦀e\u{301}\nZ");
    let mut app = app(&doc);
    focus(&mut app, "notes");
    let notes = app.engine.find("notes").unwrap();
    let ids = app.view.ids.clone();
    let title = app.engine.find("title").unwrap();
    let before_pixels = app
        .renderer
        .render_layers(
            &[crate::render::Layer {
                view: &app.view,
                engine: &app.engine,
                hover: None,
                pressed: None,
            }],
            (360, 400),
            1.0,
        )
        .unwrap()
        .data_as_u8_slice()
        .to_vec();
    select(&mut app, "Aé🦀e\u{301}".len(), 1); // Backward Unicode selection.
    assert!(typed(&mut app, "replacement"));
    assert_eq!(app.engine.state("notes"), Some(&json!("Areplacement\nZ")));
    assert!(chord(&mut app, "z"));
    assert_eq!(app.engine.state("notes"), Some(&json!("Aé🦀e\u{301}\nZ")));
    assert_eq!(
        app.view.input.selection.anchor().index(),
        "Aé🦀e\u{301}".len()
    );
    assert_eq!(app.view.input.selection.focus().index(), 1);
    assert_eq!(
        app.engine
            .metrics()
            .bindings_recomputed_for_last_change
            .len(),
        2
    );
    assert!(key(
        &mut app,
        Key::Character("Z".into()),
        None,
        ModifiersState::CONTROL | ModifiersState::SHIFT
    ));
    assert_eq!(app.engine.state("notes"), Some(&json!("Areplacement\nZ")));
    assert_eq!(app.view.input.selection.text_range(), 12..12);
    key(
        &mut app,
        Key::Named(NamedKey::End),
        None,
        ModifiersState::CONTROL,
    );
    key(
        &mut app,
        Key::Named(NamedKey::Backspace),
        None,
        ModifiersState::empty(),
    );
    let end = "Areplacement\nZ".len();
    assert!(chord(&mut app, "z"));
    assert_eq!(
        app.view.input.selection.text_range(),
        end..end,
        "Undo deletion restores its original collapsed caret"
    );
    assert!(chord(&mut app, "y"));
    assert_eq!(app.engine.state("notes"), Some(&json!("Areplacement\n")));
    assert!(chord(&mut app, "z"));
    assert!(typed(&mut app, "new branch"));
    assert!(!chord(&mut app, "y"));
    assert_eq!(app.view.ids, ids);
    assert_eq!(app.view.text(title).unwrap().shape_count, 1);
    let after_pixels = app
        .renderer
        .render_layers(
            &[crate::render::Layer {
                view: &app.view,
                engine: &app.engine,
                hover: None,
                pressed: None,
            }],
            (360, 400),
            1.0,
        )
        .unwrap()
        .data_as_u8_slice()
        .to_vec();
    assert_ne!(before_pixels, after_pixels);
    assert_eq!(app.view.ids[&notes], ids[&notes]);
}

#[test]
fn undo_clipboard_steps_are_local_survive_focus_and_ignore_noops_failures_and_repeats() {
    let mut app = app(&fixture());
    focus(&mut app, "notes");
    chord(&mut app, "a");
    memory(&mut app).text = "one\r\ntwo".into();
    assert!(chord(&mut app, "v"));
    assert!(chord(&mut app, "z"));
    assert_eq!(
        app.engine.state("notes"),
        Some(&json!("First line\nSecond line"))
    );
    // Failed paste and same-value replacement preserve redo.
    memory(&mut app).fail_read = true;
    assert!(!chord(&mut app, "v"));
    memory(&mut app).fail_read = false;
    memory(&mut app).text = "First line\nSecond line".into();
    assert!(chord(&mut app, "v"));
    focus(&mut app, "title");
    assert!(typed(&mut app, "!"));
    focus(&mut app, "notes");
    assert!(chord(&mut app, "y"));
    assert_eq!(app.engine.state("notes"), Some(&json!("one\ntwo")));
    chord(&mut app, "a");
    assert!(chord(&mut app, "x"));
    let counts = (memory(&mut app).reads, memory(&mut app).writes);
    assert!(chord(&mut app, "z"));
    assert_eq!(app.engine.state("notes"), Some(&json!("one\ntwo")));
    assert_eq!((memory(&mut app).reads, memory(&mut app).writes), counts);
    assert_eq!(memory(&mut app).text, "one\ntwo");
    for (state, repeat, mods) in [
        (ElementState::Released, false, ModifiersState::CONTROL),
        (ElementState::Pressed, true, ModifiersState::CONTROL),
        (
            ElementState::Pressed,
            false,
            ModifiersState::CONTROL | ModifiersState::ALT,
        ),
    ] {
        app.view.input.modifiers = mods;
        assert!(!app.keyboard_input(&Key::Character("z".into()), None, state, repeat));
    }
    assert_eq!(app.engine.state("notes"), Some(&json!("one\ntwo")));
    focus(&mut app, "title");
    assert!(key(
        &mut app,
        Key::Character("z".into()),
        None,
        ModifiersState::SUPER
    ));
    assert_eq!(app.engine.state("title"), Some(&json!("Single-line title")));
    app.engine.write_state("enabled", json!(false)).unwrap();
    focus(&mut app, "notes");
    assert!(!chord(&mut app, "z"));
    app.engine.write_state("enabled", json!(true)).unwrap();
    focus(&mut app, "notes");
    assert!(chord(&mut app, "y"));
    assert_eq!(app.engine.state("notes"), Some(&json!("")));
}

#[test]
fn undo_invalidates_external_and_shared_writes_cleans_removed_nodes_and_preserves_rejected_history()
{
    let mut doc = fixture();
    doc["state"]["notes"] = json!("old");
    let mut app = app(&doc);
    focus(&mut app, "notes");
    assert!(typed(&mut app, "!"));
    let notes = app.engine.find("notes").unwrap();
    app.engine.write_state("notes", json!("server")).unwrap();
    app.engine.write_state("notes", json!("old!")).unwrap(); // A-B-A before a View sync.
    assert!(!chord(&mut app, "z"));
    assert_eq!(app.engine.state("notes"), Some(&json!("old!")));
    assert!(typed(&mut app, "x"));
    let alias: Node =
        serde_json::from_value(json!({"id":"alias", "type":"input", "value":{"state":"notes"}}))
            .unwrap();
    app.engine.append_child(app.engine.root(), alias).unwrap();
    focus(&mut app, "alias");
    assert!(typed(&mut app, "y"));
    focus(&mut app, "notes");
    assert!(!chord(&mut app, "z")); // Other field's write invalidates old history.
    focus(&mut app, "alias");
    assert!(chord(&mut app, "z"));
    // A newly appended select constrains old history without changing text.
    let value = app
        .engine
        .state("notes")
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned();
    let constraint: Node = serde_json::from_value(json!({"id":"constraint","type":"select","label":"Fixed","value":{"state":"notes"},"options":[{"value":value,"label":"Current"}]})).unwrap();
    app.engine
        .append_child(app.engine.root(), constraint)
        .unwrap();
    let selection = app.view.input.selection.text_range();
    assert!(chord(&mut app, "y")); // Rejected redo reports feedback, retaining history.
    assert_eq!(app.view.input.selection.text_range(), selection);
    assert_eq!(app.engine.state("notes"), Some(&json!(value)));
    app.engine
        .remove_subtree(app.engine.find("constraint").unwrap())
        .unwrap();
    assert!(chord(&mut app, "y"));
    app.engine.remove_subtree(notes).unwrap();
    app.engine
        .remove_subtree(app.engine.find("alias").unwrap())
        .unwrap();
    sync(&mut app);
    assert!(app.view.edit_history.take(notes).is_none());
    assert!(app.view.input.focused.is_none());
    let replacement: Node =
        serde_json::from_value(json!({"id":"notes","type":"textarea","value":{"state":"notes"}}))
            .unwrap();
    let new = app
        .engine
        .append_child(app.engine.root(), replacement)
        .unwrap();
    assert_ne!(new, notes);
    focus(&mut app, "notes");
    assert!(!chord(&mut app, "z"));
}

#[test]
fn undo_task_notes_and_address_are_isolated_and_replacement_discards_history() {
    let doc: Value =
        serde_json::from_str(include_str!("../../../examples/task-manager.json")).unwrap();
    let file = DocumentFile::new(&doc);
    let mut app = reload_tests::app(Some(file.0.clone()));
    app.engine.write_state("showNotes", json!(true)).unwrap();
    sync(&mut app);
    let cards = app.engine.find("task-cards").unwrap();
    let notes = app.engine.find_repeated(cards, "plan", "notes").unwrap();
    app.view.set_focus(&app.engine, Some(notes), true);
    let ids = app.view.ids.clone();
    let original = app.engine.state("tasks").unwrap().clone();
    let revision = app.engine.persistent_revision();
    assert!(typed(&mut app, "!"));
    assert!(chord(&mut app, "z"));
    assert_eq!(app.engine.state("tasks"), Some(&original));
    assert_eq!(app.engine.persistent_revision(), revision + 2);
    assert_eq!(
        app.engine
            .metrics()
            .bindings_recomputed_for_last_change
            .len(),
        2
    );
    assert!(chord(&mut app, "y"));
    assert_eq!(app.engine.state("tasks").unwrap()[1], original[1]);
    assert_eq!(app.view.ids, ids);
    chord(&mut app, "l");
    let source = app.source.clone();
    let evals = app.engine.metrics().binding_evaluation_count;
    let layouts = app.view.metrics;
    assert!(typed(&mut app, "address edit"));
    assert!(chord(&mut app, "z"));
    assert_eq!(app.source, source);
    assert_eq!(app.engine.metrics().binding_evaluation_count, evals);
    assert_eq!(app.view.metrics, layouts);
    assert!(chord(&mut app, "y"));
    key(
        &mut app,
        Key::Named(NamedKey::Escape),
        None,
        ModifiersState::empty(),
    );
    chord(&mut app, "l");
    assert!(!chord(&mut app, "z"));
    app.reload().unwrap();
    app.engine.write_state("showNotes", json!(true)).unwrap();
    sync(&mut app);
    let cards = app.engine.find("task-cards").unwrap();
    let notes = app.engine.find_repeated(cards, "plan", "notes").unwrap();
    app.bar_focus = false;
    app.view.set_focus(&app.engine, Some(notes), true);
    assert!(!chord(&mut app, "z"));
    assert!(!chord(&mut app, "y"));
}
