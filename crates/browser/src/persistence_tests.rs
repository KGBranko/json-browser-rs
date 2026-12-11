use super::*;
use crate::{NavigationKind, reload_tests};
use serde_json::json;

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "json-browser-storage-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn document() -> Value {
    json!({"version":1,"title":"Local state","persist":["count"],"state":{"count":0,"other":"session only"},"root":{"type":"container","children":[
        {"type":"text","id":"count","text":{"state":"count"}},
        {"type":"button","id":"reset","text":"Reset","onClick":{"action":"resetpersisted"}}
    ]}})
}
fn engine() -> Engine {
    Engine::new(json_browser_protocol::parse(&document().to_string(), "store").unwrap()).unwrap()
}
fn configured(directory: &Directory, file: &reload_tests::DocumentFile) -> App {
    let mut app = reload_tests::app(None);
    app.store = Some(Store::at(directory.0.clone()));
    app.commit_document(
        engine(),
        Some(Source::File(file.0.clone())),
        "open",
        NavigationKind::Push,
    )
    .unwrap();
    app
}

#[test]
fn identities_isolate_documents_and_normalize_paths_origins_and_query_variants() {
    let base = std::path::absolute("examples/task-manager.json").unwrap();
    let alias = std::path::absolute("examples/unused/.././task-manager.json").unwrap();
    assert_eq!(
        identity(&Source::File(base.clone())).unwrap(),
        identity(&Source::File(alias)).unwrap()
    );
    #[cfg(windows)]
    assert_eq!(
        identity(&Source::File(base.clone())).unwrap(),
        identity(&Source::File(PathBuf::from(
            base.to_str().unwrap().to_ascii_uppercase()
        )))
        .unwrap()
    );
    let a = Source::https("https://EXAMPLE.com:443/pages/../app.json?one=1").unwrap();
    assert_eq!(
        identity(&a).unwrap(),
        identity(&Source::https("https://example.com/app.json?two=2").unwrap()).unwrap()
    );
    for other in [
        Source::https("https://other.example/app.json").unwrap(),
        Source::https("https://example.com/other.json").unwrap(),
        Source::https("https://example.com:444/app.json").unwrap(),
        Source::File(base),
    ] {
        assert_ne!(identity(&a).unwrap(), identity(&other).unwrap());
    }
    let directory = Directory::new();
    let store = Store::at(directory.0.clone());
    assert_eq!(
        store.path("../../escape").unwrap().parent(),
        Some(directory.0.as_path())
    );
}

#[test]
fn reading_journal_reset_requires_confirmation_across_restarts() {
    let directory = Directory::new();
    let journal = include_str!("../../../examples/reading-journal.json");
    let source = Source::File(std::path::absolute("examples/reading-journal.json").unwrap());
    let open_journal = || {
        let mut app = reload_tests::app(None);
        app.store = Some(Store::at(directory.0.clone()));
        let engine =
            Engine::new(json_browser_protocol::parse(journal, "journal").unwrap()).unwrap();
        app.commit_document(engine, Some(source.clone()), "open", NavigationKind::Push)
            .unwrap();
        app
    };
    let mut app = open_journal();
    let defaults = app.engine.state("books").unwrap().clone();
    app.engine
        .write_item("books", "starter", "notes", json!("my edit"))
        .unwrap();
    app.flush_persistence().unwrap();
    let path = app
        .store
        .as_ref()
        .unwrap()
        .path(&identity(&source).unwrap())
        .unwrap();
    let saved = fs::read(&path).unwrap();
    let reset = app.engine.find("reset").unwrap();
    app.engine.click(reset).unwrap();
    assert!(app.engine.confirmation_message().is_some());
    assert!(!app.handle_persistent_reset());
    app.engine.finish_confirmation(false).unwrap();
    assert!(!app.handle_persistent_reset());
    assert_eq!(fs::read(&path).unwrap(), saved);
    drop(app);
    let mut reopened = open_journal();
    assert_eq!(
        reopened.engine.state("books").unwrap()[0]["notes"],
        "my edit"
    );
    reopened
        .engine
        .write_state("draft", json!("next book"))
        .unwrap();
    reopened
        .engine
        .click(reopened.engine.find("reset").unwrap())
        .unwrap();
    reopened.engine.finish_confirmation(true).unwrap();
    assert!(reopened.handle_persistent_reset());
    reopened.engine.finish_confirmation(true).unwrap();
    assert!(!reopened.handle_persistent_reset());
    assert_eq!(reopened.engine.state("books"), Some(&defaults));
    assert_eq!(reopened.engine.state("draft"), Some(&json!("next book")));
    reopened.flush_persistence().unwrap();
    assert!(!path.exists());
    drop(reopened);
    assert_eq!(open_journal().engine.state("books"), Some(&defaults));
}

