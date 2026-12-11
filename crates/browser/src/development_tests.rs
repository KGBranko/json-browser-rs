use super::*;
use crate::development::{Origin, Policy, Session, starting_source};
use serde_json::json;
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::mpsc,
    time::Duration,
};

fn source() -> Source {
    starting_source("http://127.0.0.1:8080/pages/app.json?view=1").unwrap()
}

#[test]
fn launch_requires_literal_http_loopback_and_does_not_change_document_grammar() {
    for url in [
        "http://127.0.0.1:8080/app.json",
        "http://[::1]:8080/app.json",
        "http://127.0.0.2/app.json",
    ] {
        assert!(starting_source(url).is_ok(), "{url}");
        assert!(Source::from_argument(std::ffi::OsStr::new(url)).is_err());
        assert!(json_browser_protocol::validate_navigation_path(url).is_err());
    }
    for url in [
        "http://localhost:8080/a",
        "http://example.com/a",
        "http://192.168.0.1/a",
        "https://127.0.0.1/a",
        "http://127.0.0.1:0/a",
        "http://user:pass@127.0.0.1/a",
        "http://127.0.0.1/a#x",
        "http://2130706433/a",
        "http://0x7f000001/a",
        "http://127.1/a",
        "http://127.0.0.1\\a",
        "file:///a",
    ] {
        assert!(starting_source(url).is_err(), "{url}");
    }
}

#[test]
fn authority_activates_only_on_matching_commit_and_cannot_be_restored_from_history() {
    let source = source();
    let mut session = Session::Launch(source.clone());
    assert!(session.resource(Some(&source)).is_err());
    let sibling = resolve_navigation(Some(&source), "help.json").unwrap();
    let mut wrong_start = Session::Launch(source.clone());
    assert!(wrong_start.document(1, Some(&sibling)).is_err());
    assert!(wrong_start.document(2, Some(&source)).is_err());
    assert!(session.document(1, Some(&source)).is_ok());
    assert!(session.resource(Some(&source)).is_err());
    session.cancel_pending();
    assert!(session.document(2, Some(&source)).is_err());
    session = Session::Launch(source.clone());
    session.document(3, Some(&source)).unwrap();
    session.commit(2, Some(&source));
    assert!(session.resource(Some(&source)).is_err());
    session = Session::Launch(source.clone());
    session.document(4, Some(&source)).unwrap();
    session.commit(4, Some(&source));
    assert!(session.resource(Some(&source)).is_ok());
    assert!(session.document(5, Some(&sibling)).is_ok());
    session.cancel_pending(); // A failed candidate preserves active authority.
    assert!(session.resource(Some(&source)).is_ok());
    session.commit(5, Some(&sibling));
    assert!(session.resource(Some(&sibling)).is_ok());
    session.commit(
        6,
        Some(&Source::https("https://example.com/app.json").unwrap()),
    );
    assert!(session.document(7, Some(&source)).is_err());
    assert!(session.resource(Some(&source)).is_err());
}

