use super::*;
use crate::reload_tests::{app, pixels};
use serde_json::json;
use std::{
    io::{Read, Write},
    net::{IpAddr, TcpListener},
    sync::Arc,
    time::Duration,
};

#[test]
fn https_sources_resolve_relative_urls_and_never_fall_back_to_files() {
    let remote = Source::https("https://example.com/pages/app.json").unwrap();
    for (link, expected) in [
        ("next.json", "https://example.com/pages/next.json"),
        ("../help.json", "https://example.com/help.json"),
        ("/help.json", "https://example.com/help.json"),
        (
            "https://other.example/app.json",
            "https://other.example/app.json",
        ),
    ] {
        assert_eq!(
            resolve_navigation(Some(&remote), link).unwrap(),
            Source::https(expected).unwrap()
        );
    }
    for blocked in [
        "C:\\secret.json",
        "C:/secret.json",
        "file:///secret.json",
        "http://example.com",
        "//server/share.json",
        "\\secret.json",
        "https://user:secret@example.com",
        "https://127.0.0.1/a",
        "https://[::1]/a",
    ] {
        assert!(
            resolve_navigation(Some(&remote), blocked).is_err(),
            "{blocked}"
        );
    }
    for blocked in [
        "http://example.com/a",
        "file:///a",
        "https://example.com/a#fragment",
        "https://169.254.169.254/a",
        "https://2130706433/a",
        "https://0x7f000001/a",
    ] {
        assert!(
            Source::from_argument(std::ffi::OsStr::new(blocked)).is_err(),
            "{blocked}"
        );
    }
    assert!(matches!(
        Source::from_argument(std::ffi::OsStr::new("examples/hello.json")).unwrap(),
        Source::File(_)
    ));
}

#[test]
fn public_destination_checks_cover_both_ip_families_and_mixed_dns_answers() {
    for ip in [
        "0.0.0.0",
        "10.1.2.3",
        "100.64.0.1",
        "127.0.0.1",
        "169.254.169.254",
        "172.16.0.1",
        "192.168.0.1",
        "192.0.0.1",
        "192.0.2.1",
        "192.88.99.1",
        "198.18.0.1",
        "198.51.100.1",
        "203.0.113.1",
        "224.0.0.1",
        "255.255.255.255",
        "::",
        "::1",
        "::ffff:8.8.8.8",
        "fc00::1",
        "fe80::1",
        "ff02::1",
        "2001:db8::1",
        "2001::1",
        "2002:7f00:1::",
        "3fff::1",
    ] {
        assert!(!source::public_ip(ip.parse().unwrap()), "{ip}");
    }
    for ip in [
        "1.1.1.1",
        "8.8.8.8",
        "93.184.215.14",
        "2606:4700:4700::1111",
        "2001:4860:4860::8888",
    ] {
        assert!(source::public_ip(ip.parse().unwrap()), "{ip}");
    }
    assert!(loader::validate_addresses(vec![]).is_err());
    assert!(
        loader::validate_addresses(vec![
            "8.8.8.8:0".parse().unwrap(),
            "127.0.0.1:0".parse().unwrap()
        ])
        .is_err()
    );
    assert!(loader::validate_addresses(vec!["8.8.8.8:0".parse().unwrap()]).is_ok());
}