#[test]
fn older_journal_restores_books_then_saves_numeric_edits_for_restart() {
    let directory = Directory::new();
    let store = Store::at(directory.0.clone());
    let journal = || {
        Engine::new(
            json_browser_protocol::parse(
                include_str!("../../../examples/reading-journal.json"),
                "journal",
            )
            .unwrap(),
        )
        .unwrap()
    };
    let source = Source::File(std::path::absolute("examples/reading-journal.json").unwrap());
    let identity = identity(&source).unwrap();
    let old_book = json!({"id":"saved","title":"My book","notes":"My notes","finished":true});
    let path = store.path(&identity).unwrap();
    fs::write(
        &path,
        json!({"version":1,"document":identity,"state":{"books":[old_book]}}).to_string(),
    )
    .unwrap();
    let mut engine = journal();
    open(Some(&store), Some(&source), &mut engine);
    let pages = engine
        .find_repeated(engine.find("books").unwrap(), "saved", "pages-read")
        .unwrap();
    assert_eq!(engine.node(pages).unwrap().text.as_deref(), Some("0"));
    let mut expected = old_book;
    expected["pagesRead"] = json!(42);
    engine.edit_text(pages, "42".into()).unwrap();
    assert!(!engine.edit_text(pages, "42".into()).unwrap().state_changed);
    assert!(
        engine
            .write_item("books", "saved", "pagesRead", json!(-1))
            .is_err()
    );
    store.save(&identity, &engine).unwrap();
    drop(engine);
    let mut reopened = journal();
    open(Some(&store), Some(&source), &mut reopened);
    assert_eq!(reopened.state("books"), Some(&json!([expected])));
    // Missing required fields and invalid existing numbers still reject the whole restore.
    let mut fractional = expected.clone();
    fractional["pagesRead"] = json!(1.5);
    let mut incomplete = expected.clone();
    incomplete.as_object_mut().unwrap().remove("notes");
    incomplete.as_object_mut().unwrap().remove("pagesRead");
    for bad in [fractional, incomplete] {
        assert!(
            reopened
                .restore_persistent_state(json!({"books":[bad]}).as_object().unwrap().clone())
                .is_err()
        );
        assert_eq!(reopened.state("books"), Some(&json!([expected])));
    }
}

#[test]
fn file_round_trip_is_bounded_isolated_and_serializes_only_selected_values() {
    let directory = Directory::new();
    let store = Store::at(directory.0.clone());
    let mut engine = engine();
    engine.write_state("count", json!(7)).unwrap();
    store.save("one", &engine).unwrap();
    let path = store.path("one").unwrap();
    let bytes = fs::read(&path).unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("session only"));
    assert!(store.load("two").unwrap().is_none());
    let values = store.load("one").unwrap().unwrap();
    assert_eq!(values, json!({"count":7}).as_object().unwrap().clone());
    engine.write_state("count", json!(8)).unwrap();
    store.save("one", &engine).unwrap();
    assert_eq!(store.load("one").unwrap().unwrap()["count"], json!(8));
    assert_eq!(fs::read_dir(&directory.0).unwrap().count(), 1);
    let mut text = document();
    text["state"]["count"] = json!("small");
    let mut large =
        Engine::new(json_browser_protocol::parse(&text.to_string(), "large").unwrap()).unwrap();
    let valid = fs::read(&path).unwrap();
    large
        .write_state("count", json!("x".repeat(MAX_STATE_BYTES)))
        .unwrap();
    assert!(store.save("one", &large).unwrap_err().contains("2 MiB"));
    assert_eq!(fs::read(&path).unwrap(), valid);
}