#[test]
fn development_navigation_images_api_and_storage_share_exact_origin_boundary() {
    let source = source();
    let origin = Origin::of(source.url().unwrap()).unwrap();
    let policy = Policy::Loopback(origin);
    for reference in ["help.json", "../help.json", "/api/tasks", "?view=2"] {
        let resolved = resolve_navigation(Some(&source), reference).unwrap();
        assert!(policy.validate(resolved.url().unwrap()).is_ok());
        assert_eq!(
            api::resolve(Some(&source), reference).unwrap(),
            *resolved.url().unwrap()
        );
        assert_eq!(
            images::resolve_image(Some(&source), reference).unwrap(),
            resolved
        );
    }
    for reference in [
        "http://127.0.0.1:8080/api",
        "http://127.0.0.1:8081/api",
        "http://[::1]:8080/api",
        "//127.0.0.1:8080/api",
        "file:///a",
        "C:/a",
        "\\a",
    ] {
        assert!(
            resolve_navigation(Some(&source), reference).is_err(),
            "{reference}"
        );
        assert!(
            api::resolve(Some(&source), reference).is_err(),
            "{reference}"
        );
        assert!(
            images::resolve_image(Some(&source), reference).is_err(),
            "{reference}"
        );
    }
    let public = "https://example.com/help.json";
    assert!(resolve_navigation(Some(&source), public).is_ok());
    assert!(api::resolve(Some(&source), public).is_err());
    assert!(images::resolve_image(Some(&source), public).is_err());
    for url in [
        "http://127.0.0.1:8081/a",
        "http://127.0.0.2:8080/a",
        "http://[::1]:8080/a",
        "http://localhost:8080/a",
        "http://192.168.0.1/a",
        "https://example.com/a",
    ] {
        assert!(
            policy.validate(&url::Url::parse(url).unwrap()).is_err(),
            "{url}"
        );
    }
    let key = persistence::identity(&source).unwrap();
    assert_eq!(key, "development:http://127.0.0.1:8080/pages/app.json");
    assert_eq!(
        key,
        persistence::identity(
            &starting_source("http://127.0.0.1:8080/pages/./app.json?other=2").unwrap()
        )
        .unwrap()
    );
    for other in [
        "http://127.0.0.1:8081/pages/app.json",
        "http://127.0.0.2:8080/pages/app.json",
        "http://[::1]:8080/pages/app.json",
        "http://127.0.0.1:8080/other.json",
    ] {
        assert_ne!(
            key,
            persistence::identity(&starting_source(other).unwrap()).unwrap()
        );
    }
    assert_ne!(
        key,
        persistence::identity(&Source::https("https://example.com/pages/app.json").unwrap())
            .unwrap()
    );
}

fn document() -> json_browser_protocol::Document {
    json_browser_protocol::parse(DEMO, "development fixture").unwrap()
}

#[test]
fn app_failed_start_stale_results_departure_and_history_preserve_live_instance() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let source = starting_source(&format!(
        "http://{}/app.json",
        listener.local_addr().unwrap()
    ))
    .unwrap();
    let mut app = reload_tests::app(None);
    app.development = Session::Launch(source.clone());
    let (send, _receive) = mpsc::channel();
    app.loader = Some(DocumentLoader::spawn(move |event| send.send(event).is_ok()).unwrap());
    app.open_document(Some(source.clone()), "start").unwrap();
    let id = app.load_id;
    app.engine.write_state("count", json!(7)).unwrap();
    assert!(!app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: id - 1,
        result: Ok(document())
    }));
    assert!(app.development.resource(Some(&source)).is_err());
    app.finish_load(LoadEvent {
        font_files: Default::default(),
        id,
        result: Err("controlled initial failure".into()),
    });
    assert_eq!(app.engine.state("count"), Some(&json!(7)));
    assert!(app.source.is_none());
    assert!(
        app.open_document(Some(source.clone()), "retry without launch")
            .is_err()
    );
    app.development = Session::Launch(source.clone());
    app.open_document(Some(source.clone()), "explicit start")
        .unwrap();
    app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: app.load_id,
        result: Ok(document()),
    });
    assert!(app.development.resource(app.source.as_ref()).is_ok());
    app.sync_views(720.0, 420.0).unwrap();
    assert_eq!(app.bar.engine.state("development"), Some(&json!(true)));
    app.navigate("help.json").unwrap();
    let help = app.pending_load.as_ref().unwrap().source.clone();
    app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: app.load_id,
        result: Ok(document()),
    });
    assert_eq!(app.source, Some(help));
    app.history_step(true).unwrap();
    app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: app.load_id,
        result: Ok(document()),
    });
    assert_eq!(app.source, Some(source.clone()));
    app.reload().unwrap();
    app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: app.load_id,
        result: Ok(document()),
    });
    app.engine.write_state("count", json!(9)).unwrap();
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    app.navigate("missing.json").unwrap();
    app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: app.load_id,
        result: Err("missing".into()),
    });
    assert_eq!(app.engine.state("count"), Some(&json!(9)));
    assert_eq!(
        ids,
        app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>()
    );
    assert!(app.development.resource(app.source.as_ref()).is_ok());
    app.navigate("https://example.com/app.json").unwrap();
    let stale = app.load_id;
    app.open_document(None, "departure").unwrap();
    assert!(app.development.resource(Some(&source)).is_err());
    assert!(!app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: stale,
        result: Ok(document())
    }));
    assert!(app.history_step(true).is_err());
    assert!(app.source.is_none());
    app.sync_views(720.0, 420.0).unwrap();
    assert_eq!(app.bar.engine.state("development"), Some(&json!(false)));
}

