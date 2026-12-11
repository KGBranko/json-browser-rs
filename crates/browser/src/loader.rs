//! A single background loader with one replaceable pending request.
use crate::AppEvent;
use crate::development::Policy;
use crate::source::{Source, public_ip};
use json_browser_protocol::Document;
use reqwest::{
    Client,
    dns::{Addrs, Name, Resolve, Resolving},
};
use std::{
    net::{SocketAddr, ToSocketAddrs},
    sync::Arc,
    time::Duration,
};
use tokio::sync::{Semaphore, watch};

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
pub const MAX_DOCUMENT_BYTES: usize = 2 * 1024 * 1024;

pub struct LoadEvent {
    pub font_files: crate::fonts::Files,
    pub id: u64,
    pub result: Result<Document, String>,
}

#[derive(Clone)]
struct Request {
    #[cfg(feature = "ex2")]
    component: Option<crate::ex2::PreflightRequest>,
    id: u64,
    source: Source,
    policy: Policy,
    #[cfg(feature = "ex1")]
    preflight: Option<crate::ex1::PreflightRequest>,
}

pub struct DocumentLoader {
    sender: watch::Sender<Option<Request>>,
}

impl DocumentLoader {
    pub fn new(proxy: impl Into<crate::tabs::Events>) -> Result<Self, Box<dyn std::error::Error>> {
        let proxy = proxy.into();
        Self::spawn(move |event| proxy.send(event))
    }

    pub(super) fn spawn(
        send: impl Fn(AppEvent) -> bool + Send + 'static,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let (sender, mut receiver) = watch::channel::<Option<Request>>(None);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let client = client_builder().build()?;
        let loopback_client = loopback_client_builder().build()?;
        std::thread::Builder::new()
            .name("document-loader".into())
            .spawn(move || {
                runtime.block_on(async move {
                    while receiver.changed().await.is_ok() {
                        let request = receiver.borrow_and_update().clone();
                        let Some(request) = request else { continue };
                        #[cfg(feature = "ex2")]
                        if let Some(component) = request.component {
                            let result = crate::ex2::preflight(&request.source, component);
                            if !send(AppEvent::ComponentPreflight(Box::new(
                                crate::ex2::PreflightEvent {
                                    id: request.id,
                                    result,
                                },
                            ))) {
                                break;
                            }
                            continue;
                        }
                        #[cfg(feature = "ex1")]
                        if let Some(preflight) = request.preflight {
                            // Deliberately serialized on this loader thread. Safe
                            // compilation is not interruptible; a superseding load
                            // replaces the pending slot and rejects this late result.
                            let result = crate::ex1::preflight(&request.source, preflight);
                            if !send(AppEvent::Preflight(Box::new(crate::ex1::PreflightEvent {
                                id: request.id,
                                result,
                            }))) {
                                break;
                            }
                            continue;
                        }
                        let Some(url) = request.source.url() else {
                            continue;
                        };
                        let client = match &request.policy {
                            Policy::Public => &client,
                            Policy::Loopback(_) => &loopback_client,
                        };
                        let mut font_files = crate::fonts::Files::new();
                        let result = async {
                            let text =
                                fetch_document_text(client, url, REQUEST_TIMEOUT, &request.policy)
                                    .await?;
                            let doc = json_browser_protocol::parse(&text, url.as_str())
                                .map_err(|e| e.to_string())?;
                            font_files = crate::fonts::download(
                                &doc.fonts,
                                url,
                                client,
                                &request.policy,
                                || receiver.has_changed().unwrap_or(true),
                            )
                            .await?;
                            Ok(doc)
                        }
                        .await;
                        if receiver.has_changed().unwrap_or(true) {
                            continue;
                        }
                        if !send(AppEvent::Document(Box::new(LoadEvent {
                            id: request.id,
                            result,
                            font_files,
                        }))) {
                            break;
                        }
                    }
                });
                // An OS DNS call cannot be cancelled; never wait indefinitely at shutdown.
                runtime.shutdown_timeout(Duration::ZERO);
            })?;
        Ok(Self { sender })
    }

    pub fn request(&self, id: u64, source: Source, policy: Policy) -> Result<(), String> {
        self.sender
            .send(Some(Request {
                #[cfg(feature = "ex2")]
                component: None,
                id,
                source,
                policy,
                #[cfg(feature = "ex1")]
                preflight: None,
            }))
            .map_err(|_| "document loader is unavailable".into())
    }

    #[cfg(feature = "ex1")]
    pub fn request_preflight(
        &self,
        id: u64,
        source: Source,
        preflight: crate::ex1::PreflightRequest,
    ) -> Result<(), String> {
        self.sender
            .send(Some(Request {
                #[cfg(feature = "ex2")]
                component: None,
                id,
                source,
                policy: Policy::Public,
                preflight: Some(preflight),
            }))
            .map_err(|_| "document loader is unavailable".into())
    }

    pub fn cancel_pending(&self) {
        let _ = self.sender.send(None);
    }

    #[cfg(feature = "ex2")]
    pub fn request_component_preflight(
        &self,
        id: u64,
        source: Source,
        component: crate::ex2::PreflightRequest,
    ) -> Result<(), String> {
        self.sender
            .send(Some(Request {
                id,
                source,
                policy: Policy::Public,
                component: Some(component),
                #[cfg(feature = "ex1")]
                preflight: None,
            }))
            .map_err(|_| "document loader is unavailable".into())
    }
}

