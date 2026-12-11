use json_browser_engine::Engine;
use serde_json::json;
use std::{
    ffi::OsStr,
    fs,
    path::PathBuf,
    process::{Command, Output, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "json-browser-author-{}-{}-{}",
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
    fn run(&self, args: &[&OsStr]) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_json-browser"))
            .args(args)
            .current_dir(&self.0)
            .env("JSON_BROWSER_DATA_DIR", self.0.join("unused-state"))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let start = Instant::now();
        while child.try_wait().unwrap().is_none() {
            if start.elapsed() > Duration::from_secs(10) {
                let _ = child.kill();
                let _ = child.wait();
                panic!("validation did not exit without starting a browser");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let output = child.wait_with_output().unwrap();
        assert!(!self.0.join("unused-state").exists());
        output
    }
    fn validate(&self, filename: &str) -> Output {
        self.run(&[OsStr::new("--validate"), OsStr::new(filename)])
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn development_launch_rejects_missing_extra_and_unauthorized_sources_before_window_startup() {
    let directory = Directory::new();
    let cases: &[&[&str]] = &[
        &["http://127.0.0.1:8080/task-manager.json"],
        &["--dev-loopback"],
        &["--dev-loopback", "http://127.0.0.1:8080/a", "extra"],
        &["--dev-loopback", "http://localhost:8080/a"],
        &["--dev-loopback", "http://192.168.0.1/a"],
        &["--dev-loopback", "https://127.0.0.1/a"],
        &["--dev-loopback", "http://127.0.0.1:0/a"],
        &["--dev-loopback", "http://127.0.0.1/a#fragment"],
        &["--dev-loopback", "http://127.0.0.1/a\n"],
    ];
    for args in cases {
        let args: Vec<_> = args.iter().map(OsStr::new).collect();
        let output = directory.run(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains("JSON Browser:")
        );
    }
}

#[test]
fn valid_grammar_with_remote_resources_and_unauthorized_guest_exits_headlessly() {
    let directory = Directory::new();
    let document = json!({"version":1,"title":"Grammar only","persist":["summary"],
    "state":{"summary":""},"root":{"type":"container","children":[
        {"type":"image","source":"https://missing.example/image.png","width":8,"height":8},
        {"type":"button","text":"Never execute","onClick":{"action":"ex1calculate",
            "module":"not-loaded","inputs":[1,0],"output":"summary"}}
    ]}});
    fs::write(directory.0.join("Café app.json"), document.to_string()).unwrap();
    let output = directory.validate("Café app.json");
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Café app.json"));
    assert!(stdout.contains("Grammar only"));
    assert!(output.stderr.is_empty());
    // Engine creation would reject the guest's absent authorization. Validation
    // must stop at the protocol boundary rather than constructing an Engine.
    let parsed = json_browser_protocol::parse(&document.to_string(), "grammar").unwrap();
    assert!(Engine::new(parsed).is_err());
}

#[test]
fn asset_check_reports_authored_locations_and_ignores_remote_and_unused_assets() {
    let directory = Directory::new();
    let document = json!({"version":1,"title":"Local resources","fonts":{"Page":"page.ttf"},
        "fragments":{
            "card":{"type":"image","source":{"$prop":"icon"},"width":8,"height":8},
            "unused":{"type":"image","source":"unused.png","width":8,"height":8}},
        "root":{"type":"disclosure","summary":"Details","children":[
            {"type":"fragment","use":"card","props":{"icon":"map.svg"}},
            {"type":"paragraph","runs":[{"text":"Date","external":"date.ics"},
                {"text":"Site","external":"https://example.org/"}]},
            {"type":"image","source":"https://example.org/remote.png","width":8,"height":8}]}});
    fs::write(directory.0.join("page.json"), document.to_string()).unwrap();
    assert!(directory.validate("page.json").status.success());
    let args = ["--validate", "--assets", "page.json"].map(OsStr::new);
    let output = directory.run(&args);
    assert_eq!(output.status.code(), Some(1));
    let details = String::from_utf8(output.stderr).unwrap();
    for (field, name) in [
        (r#"fonts["Page"]"#, "page.ttf"),
        (r#"root.children[0].props["icon"]"#, "map.svg"),
        ("root.children[1].runs[0].external", "date.ics"),
    ] {
        assert!(
            details.contains(field)
                && details.contains(&*directory.0.join(name).display().to_string()),
            "{details}"
        );
    }
    fs::write(directory.0.join("map.svg"), "<svg/>").unwrap();
    fs::write(directory.0.join("page.ttf"), []).unwrap();
    fs::write(
        directory.0.join("date.ics"),
        "BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n",
    )
    .unwrap();
    let corrected = directory.run(&args);
    assert!(
        corrected.status.success(),
        "{}",
        String::from_utf8_lossy(&corrected.stderr)
    );
}

#[test]
fn section_link_warnings_are_advisory_and_clear_after_correction() {
    let directory = Directory::new();
    let path = directory.0.join("sections.json");
    let mut doc = json!({"version":1,"title":"Guide","root":{"type":"container","children":[
        {"type":"disclosure","summary":"Where can I register?","children":[
            {"type":"paragraph","runs":["See ",{"text":"Registration","target":"regstration"}]}]},
        {"type":"text","id":"registration","text":"Register","headingLevel":2}
    ]}});
    for broken in [true, false] {
        if !broken {
            doc["root"]["children"][0]["children"][0]["runs"][1]["target"] = json!("registration");
        }
        fs::write(&path, doc.to_string()).unwrap();
        let output = directory.validate("sections.json");
        assert_eq!(output.status.code(), Some(0));
        assert!(output.stderr.is_empty());
        let text = String::from_utf8(output.stdout).unwrap();
        assert_eq!(text.contains("Warning:"), broken);
        if broken {
            for detail in [
                "runs[1].target",
                "Where can I register?",
                "Registration",
                "regstration",
                "Did you mean \"registration\"?",
            ] {
                assert!(text.contains(detail), "{text}");
            }
        }
    }
}

#[test]
fn rejected_documents_keep_source_paths_and_use_rejection_exit_code() {
    let directory = Directory::new();
    for (document, reason) in [
        ("{broken", "line 1 column"),
        (
            r#"{"version":1,"title":"Bad","root":{"type":"text","text":"x","unsupported":true}}"#,
            "unsupported",
        ),
        (
            r#"{"version":2,"title":"Bad","root":{"type":"text","text":"x"}}"#,
            "version",
        ),
        (
            r#"{"version":1,"title":"Bad","root":{"type":"text","text":{"state":"missing"}}}"#,
            "missing",
        ),
        (
            r#"{"version":1,"title":"Bad","root":{"type":"text","text":"x"}} {}"#,
            "trailing",
        ),
    ] {
        fs::write(directory.0.join("bad.json"), document).unwrap();
        let output = directory.validate("bad.json");
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains("bad.json") && error.contains(reason),
            "{error}"
        );
    }
    fs::write(directory.0.join("bad.json"), [0xff, 0xfe]).unwrap();
    assert_eq!(directory.validate("bad.json").status.code(), Some(1));
    assert_eq!(directory.validate("absent.json").status.code(), Some(1));
}

#[test]
fn command_misuse_and_urls_are_rejected_without_fetch_or_browser_startup() {
    let directory = Directory::new();
    for args in [
        vec!["--validate"],
        vec!["--validate", "a.json", "extra.json"],
        vec!["--validate", "--ex1-local"],
        vec!["--validate", "https://missing.example/app.json"],
        vec!["--validate", "https://127.0.0.1/app.json"],
        vec!["--validate", "http://127.0.0.1/app.json"],
        vec!["--validate", "file:///app.json"],
    ] {
        let args: Vec<_> = args.iter().map(OsStr::new).collect();
        let output = directory.run(&args);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8(output.stderr).unwrap().contains("usage:"));
    }
}

#[test]
fn tutorial_copies_to_a_fresh_author_directory_and_reports_edit_error_recovery() {
    let directory = Directory::new();
    let tutorial = include_str!("../../../docs/FIRST_APPLICATION.md").replace("\r\n", "\n");
    let snippet = tutorial
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    fs::write(directory.0.join("counter.json"), snippet).unwrap();
    assert_eq!(directory.validate("counter.json").status.code(), Some(0));
    let mut document: serde_json::Value = serde_json::from_str(snippet).unwrap();
    document["state"]["count"] = json!(10);
    document["root"]["children"][2]["text"] = json!("Add two");
    document["root"]["children"][2]["onClick"]["value"] = json!(2);
    fs::write(directory.0.join("counter.json"), document.to_string()).unwrap();
    assert_eq!(directory.validate("counter.json").status.code(), Some(0));
    document["root"]["children"][0]["unsupported"] = json!(true);
    fs::write(directory.0.join("counter.json"), document.to_string()).unwrap();
    let output = directory.validate("counter.json");
    assert_eq!(output.status.code(), Some(1));
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("root") && error.contains("unsupported"));
    document["root"]["children"][0]
        .as_object_mut()
        .unwrap()
        .remove("unsupported");
    fs::write(directory.0.join("counter.json"), document.to_string()).unwrap();
    assert_eq!(directory.validate("counter.json").status.code(), Some(0));
}

#[test]
fn journal_uses_existing_keyed_edits_filtering_and_selected_persistence() {
    let document = json_browser_protocol::parse(
        include_str!("../../../examples/reading-journal.json"),
        "reading-journal.json",
    )
    .unwrap();
    let mut engine = Engine::new(document).unwrap();
    let repeat = engine.find("books").unwrap();
    let title = engine
        .find_repeated(repeat, "starter", "book-title")
        .unwrap();
    let notes = engine.find_repeated(repeat, "starter", "notes").unwrap();
    engine.edit_text(title, "My book".into()).unwrap();
    engine
        .edit_text(notes, "First chapter\nSecond chapter".into())
        .unwrap();
    let finished = engine.find_repeated(repeat, "starter", "finished").unwrap();
    engine.click(finished).unwrap();
    engine.click(engine.find("filter").unwrap()).unwrap();
    assert!(!engine.is_visible(title));
    assert_eq!(
        engine
            .node(engine.find("progress").unwrap())
            .unwrap()
            .text
            .as_deref(),
        Some("Finished: 1 / 1")
    );
    engine
        .edit_text(engine.find("draft").unwrap(), "Another book".into())
        .unwrap();
    engine.click(engine.find("add-book").unwrap()).unwrap();
    assert_eq!(
        engine.find_repeated(repeat, "starter", "book-title"),
        Some(title)
    );
    let books = engine.state("books").unwrap().as_array().unwrap();
    assert_eq!(books.len(), 2);
    let key = books[1]["id"].as_str().unwrap().to_owned();
    assert_eq!(books[1]["title"], json!("Another book"));
    assert_eq!(books[1]["finished"], json!(false));
    let selected: serde_json::Map<_, _> = engine
        .persistent_values()
        .map(|(k, v)| (k.to_owned(), v.clone()))
        .collect();
    assert_eq!(selected.len(), 1);
    assert_eq!(
        selected["books"][0]["notes"],
        json!("First chapter\nSecond chapter")
    );
    assert!(!selected.contains_key("draft") && !selected.contains_key("hideFinished"));
    engine.click(engine.find("filter").unwrap()).unwrap();
    assert!(engine.is_visible(title));
    let remove = engine.find_repeated(repeat, &key, "remove").unwrap();
    engine.click(remove).unwrap();
    assert!(engine.find_repeated(repeat, &key, "book-title").is_none());
    assert_eq!(
        engine.find_repeated(repeat, "starter", "book-title"),
        Some(title)
    );
}