#[test]
fn asynchronous_failure_and_stale_results_preserve_live_document_and_selective_updates() {
    let mut app = app(None);
    app.engine.write_state("count", json!(7)).unwrap();
    app.view.sync(&mut app.engine, 320.0, 160.0).unwrap();
    let before = pixels(&mut app);
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    let metrics = format!("{:?}", app.engine.metrics());
    let rects = app.view.rects.clone();
    let source = Source::https("https://example.com/app.json").unwrap();
    app.pending_load = Some(PendingLoad {
        id: 2,
        source: source.clone(),
        kind: NavigationKind::Push,
    });
    app.load_id = 2;
    app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 1,
        result: Ok(json_browser_protocol::parse(DEMO, "stale").unwrap()),
    });
    assert!(app.pending_load.is_some());
    for result in [
        Err("network timeout".into()),
        json_browser_protocol::parse("{broken", "remote").map_err(|e| e.to_string()),
        json_browser_protocol::parse(
            &json!({"version":999,"title":"Invalid","root":{"type":"text","text":"Bad"}})
                .to_string(),
            "remote",
        )
        .map_err(|e| e.to_string()),
    ] {
        app.pending_load = Some(PendingLoad {
            id: 2,
            source: source.clone(),
            kind: NavigationKind::Push,
        });
        app.finish_load(LoadEvent {
            font_files: Default::default(),
            id: 2,
            result,
        });
        assert_eq!(app.engine.state("count"), Some(&json!(7)));
        assert_eq!(
            app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
            ids
        );
        assert_eq!(format!("{:?}", app.engine.metrics()), metrics);
        assert_eq!(app.view.rects, rects);
        assert_eq!(pixels(&mut app), before);
        assert!(app.source.is_none());
        assert!(app.pending_load.is_none());
        assert!(app.load_status.as_ref().unwrap().contains("Load failed"));
    }
    // Editing the old page while loading is allowed; a stale reply must not undo it.
    app.pending_load = Some(PendingLoad {
        id: 3,
        source: source.clone(),
        kind: NavigationKind::Push,
    });
    app.engine.write_state("count", json!(8)).unwrap();
    assert_eq!(
        app.engine
            .metrics()
            .bindings_recomputed_for_last_change
            .len(),
        1
    );
    app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 2,
        result: Ok(json_browser_protocol::parse(DEMO, "stale").unwrap()),
    });
    assert_eq!(app.engine.state("count"), Some(&json!(8)));
    app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 3,
        result: Ok(json_browser_protocol::parse(DEMO, "remote").unwrap()),
    });
    assert_eq!(app.source, Some(source.clone()));
    assert_eq!(app.engine.state("count"), Some(&json!(0)));
    assert!(app.load_status.is_none());
    let before = app.engine.metrics().binding_evaluation_count;
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    app.engine.write_state("count", json!(9)).unwrap();
    assert_eq!(app.engine.metrics().binding_evaluation_count - before, 1);
    assert_eq!(
        app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        ids
    );
    assert!(app.navigate("C:/secret.json").is_err());
    assert_eq!(app.source, Some(source));
    // A synchronous document replacement invalidates a previously queued result too.
    app.pending_load = Some(PendingLoad {
        id: 4,
        source: Source::https("https://example.com/old.json").unwrap(),
        kind: NavigationKind::Push,
    });
    app.open_document(None, "embedded").unwrap();
    app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 4,
        result: Ok(json_browser_protocol::parse(DEMO, "stale").unwrap()),
    });
    assert!(app.source.is_none());
}