// The addresses validated here are the addresses handed directly to the connector.
// The permit caps outstanding blocking OS DNS calls even if a request times out.
struct PublicDns(Arc<Semaphore>);
impl Resolve for PublicDns {
    fn resolve(&self, name: Name) -> Resolving {
        let permits = self.0.clone();
        Box::pin(async move {
            let permit = permits.acquire_owned().await?;
            let addresses = tokio::task::spawn_blocking(move || {
                let _permit = permit;
                let addresses = (name.as_str(), 0).to_socket_addrs()?.collect::<Vec<_>>();
                validate_addresses(addresses)
            })
            .await??;
            Ok(Box::new(addresses.into_iter()) as Addrs)
        })
    }
}

pub(super) fn validate_addresses(
    addresses: Vec<SocketAddr>,
) -> Result<Vec<SocketAddr>, std::io::Error> {
    if addresses.is_empty() || addresses.iter().any(|address| !public_ip(address.ip())) {
        return Err(std::io::Error::other(
            "DNS returned an empty or non-public destination",
        ));
    }
    Ok(addresses)
}

pub(super) fn client_builder() -> reqwest::ClientBuilder {
    Client::builder()
        .user_agent(concat!("json-browser/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .dns_resolver(Arc::new(PublicDns(Arc::new(Semaphore::new(1)))))
        .timeout(REQUEST_TIMEOUT)
}

pub(super) fn loopback_client_builder() -> reqwest::ClientBuilder {
    // Separate client; only policy-checked literal loopback requests reach it.
    client_builder().https_only(false)
}

#[derive(Clone, Copy)]
pub(super) enum Media {
    Json,
    Image,
    Font,
}

impl Media {
    fn accept(self) -> &'static str {
        match self {
            Self::Json => "application/json",
            Self::Image => "image/png, image/jpeg, image/webp, image/svg+xml",
            Self::Font => "font/ttf, font/otf, application/font-sfnt, application/octet-stream",
        }
    }

    fn accepts(self, mime: &str) -> bool {
        match self {
            Self::Json => {
                mime == "application/json"
                    || mime.starts_with("application/") && mime.ends_with("+json")
            }
            _ => self.accept().split(", ").any(|allowed| mime == allowed),
        }
    }
}

#[cfg(test)]
pub(super) async fn fetch(
    client: &Client,
    url: &url::Url,
    timeout: Duration,
) -> Result<String, String> {
    fetch_document_text(client, url, timeout, &Policy::Public).await
}

async fn fetch_document_text(
    client: &Client,
    url: &url::Url,
    timeout: Duration,
    policy: &Policy,
) -> Result<String, String> {
    let bytes = fetch_bytes_with_policy(
        client,
        url,
        timeout,
        MAX_DOCUMENT_BYTES,
        Media::Json,
        policy,
    )
    .await?;
    String::from_utf8(bytes).map_err(|_| "document must be UTF-8 JSON".into())
}

pub(super) async fn fetch_bytes(
    client: &Client,
    url: &url::Url,
    timeout: Duration,
    limit: usize,
    media: Media,
) -> Result<Vec<u8>, String> {
    fetch_bytes_with_policy(client, url, timeout, limit, media, &Policy::Public).await
}

pub(super) async fn fetch_bytes_with_policy(
    client: &Client,
    url: &url::Url,
    timeout: Duration,
    limit: usize,
    media: Media,
    policy: &Policy,
) -> Result<Vec<u8>, String> {
    policy.validate(url)?;
    let request = client.get(url.clone());
    send_bytes(request, timeout, limit, media).await
}

pub(super) async fn send_bytes(
    request: reqwest::RequestBuilder,
    timeout: Duration,
    limit: usize,
    media: Media,
) -> Result<Vec<u8>, String> {
    tokio::time::timeout(timeout, async {
        let mut response = request
            .header(reqwest::header::ACCEPT, media.accept())
            .send()
            .await
            .map_err(|e| network_error("request failed", e))?;
        if !response.status().is_success() {
            return Err(format!(
                "HTTP {} (redirects are not followed)",
                response.status()
            ));
        }
        let mime = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if !media.accepts(&mime) {
            return Err(format!(
                "expected a {} response, received {mime:?}",
                media.accept()
            ));
        }
        // Compression is disabled, keeping the decoded byte bound explicit.
        if response
            .headers()
            .get(reqwest::header::CONTENT_ENCODING)
            .is_some_and(|value| value != "identity")
        {
            return Err("compressed responses are unsupported".into());
        }
        let too_large = || match media {
            Media::Font => format!(
                "response exceeds the document font budget (8 MiB total, {limit} bytes remaining)"
            ),
            _ => format!("response exceeds the {} MiB limit", limit / (1024 * 1024)),
        };
        if response
            .content_length()
            .is_some_and(|length| length > limit as u64)
        {
            return Err(too_large());
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|e| network_error("response read failed", e))?
        {
            if bytes.len() + chunk.len() > limit {
                return Err(too_large());
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(bytes)
    })
    .await
    .map_err(|_| "request timed out".to_owned())?
}

fn network_error(context: &str, error: reqwest::Error) -> String {
    let mut message = format!("{context}: {error}");
    let mut cause = std::error::Error::source(&error);
    while let Some(error) = cause {
        message.push_str(&format!(": {error}"));
        cause = error.source();
    }
    message
}
