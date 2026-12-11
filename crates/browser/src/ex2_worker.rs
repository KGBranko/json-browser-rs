//! One host-owned slot. Cancellation never implies that the worker has finished.
use crate::{AppEvent, ex2::Module};
use json_browser_engine::{ComponentEventIdentity, ComponentEventRequest};
use json_browser_ex2_host::ExecutionControl;
use std::{
    sync::{
        Arc,
        mpsc::{self, SyncSender},
    },
    time::Duration,
};
use winit::event_loop::EventLoopProxy;

pub const EPOCH_INTERVAL: Duration = Duration::from_millis(10);
const TIMEOUT: Duration = Duration::from_secs(1);

pub struct ComponentEvent {
    pub identity: ComponentEventIdentity,
    pub result: Result<bool, String>,
}
struct Work {
    request: ComponentEventRequest,
    module: Arc<Module>,
    control: ExecutionControl,
}
struct Active {
    identity: ComponentEventIdentity,
    module: Arc<Module>,
    control: ExecutionControl,
}
pub struct ComponentWorker {
    sender: SyncSender<Work>,
    active: Option<Active>,
}

impl ComponentWorker {
    pub fn new(proxy: EventLoopProxy<AppEvent>) -> Result<Self, std::io::Error> {
        Self::spawn(move |event| proxy.send_event(event).is_ok())
    }
    pub(super) fn spawn(
        send: impl Fn(AppEvent) -> bool + Send + 'static,
    ) -> Result<Self, std::io::Error> {
        Self::spawn_with(send, |module, completed, control| {
            module
                .prepared
                .request_completion_interruptible(completed, control)
                .map_err(|e| crate::ex2::diagnostic(format_args!("{e:#}")))
        })
    }
    fn spawn_with(
        send: impl Fn(AppEvent) -> bool + Send + 'static,
        run: impl Fn(Arc<Module>, bool, ExecutionControl) -> Result<bool, String> + Send + 'static,
    ) -> Result<Self, std::io::Error> {
        let (sender, receiver) = mpsc::sync_channel::<Work>(1);
        std::thread::Builder::new()
            .name("ex2-component".into())
            .stack_size(2 * 1024 * 1024)
            .spawn(move || {
                while let Ok(work) = receiver.recv() {
                    let result = run(work.module, work.request.completed, work.control);
                    if !send(AppEvent::Component(ComponentEvent {
                        identity: work.request.identity,
                        result,
                    })) {
                        break;
                    }
                }
            })?;
        Ok(Self {
            sender,
            active: None,
        })
    }
    pub fn submit(
        &mut self,
        request: ComponentEventRequest,
        module: Arc<Module>,
    ) -> Result<(), &'static str> {
        if self.active.is_some() {
            return Err("Component worker is busy");
        }
        let control = ExecutionControl::new(TIMEOUT);
        let active = Active {
            identity: request.identity.clone(),
            module: module.clone(),
            control: control.clone(),
        };
        self.sender
            .try_send(Work {
                request,
                module,
                control,
            })
            .map_err(|_| "Component worker is unavailable")?;
        self.active = Some(active);
        Ok(())
    }
    pub fn is_busy(&self) -> bool {
        self.active.is_some()
    }
    pub fn tick(&self) {
        if let Some(active) = &self.active {
            active.module.prepared.increment_epoch();
        }
    }
    pub fn cancel(&self) {
        if let Some(active) = &self.active {
            active.control.cancel();
            active.module.prepared.increment_epoch();
        }
    }
    pub fn finish(&mut self, identity: &ComponentEventIdentity) -> bool {
        if !self
            .active
            .as_ref()
            .is_some_and(|a| &a.identity == identity)
        {
            return false;
        }
        self.active = None;
        true
    }
}
impl Drop for ComponentWorker {
    fn drop(&mut self) {
        self.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ex2_tests::{activate, completion, configured, open};

    #[test]
    fn cancelled_reload_retains_one_slot_until_matching_completion_and_recovers() {
        let (mut app, doc, _module, loader_events) = configured();
        let (send, events) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        app.component_worker = Some(
            ComponentWorker::spawn_with(
                move |e| send.send(e).is_ok(),
                move |module, value, control| {
                    gate.recv_timeout(Duration::from_secs(5)).unwrap();
                    module
                        .prepared
                        .request_completion_interruptible(value, control)
                        .map_err(|e| e.to_string())
                },
            )
            .unwrap(),
        );
        activate(&mut app);
        let old_instance = app.ex2.as_ref().unwrap().instance.clone().unwrap();
        open(&mut app, &doc, &loader_events);
        assert_ne!(
            app.ex2.as_ref().unwrap().instance.as_ref(),
            Some(&old_instance)
        );
        assert!(app.component_worker.as_ref().unwrap().is_busy());
        activate(&mut app);
        assert!(app.component_status.as_ref().unwrap().contains("busy"));
        assert!(app.engine.take_component_event().is_none());
        release.send(()).unwrap();
        let old = completion(&events);
        let old_id = old.identity.clone();
        assert!(!app.finish_component(old));
        assert!(!app.component_worker.as_ref().unwrap().is_busy());
        assert_eq!(
            app.engine.state("taskDone"),
            Some(&serde_json::json!(false))
        );
        activate(&mut app);
        assert!(!app.component_worker.as_mut().unwrap().finish(&old_id));
        release.send(()).unwrap();
        assert!(app.finish_component(completion(&events)));
        assert_eq!(app.engine.state("taskDone"), Some(&serde_json::json!(true)));
    }

    #[test]
    fn navigation_removal_and_close_cancel_without_joining_or_reauthorizing() {
        let (mut app, _doc, _module, _events) = configured();
        let (send, events) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        app.component_worker = Some(
            ComponentWorker::spawn_with(
                move |e| send.send(e).is_ok(),
                move |module, value, control| {
                    gate.recv_timeout(Duration::from_secs(5)).unwrap();
                    module
                        .prepared
                        .request_completion_interruptible(value, control)
                        .map_err(|e| e.to_string())
                },
            )
            .unwrap(),
        );
        activate(&mut app);
        let root = app.engine.find("ex2/status").unwrap();
        app.engine.remove_subtree(root).unwrap();
        app.handle_component();
        assert!(app.ex2.as_ref().unwrap().instance.is_none());
        assert!(app.component_worker.as_ref().unwrap().is_busy());
        app.open_document(
            Some(crate::Source::File(
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("../../examples/hello.json"),
            )),
            "away",
        )
        .unwrap();
        assert!(app.ex2.is_none());
        release.send(()).unwrap();
        assert!(!app.finish_component(completion(&events)));
        assert!(app.engine.find("ex2/status").is_none());
        // Exercise an occupied worker's Drop independently from document lifetime.
        let (mut other, _doc, _module, _events) = configured();
        let (send, events) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        other.component_worker = Some(
            ComponentWorker::spawn_with(
                move |e| send.send(e).is_ok(),
                move |_, _, _| {
                    gate.recv_timeout(Duration::from_secs(5)).unwrap();
                    Ok(true)
                },
            )
            .unwrap(),
        );
        activate(&mut other);
        other.invalidate_session();
        let start = std::time::Instant::now();
        drop(other.component_worker.take());
        assert!(
            start.elapsed() < Duration::from_secs(1),
            "worker drop joined blocked execution"
        );
        release.send(()).unwrap();
        let _ = completion(&events);
    }
}