// Loopback is reachable only through this test client's explicit DNS override.
// Production clients always use PublicDns and never trust this generated CA.
pub(crate) struct TlsFixture {
    pub(crate) url: url::Url,
    certificate: reqwest::Certificate,
    address: std::net::SocketAddr,
    worker: Option<std::thread::JoinHandle<()>>,
    pub(crate) request: std::sync::mpsc::Receiver<Vec<u8>>,
}
impl TlsFixture {
    pub(crate) fn new(response: Vec<u8>, delay: Duration) -> Self {
        let certificate =
            rcgen::generate_simple_self_signed(vec!["fixture.example".into()]).unwrap();
        let config = rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![certificate.cert.der().clone()],
            rustls::pki_types::PrivateKeyDer::Pkcs8(certificate.signing_key.serialize_der().into()),
        )
        .unwrap();
        let listener = TcpListener::bind((IpAddr::from([127, 0, 0, 1]), 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let (request_send, request) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            let (socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            socket
                .set_write_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let connection = rustls::ServerConnection::new(Arc::new(config)).unwrap();
            let mut stream = rustls::StreamOwned::new(connection, socket);
            let mut bytes = Vec::new();
            let mut buffer = [0; 4096];
            let received = loop {
                match stream.read(&mut buffer) {
                    Ok(0) | Err(_) => break false,
                    Ok(count) => bytes.extend_from_slice(&buffer[..count]),
                }
                if bytes.len() > loader::MAX_DOCUMENT_BYTES + 16384 {
                    break false;
                }
                if let Some(end) = bytes.windows(4).position(|part| part == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&bytes[..end]);
                    let length = headers
                        .lines()
                        .find_map(|line| {
                            line.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .and_then(|n| n.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if bytes.len() >= end + 4 + length {
                        break true;
                    }
                }
            };
            if received {
                let _ = request_send.send(bytes);
                std::thread::sleep(delay);
                let _ = stream.write_all(&response);
                stream.conn.send_close_notify();
                let _ = stream.flush();
            }
        });
        Self {
            url: url::Url::parse(&format!(
                "https://fixture.example:{}/app.json",
                address.port()
            ))
            .unwrap(),
            certificate: reqwest::Certificate::from_der(certificate.cert.der()).unwrap(),
            address,
            worker: Some(worker),
            request,
        }
    }
    pub(crate) fn api_client(&self) -> reqwest::Client {
        crate::api::client_builder()
            .resolve_to_addrs("fixture.example", &[self.address])
            .add_root_certificate(self.certificate.clone())
            .build()
            .unwrap()
    }
    pub(crate) fn client(&self, trusted: bool) -> reqwest::Client {
        let builder = loader::client_builder().resolve_to_addrs("fixture.example", &[self.address]);
        if trusted {
            builder.add_root_certificate(self.certificate.clone())
        } else {
            builder
        }
        .build()
        .unwrap()
    }
}
impl Drop for TlsFixture {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            worker.join().unwrap();
        }
    }
}
fn response(status: &str, headers: &str, body: &[u8]) -> Vec<u8> {
    let mut bytes = format!("HTTP/1.1 {status}\r\nConnection: close\r\n{headers}\r\n").into_bytes();
    bytes.extend_from_slice(body);
    bytes
}
fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

#[test]
fn hosted_fonts_fetch_literal_paths_with_the_document_policy_and_byte_limit() {
    let rt = runtime();
    let declarations = [("Display".into(), "type/a%23 #.ttf".into())].into();
    for (headers, body, expected) in [
        ("Content-Type: font/ttf\r\n", &[0, 1, 0, 0][..], None),
        ("Content-Type: font/otf\r\n", &b"OTTO"[..], None),
        (
            "Content-Type: application/octet-stream\r\n",
            &b"wOFF"[..],
            Some("single TrueType"),
        ),
        (
            "Content-Type: text/html\r\n",
            &b"html"[..],
            Some("font/ttf"),
        ),
        (
            "Content-Type: font/ttf\r\nContent-Length: 8388609\r\n",
            &[][..],
            Some("8 MiB"),
        ),
    ] {
        let fixture = TlsFixture::new(response("200 OK", headers, body), Duration::ZERO);
        let url = fixture.url.join("nested/index.json?view=home").unwrap();
        let result = rt.block_on(fonts::download(
            &declarations,
            &url,
            &fixture.client(true),
            &crate::development::Policy::Public,
            || false,
        ));
        if let Some(expected) = expected {
            let message = result.unwrap_err();
            assert!(
                message.contains("Display") && message.contains(expected),
                "{message}"
            );
        } else {
            assert_eq!(result.unwrap()["Display"], body);
        }
        let request = String::from_utf8(
            fixture
                .request
                .recv_timeout(Duration::from_secs(2))
                .unwrap(),
        )
        .unwrap();
        assert!(
            request.starts_with("GET /nested/type/a%2523%20%23.ttf HTTP/1.1"),
            "{request}"
        );
    }
}

