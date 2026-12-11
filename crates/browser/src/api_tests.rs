use super::*;
use crate::{https_tests::TlsFixture, reload_tests};
use serde_json::json;
use std::time::Duration;

fn request(method: RequestMethod) -> ApplicationRequest {
    ApplicationRequest {
        id: 1,
        method,
        url: "api/tasks".into(),
        body: if method == RequestMethod::Post {
            Some(br#"{"tasks":[]}"#.to_vec())
        } else {
            None
        },
    }
}
fn response(status: &str, headers: &str, body: &[u8]) -> Vec<u8> {
    let mut reply = format!("HTTP/1.1 {status}\r\nConnection: close\r\n{headers}\r\n").into_bytes();
    reply.extend_from_slice(body);
    reply
}
fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}
fn app() -> crate::App {
    let document = json_browser_protocol::parse(
        include_str!("../../../examples/task-manager.json"),
        "task manager",
    )
    .unwrap();
    let mut app = reload_tests::app(None);
    app.commit_document(
        json_browser_engine::Engine::new(document).unwrap(),
        Some(Source::https("https://fixture.example/app.json").unwrap()),
        "test",
        crate::NavigationKind::Push,
    )
    .unwrap();
    app
}

#[test]
fn request_source_policy_and_controlled_tls_get_post_have_no_cookies_or_custom_headers() {
    let source = Source::https("https://fixture.example/app.json").unwrap();
    assert_eq!(
        resolve(Some(&source), "api/tasks").unwrap().as_str(),
        "https://fixture.example/api/tasks"
    );
    for path in [
        "https://other.example/api",
        "https://fixture.example:444/api",
        "http://fixture.example/api",
        "https://127.0.0.1/api",
        "file:///secret",
        "C:/secret",
        "//fixture.example/api",
        "https://user:pass@fixture.example/api",
    ] {
        assert!(resolve(Some(&source), path).is_err(), "{path}");
    }
    assert!(resolve(None, "api/tasks").is_err());
    assert!(
        resolve(
            Some(&Source::File(std::path::PathBuf::from("app.json"))),
            "https://fixture.example/api"
        )
        .is_err()
    );
    for method in [RequestMethod::Get, RequestMethod::Post] {
        let fixture = TlsFixture::new(
            response(
                "200 OK",
                "Content-Type: application/json\r\nSet-Cookie: session=secret\r\n",
                br#"{"message":"ok","tasks":[]}"#,
            ),
            Duration::ZERO,
        );
        let value = runtime()
            .block_on(fetch(
                &fixture.api_client(),
                &fixture.url,
                &request(method),
                loader::REQUEST_TIMEOUT,
                &Policy::Public,
            ))
            .unwrap();
        assert_eq!(value["message"], "ok");
        let bytes = fixture
            .request
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.starts_with(if method == RequestMethod::Get {
            "GET /app.json "
        } else {
            "POST /app.json "
        }));
        assert!(!text.to_ascii_lowercase().contains("\r\ncookie:"));
        assert!(!text.to_ascii_lowercase().contains("\r\nauthorization:"));
        if method == RequestMethod::Post {
            assert!(text.ends_with(r#"{"tasks":[]}"#));
        }
    }
}

#[test]
fn application_transport_rejects_redirect_status_mime_invalid_json_and_timeout() {
    for (reply, expected) in [
        (
            response("302 Found", "Location: https://127.0.0.1/secret\r\n", b""),
            "HTTP 302",
        ),
        (response("500 Error", "", b""), "HTTP 500"),
        (
            response("200 OK", "Content-Type: text/html\r\n", b"html"),
            "application/json",
        ),
        (
            response(
                "200 OK",
                "Content-Type: application/json\r\nContent-Encoding: gzip\r\n",
                b"compressed",
            ),
            "compressed",
        ),
        (
            response(
                "200 OK",
                "Content-Type: application/json\r\nContent-Length: 2097153\r\n",
                b"",
            ),
            "2 MiB",
        ),
        (
            response(
                "200 OK",
                "Content-Type: application/json\r\n",
                &vec![b' '; loader::MAX_DOCUMENT_BYTES + 1],
            ),
            "2 MiB",
        ),
        (
            response("200 OK", "Content-Type: application/json\r\n", b"{broken"),
            "invalid JSON",
        ),
    ] {
        let fixture = TlsFixture::new(reply, Duration::ZERO);
        let error = runtime()
            .block_on(fetch(
                &fixture.api_client(),
                &fixture.url,
                &request(RequestMethod::Post),
                loader::REQUEST_TIMEOUT,
                &Policy::Public,
            ))
            .unwrap_err();
        assert!(error.contains(expected), "{error}");
        assert!(fixture.request.recv_timeout(Duration::from_secs(3)).is_ok());
    }
    let fixture = TlsFixture::new(
        response("200 OK", "Content-Type: application/json\r\n", b"{}"),
        Duration::from_millis(250),
    );
    assert!(
        runtime()
            .block_on(fetch(
                &fixture.api_client(),
                &fixture.url,
                &request(RequestMethod::Get),
                Duration::from_millis(80),
                &Policy::Public,
            ))
            .unwrap_err()
            .contains("timed out")
    );
}

#[test]
fn real_background_request_updates_reference_app_only_on_matching_event_and_retains_old_worker_capacity()
 {
    let mut app = app();
    let fixture=TlsFixture::new(response("200 OK","Content-Type: application/json\r\n",br#"{"tasks":[{"id":"plan","title":"From server","notes":"","done":true,"priority":"normal"}],"message":"Loaded"}"#),Duration::from_millis(40));
    app.source = Some(Source::Https(fixture.url.clone()));
    // Relative resolution must address this controlled fixture (its single server accepts any path).
    let (sender, events) = mpsc::channel();
    app.api_loader =
        Some(ApiLoader::spawn(fixture.api_client(), move |e| sender.send(e).is_ok()).unwrap());
    let repeat = app.engine.find("task-menu").unwrap();
    let row = app.engine.find_repeated(repeat, "plan", "select").unwrap();
    app.engine
        .click(app.engine.find("load-tasks").unwrap())
        .unwrap();
    assert!(app.handle_application_request());
    assert!(app.api_busy.is_some());
    app.engine
        .write_state("draft", json!("Edited while loading"))
        .unwrap();
    let event = events.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(
        app.engine.item_value("tasks", "plan", "title"),
        Some(&json!("Review the project plan"))
    );
    assert!(app.finish_application_request(event));
    assert_eq!(
        app.engine.find_repeated(repeat, "plan", "select"),
        Some(row)
    );
    assert_eq!(
        app.engine.item_value("tasks", "plan", "title"),
        Some(&json!("From server"))
    );
    assert_eq!(
        app.engine.state("draft"),
        Some(&json!("Edited while loading"))
    );
    assert_eq!(app.engine.state("requestLoading"), Some(&json!(false)));
    // A replaced document cannot consume an old result, and cannot enqueue
    // behind the old request while its worker still occupies the slot.
    let old = app.document_generation;
    app.api_busy = Some((old, 2));
    let document =
        json_browser_protocol::parse(include_str!("../../../examples/task-manager.json"), "fresh")
            .unwrap();
    app.commit_document(
        json_browser_engine::Engine::new(document).unwrap(),
        Some(Source::https("https://fixture.example/new.json").unwrap()),
        "replace",
        crate::NavigationKind::Push,
    )
    .unwrap();
    app.engine
        .click(app.engine.find("load-tasks").unwrap())
        .unwrap();
    app.handle_application_request();
    assert_eq!(app.engine.state("requestLoading"), Some(&json!(false)));
    assert!(
        app.engine
            .state("requestError")
            .unwrap()
            .as_str()
            .unwrap()
            .contains("busy")
    );
    let data = app.engine.state("tasks").unwrap().clone();
    assert!(!app.finish_application_request(ApiEvent {
        generation: old,
        id: 2,
        result: Ok(json!({"tasks":[],"message":"late"}))
    }));
    assert_eq!(app.engine.state("tasks"), Some(&data));
    assert!(app.api_busy.is_none());
    app.invalidate_session();
    assert!(app.api_loader.is_none());
}

#[cfg(target_os = "windows")]
#[test]
#[ignore = "manual native check: Windows desktop and Python required; test-only loopback TLS override"]
fn native_reference_api_acceptance() -> Result<(), Box<dyn std::error::Error>> {
    use base64::Engine as _;
    use std::{
        io::BufRead,
        os::windows::process::CommandExt,
        process::{Command, Stdio},
    };
    use winit::{event_loop::EventLoop, platform::windows::EventLoopBuilderExtWindows};
    let certificate = rcgen::generate_simple_self_signed(vec!["fixture.example".into()])?;
    let cert = reload_tests::DocumentFile::new(&json!({}));
    let key = reload_tests::DocumentFile::new(&json!({}));
    let pem = |label: &str, der: &[u8]| {
        let encoded = base64::engine::general_purpose::STANDARD.encode(der);
        let lines = encoded
            .as_bytes()
            .chunks(64)
            .map(|line| std::str::from_utf8(line).unwrap())
            .collect::<Vec<_>>()
            .join("\n");
        format!("-----BEGIN {label}-----\n{lines}\n-----END {label}-----\n")
    };
    std::fs::write(&cert.0, pem("CERTIFICATE", certificate.cert.der()))?;
    std::fs::write(
        &key.0,
        pem("PRIVATE KEY", &certificate.signing_key.serialize_der()),
    )?;
    let socket = std::net::TcpListener::bind("127.0.0.1:0")?;
    let address = socket.local_addr()?;
    drop(socket);
    let mut server = Command::new("python")
        .args([
            "-u",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../examples/serve_task_api.py"
            ),
            "--port",
            &address.port().to_string(),
            "--cert",
        ])
        .arg(&cert.0)
        .arg("--key")
        .arg(&key.0)
        .creation_flags(0x08000000)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let mut ready = String::new();
        std::io::BufReader::new(server.stdout.take().ok_or("server stdout unavailable")?)
            .read_line(&mut ready)?;
        if !ready.starts_with("Serving ") {
            return Err("reference API failed to start".into());
        }
        eprintln!(
            "TEST ONLY: {ready}Test CA/resolver override exists only in this ignored fixture."
        );
        let client = client_builder()
            .resolve_to_addrs("fixture.example", &[address])
            .add_root_certificate(reqwest::Certificate::from_der(certificate.cert.der())?)
            .build()?;
        let event_loop = EventLoop::<crate::AppEvent>::with_user_event()
            .with_any_thread(true)
            .build()?;
        let mut document: Value =
            serde_json::from_str(include_str!("../../../examples/task-manager.json"))?;
        document["title"] = json!("M11 TEST ONLY — reference HTTPS API");
        let load = document["root"]["children"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|row| row["children"].as_array())
            .flatten()
            .find(|control| control["id"] == "load-tasks")
            .expect("task toolbar has a load button")["onClick"]
            .clone();
        for (label, path) in [
            ("Test HTTP error", "api/missing"),
            ("Test invalid response", "task-manager.json"),
        ] {
            let mut action = load.clone();
            action["url"] = json!(path);
            document["root"]["children"]
                .as_array_mut()
                .unwrap()
                .insert(4, json!({"type":"button","text":label,"onClick":action}));
        }
        let source = Source::https(&format!(
            "https://fixture.example:{}/task-manager.json",
            address.port()
        ))?;
        let mut app = reload_tests::app(None);
        app.debug = true;
        app.api_loader = Some(ApiLoader::spawn(client, {
            let proxy = event_loop.create_proxy();
            move |event| proxy.send_event(crate::AppEvent::Api(event)).is_ok()
        })?);
        app.commit_document(
            json_browser_engine::Engine::new(json_browser_protocol::parse(
                &document.to_string(),
                "native API",
            )?)?,
            Some(source),
            "test open",
            crate::NavigationKind::Push,
        )?;
        event_loop.run_app(&mut app)?;
        if let Some(error) = app.error {
            return Err(error.into());
        }
        Ok(())
    })();
    let _ = server.kill();
    let _ = server.wait();
    result
}