#[test]
fn corrupt_incompatible_and_oversized_stores_keep_defaults_and_do_not_autowrite() {
    let directory = Directory::new();
    let store = Store::at(directory.0.clone());
    let source = Source::https("https://example.com/app.json").unwrap();
    let id = identity(&source).unwrap();
    let path = store.path(&id).unwrap();
    for bytes in [
        b"{broken".to_vec(),
        serde_json::to_vec(&SavedState {
            version: 1,
            document: id.clone(),
            state: json!({"count":"wrong"}),
        })
        .unwrap(),
        serde_json::to_vec(&SavedState {
            version: 1,
            document: "other".to_owned(),
            state: json!({"count":5}),
        })
        .unwrap(),
        vec![b' '; MAX_STATE_BYTES + 1],
    ] {
        fs::write(&path, &bytes).unwrap();
        let mut candidate = engine();
        let (session, status) = open(Some(&store), Some(&source), &mut candidate);
        assert_eq!(candidate.state("count"), Some(&json!(0)));
        assert!(status.unwrap().contains("using authored defaults"));
        assert!(session.unwrap().due.is_none());
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

#[test]
fn coalesced_changes_flush_on_transition_and_restart_and_reset_stays_reset() {
    let directory = Directory::new();
    let file = reload_tests::DocumentFile::new(&document());
    let mut app = configured(&directory, &file);
    let now = Instant::now();
    app.engine.write_state("count", json!(1)).unwrap();
    app.observe_persistence(now);
    assert_eq!(
        app.persistence.as_ref().unwrap().due,
        Some(now + SAVE_DELAY)
    );
    app.engine.write_state("count", json!(2)).unwrap();
    app.observe_persistence(now + Duration::from_millis(50));
    assert_eq!(
        app.persistence.as_ref().unwrap().due,
        Some(now + Duration::from_millis(50) + SAVE_DELAY)
    );
    let id = identity(app.source.as_ref().unwrap()).unwrap();
    assert!(app.store.as_ref().unwrap().load(&id).unwrap().is_none());
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    let metrics = format!("{:?}", app.engine.metrics());
    app.flush_persistence().unwrap();
    assert_eq!(
        app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        ids
    );
    assert_eq!(format!("{:?}", app.engine.metrics()), metrics);
    app.engine.write_state("count", json!(3)).unwrap(); // Not observed by a timer yet.
    app.reload().unwrap();
    assert_eq!(app.engine.state("count"), Some(&json!(3)));
    let mut restarted = configured(&directory, &file);
    assert_eq!(restarted.engine.state("count"), Some(&json!(3)));
    assert_eq!(
        restarted.engine.state("other"),
        Some(&json!("session only"))
    );
    restarted
        .engine
        .write_state("other", json!("kept"))
        .unwrap();
    restarted
        .engine
        .execute(json_browser_protocol::Action::ResetPersisted)
        .unwrap();
    assert!(restarted.handle_persistent_reset());
    assert_eq!(restarted.engine.state("count"), Some(&json!(0)));
    assert_eq!(restarted.engine.state("other"), Some(&json!("kept")));
    assert!(
        restarted
            .store
            .as_ref()
            .unwrap()
            .load(&id)
            .unwrap()
            .is_none()
    );
    restarted.observe_persistence(Instant::now());
    assert!(restarted.persistence.as_ref().unwrap().due.is_none());
    restarted.flush_persistence().unwrap();
    assert_eq!(
        configured(&directory, &file).engine.state("count"),
        Some(&json!(0))
    );
}

#[test]
fn save_failure_keeps_live_data_and_previous_file_and_blocks_replacement() {
    let directory = Directory::new();
    let file = reload_tests::DocumentFile::new(&document());
    let mut app = configured(&directory, &file);
    app.engine.write_state("count", json!(1)).unwrap();
    app.flush_persistence().unwrap();
    let id = identity(app.source.as_ref().unwrap()).unwrap();
    let path = app.store.as_ref().unwrap().path(&id).unwrap();
    let before = fs::read(&path).unwrap();
    // A blocked storage root is deterministic on every platform.
    let blocked = directory.0.join("not-a-directory");
    fs::write(&blocked, b"blocked").unwrap();
    app.store = Some(Store::at(blocked));
    app.engine.write_state("count", json!(2)).unwrap();
    assert!(app.flush_persistence().is_err());
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(app.engine.state("count"), Some(&json!(2)));
    assert!(
        app.commit_document(
            engine(),
            Some(Source::https("https://example.com/other.json").unwrap()),
            "away",
            NavigationKind::Push
        )
        .is_err()
    );
    assert_eq!(app.source, Some(Source::File(file.0.clone())));
    assert_eq!(app.engine.state("count"), Some(&json!(2)));
    assert!(app.persistence.as_ref().unwrap().due.is_none());
    assert!(app.storage_status.as_ref().unwrap().contains("save failed"));
    app.store = Some(Store::at(directory.0.clone()));
    app.flush_persistence().unwrap();
    assert_eq!(
        app.store.as_ref().unwrap().load(&id).unwrap().unwrap()["count"],
        json!(2)
    );
}