// Real HTTP through the production clients, without DNS overrides/TLS bypasses.
fn fixture(status: &str, mime: &str, body: Vec<u8>) -> (url::Url, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = url::Url::parse(&format!(
        "http://{}/app.json",
        listener.local_addr().unwrap()
    ))
    .unwrap();
    let (send, receive) = mpsc::channel();
    let headers = format!(
        "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nLocation: http://127.0.0.2:1/forbidden\r\nSet-Cookie: session=secret\r\n\r\n",
        body.len()
    );
    std::thread::spawn(move || {
        listener.set_nonblocking(true).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < deadline {
            if let Ok((mut stream, _)) = listener.accept() {
                // Accepted sockets can inherit the listener's nonblocking mode on Windows.
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut bytes = vec![0; 8192];
                let n = stream.read(&mut bytes).unwrap();
                let _ = send.send(String::from_utf8_lossy(&bytes[..n]).into_owned());
                let _ = stream.write_all(headers.as_bytes());
                let _ = stream.write_all(&body);
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    });
    (url, receive)
}

#[test]
fn production_http_transport_enforces_policy_redirect_mime_and_byte_limits() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let client = loader::loopback_client_builder().build().unwrap();
    for (status, mime, body, expected) in [
        ("200 OK", "application/json", b"{}".to_vec(), None),
        (
            "302 Found",
            "application/json",
            Vec::new(),
            Some("HTTP 302"),
        ),
        (
            "200 OK",
            "text/html",
            b"html".to_vec(),
            Some("application/json"),
        ),
        (
            "200 OK",
            "application/json",
            vec![b' '; loader::MAX_DOCUMENT_BYTES + 1],
            Some("2 MiB"),
        ),
    ] {
        let (url, request) = fixture(status, mime, body);
        let policy = Policy::Loopback(Origin::of(&url).unwrap());
        let result = runtime.block_on(loader::fetch_bytes_with_policy(
            &client,
            &url,
            loader::REQUEST_TIMEOUT,
            loader::MAX_DOCUMENT_BYTES,
            loader::Media::Json,
            &policy,
        ));
        match expected {
            Some(error) => assert!(result.unwrap_err().contains(error)),
            None => assert_eq!(result.unwrap(), b"{}"),
        }
        let request = request
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
            .to_ascii_lowercase();
        assert!(!request.contains("\r\ncookie:"));
        assert!(!request.contains("\r\nauthorization:"));
    }
    let (url, request) = fixture("200 OK", "application/json", b"{}".to_vec());
    assert!(
        runtime
            .block_on(loader::fetch(
                &loader::client_builder().build().unwrap(),
                &url,
                loader::REQUEST_TIMEOUT
            ))
            .is_err()
    );
    let other = Policy::Loopback(Origin::of(source().url().unwrap()).unwrap());
    assert!(
        runtime
            .block_on(loader::fetch_bytes_with_policy(
                &client,
                &url,
                loader::REQUEST_TIMEOUT,
                loader::MAX_DOCUMENT_BYTES,
                loader::Media::Json,
                &other
            ))
            .is_err()
    );
    assert!(request.try_recv().is_err());
}