#[test]
fn unreadable_downloaded_font_rejects_candidate_and_preserves_live_page() {
    let mut app = app(None);
    app.engine.write_state("count", json!(5)).unwrap();
    let generation = app.document_generation;
    let source = Source::https("https://example.com/nested/app.json").unwrap();
    app.pending_load = Some(PendingLoad {
        id: 2,
        source,
        kind: NavigationKind::Push,
    });
    let document = json_browser_protocol::parse(
        r#"{"version":1,"title":"Bad face","fonts":{"Display":"face.ttf"},"root":{"type":"text","text":"Hello"}}"#, "remote").unwrap();
    assert!(!app.finish_load(LoadEvent {
        id: 2,
        result: Ok(document),
        font_files: [("Display".into(), vec![0, 1, 0, 0])].into()
    }));
    assert_eq!(app.document_generation, generation);
    assert_eq!(app.engine.state("count"), Some(&json!(5)));
    assert!(
        app.bar
            .engine
            .state("feedbackDetail")
            .unwrap()
            .as_str()
            .unwrap()
            .contains("unreadable font")
    );
}

#[test]
fn controlled_https_transport_accepts_json_and_checks_tls_http_mime_and_limits() {
    let runtime = runtime();
    let fixture = TlsFixture::new(
        response(
            "200 OK",
            &format!(
                "Content-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\n",
                DEMO.len()
            ),
            DEMO.as_bytes(),
        ),
        Duration::ZERO,
    );
    let text = runtime
        .block_on(loader::fetch(
            &fixture.client(true),
            &fixture.url,
            loader::REQUEST_TIMEOUT,
        ))
        .unwrap();
    assert_eq!(text, DEMO);
    json_browser_protocol::parse(&text, fixture.url.as_str()).unwrap();
    let task_manager = include_str!("../../../examples/task-manager.json");
    let fixture = TlsFixture::new(
        response(
            "200 OK",
            &format!(
                "Content-Type: application/vnd.json-browser+json\r\nContent-Length: {}\r\n",
                task_manager.len()
            ),
            task_manager.as_bytes(),
        ),
        Duration::ZERO,
    );
    let text = runtime
        .block_on(loader::fetch(
            &fixture.client(true),
            &fixture.url,
            loader::REQUEST_TIMEOUT,
        ))
        .unwrap();
    let mut app = app(None);
    let source = Source::Https(fixture.url.clone());
    app.pending_load = Some(PendingLoad {
        id: 1,
        source: source.clone(),
        kind: NavigationKind::Push,
    });
    assert!(app.finish_load(LoadEvent {
        font_files: Default::default(),
        id: 1,
        result:
            json_browser_protocol::parse(&text, fixture.url.as_str()).map_err(|e| e.to_string())
    }));
    assert_eq!(app.source, Some(source));
    assert_eq!(app.engine.title, "JSON Browser — Task manager");
    let ids: Vec<_> = app.engine.nodes().map(|(id, _)| id).collect();
    app.engine
        .write_state("draft", json!("HTTPS test task"))
        .unwrap();
    assert_eq!(
        app.engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        ids
    );
    for (reply, expected) in [
        (
            response(
                "302 Found",
                "Location: https://127.0.0.1/secret\r\nContent-Length: 0\r\n",
                b"",
            ),
            "HTTP 302",
        ),
        (
            response("404 Not Found", "Content-Length: 0\r\n", b""),
            "HTTP 404",
        ),
        (
            response("200 OK", "Content-Type: text/html\r\n", b"<html>"),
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
            response("200 OK", "Content-Type: application/json\r\n", &[0xff]),
            "UTF-8",
        ),
    ] {
        let fixture = TlsFixture::new(reply, Duration::ZERO);
        let error = runtime
            .block_on(loader::fetch(
                &fixture.client(true),
                &fixture.url,
                loader::REQUEST_TIMEOUT,
            ))
            .unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
    let fixture = TlsFixture::new(
        response(
            "200 OK",
            "Content-Type: application/json\r\n",
            DEMO.as_bytes(),
        ),
        Duration::ZERO,
    );
    assert!(
        runtime
            .block_on(loader::fetch(
                &fixture.client(false),
                &fixture.url,
                loader::REQUEST_TIMEOUT
            ))
            .is_err()
    );
}

#[test]
fn controlled_https_timeout_and_production_dns_policy_fail_without_public_internet() {
    let runtime = runtime();
    let fixture = TlsFixture::new(
        response(
            "200 OK",
            "Content-Type: application/json\r\n",
            DEMO.as_bytes(),
        ),
        Duration::from_millis(250),
    );
    let error = runtime
        .block_on(loader::fetch(
            &fixture.client(true),
            &fixture.url,
            Duration::from_millis(80),
        ))
        .unwrap_err();
    assert!(error.contains("timed out"), "{error}");
    let client = loader::client_builder().build().unwrap();
    let url = url::Url::parse("https://localhost/app.json").unwrap();
    let error = runtime
        .block_on(loader::fetch(&client, &url, loader::REQUEST_TIMEOUT))
        .unwrap_err();
    assert!(error.contains("request failed"), "{error}");
    assert!(error.contains("non-public"), "{error}");
}

#[test]
fn controlled_https_images_share_transport_restrictions_and_bound_streamed_bytes() {
    let runtime = runtime();
    let png = include_bytes!("../../../examples/assets/task-icon.png");
    let fixture = TlsFixture::new(
        response("200 OK", "Content-Type: image/png\r\n", png),
        Duration::ZERO,
    );
    let bytes = runtime
        .block_on(loader::fetch_bytes(
            &fixture.client(true),
            &fixture.url,
            loader::REQUEST_TIMEOUT,
            images::MAX_IMAGE_BYTES,
            loader::Media::Image,
        ))
        .unwrap();
    let pixmap = images::decode_raster(&bytes, images::MAX_CACHE_BYTES).unwrap();
    assert_eq!((pixmap.width(), pixmap.height()), (32, 32));
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><circle cx="5" cy="5" r="4"/></svg>"#;
    let fixture = TlsFixture::new(
        response("200 OK", "Content-Type: image/svg+xml\r\n", svg),
        Duration::ZERO,
    );
    let bytes = runtime
        .block_on(loader::fetch_bytes(
            &fixture.client(true),
            &fixture.url,
            loader::REQUEST_TIMEOUT,
            images::MAX_IMAGE_BYTES,
            loader::Media::Image,
        ))
        .unwrap();
    assert!(matches!(
        images::decode_image(&bytes, images::MAX_CACHE_BYTES),
        Ok(images::DecodedImage::Vector(_))
    ));
    for (reply, expected) in [
        (
            response(
                "302 Found",
                "Location: https://127.0.0.1/secret\r\nContent-Length: 0\r\n",
                b"",
            ),
            "HTTP 302",
        ),
        (
            response("200 OK", "Content-Type: text/xml\r\n", b"<svg/>"),
            "image/png",
        ),
        (
            response(
                "200 OK",
                "Content-Type: image/png\r\nContent-Encoding: gzip\r\n",
                png,
            ),
            "compressed",
        ),
        (
            response(
                "200 OK",
                "Content-Type: image/png\r\nContent-Length: 8388609\r\n",
                b"",
            ),
            "8 MiB",
        ),
        (
            response(
                "200 OK",
                "Content-Type: image/png\r\n",
                &vec![0; images::MAX_IMAGE_BYTES + 1],
            ),
            "8 MiB",
        ),
    ] {
        let fixture = TlsFixture::new(reply, Duration::ZERO);
        let error = runtime
            .block_on(loader::fetch_bytes(
                &fixture.client(true),
                &fixture.url,
                loader::REQUEST_TIMEOUT,
                images::MAX_IMAGE_BYTES,
                loader::Media::Image,
            ))
            .unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
}
