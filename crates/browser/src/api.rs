//! One application request at a time; worker results commit on the UI thread.
use crate::{
    App, AppEvent,
    development::Policy,
    loader,
    source::{Source, resolve_navigation},
};
use json_browser_engine::ApplicationRequest;
use json_browser_protocol::RequestMethod;
use serde_json::Value;
use std::sync::mpsc;
use url::Url;

pub struct ApiEvent {
    pub generation: u64,
    pub id: u64,
    pub result: Result<Value, String>,
}
struct Work {
    generation: u64,
    request: ApplicationRequest,
    url: Url,
    policy: Policy,
}
pub struct ApiLoader {
    sender: mpsc::SyncSender<Work>,
}
impl ApiLoader {
    pub fn new(proxy: impl Into<crate::tabs::Events>) -> Result<Self, Box<dyn std::error::Error>> {
        let proxy = proxy.into();
        Self::spawn(client_builder().build()?, move |event| {
            proxy.send(AppEvent::Api(event))
        })
    }
    pub(super) fn spawn(
        client: reqwest::Client,
        send: impl Fn(ApiEvent) -> bool + Send + 'static,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let (sender, receiver) = mpsc::sync_channel::<Work>(1);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let loopback_client = loader::loopback_client_builder()
            .retry(reqwest::retry::never())
            .referer(false)
            .build()?;
        std::thread::Builder::new()
            .name("application-request".into())
            .spawn(move || {
                while let Ok(work) = receiver.recv() {
                    let result = runtime.block_on(fetch(
                        match &work.policy {
                            Policy::Public => &client,
                            Policy::Loopback(_) => &loopback_client,
                        },
                        &work.url,
                        &work.request,
                        loader::REQUEST_TIMEOUT,
                        &work.policy,
                    ));
                    if !send(ApiEvent {
                        generation: work.generation,
                        id: work.request.id,
                        result,
                    }) {
                        break;
                    }
                }
                runtime.shutdown_timeout(std::time::Duration::ZERO);
            })?;
        Ok(Self { sender })
    }
    fn request(
        &self,
        generation: u64,
        request: ApplicationRequest,
        url: Url,
        policy: Policy,
    ) -> Result<(), String> {
        self.sender
            .try_send(Work {
                generation,
                request,
                url,
                policy,
            })
            .map_err(|_| "application request worker is busy or unavailable".into())
    }
}
pub(super) fn client_builder() -> reqwest::ClientBuilder {
    // Cookies are not compiled in. Never replay a POST after a protocol failure.
    loader::client_builder()
        .retry(reqwest::retry::never())
        .referer(false)
}
pub(super) fn resolve(source: Option<&Source>, destination: &str) -> Result<Url, String> {
    let Some(base) = source.and_then(Source::url) else {
        return Err("application requests require an HTTPS or authorized loopback document".into());
    };
    match resolve_navigation(source, destination).map_err(|e| e.to_string())? {
        Source::Https(url) | Source::Loopback(url) if base.origin() == url.origin() => Ok(url),
        _ => Err("application requests require the document's exact origin".into()),
    }
}
pub(super) async fn fetch(
    client: &reqwest::Client,
    url: &Url,
    request: &ApplicationRequest,
    timeout: std::time::Duration,
    policy: &Policy,
) -> Result<Value, String> {
    policy.validate(url)?;
    if request
        .body
        .as_ref()
        .is_some_and(|body| body.len() > json_browser_engine::MAX_REQUEST_BYTES)
    {
        return Err("request body exceeds 2 MiB".into());
    }
    let method = match request.method {
        RequestMethod::Get => reqwest::Method::GET,
        RequestMethod::Post => reqwest::Method::POST,
    };
    let mut builder = client.request(method, url.clone());
    if let Some(body) = &request.body {
        builder = builder
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body.clone());
    }
    let bytes = loader::send_bytes(
        builder,
        timeout,
        loader::MAX_DOCUMENT_BYTES,
        loader::Media::Json,
    )
    .await?;
    serde_json::from_slice(&bytes).map_err(|e| format!("invalid JSON response: {e}"))
}

impl App {
    pub(super) fn handle_application_request(&mut self) -> bool {
        let Some(request) = self.engine.take_application_request() else {
            return false;
        };
        let id = request.id;
        let result = if self.api_busy.is_some() {
            Err("application request worker is still busy".into())
        } else {
            self.development
                .resource(self.source.as_ref())
                .and_then(|policy| {
                    let url = resolve(self.source.as_ref(), &request.url)?;
                    self.api_loader
                        .as_ref()
                        .ok_or("application request worker is unavailable")?
                        .request(self.document_generation, request, url, policy)
                })
        };
        match result {
            Ok(()) => self.api_busy = Some((self.document_generation, id)),
            Err(error) => {
                if let Some(action) = &mut self.view.last_action {
                    action.finish(&format!("Error: {error}"));
                }
                let _ = self.engine.complete_application_request(id, Err(error));
            }
        }
        true // Loading/error feedback is already committed through engine bindings.
    }

    pub(super) fn finish_application_request(&mut self, event: ApiEvent) -> bool {
        if self.api_busy != Some((event.generation, event.id)) {
            return false;
        }
        self.api_busy = None;
        if event.generation != self.document_generation {
            return false;
        }
        match self
            .engine
            .complete_application_request(event.id, event.result)
        {
            Ok(changed) => {
                if self.debug {
                    eprintln!("application response: {:?}", self.engine.metrics());
                }
                changed.view_changed
            }
            Err(error) => {
                eprintln!("application response: {error}");
                false
            }
        }
    }
}

#[cfg(test)]
#[path = "api_tests.rs"]
mod tests;
