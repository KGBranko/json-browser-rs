//! One occupied execution slot and one replaceable candidate-loader slot.
use crate::{
    AppEvent,
    pilot::{Candidate, Preparation},
};
use json_browser_component_pilot_host::{Control, Prepared};
use json_browser_engine::{PilotTicket, PilotWork};
use json_browser_protocol::pilot::Presentation;
use std::sync::{
    Arc,
    mpsc::{self, SyncSender},
};
use tokio::sync::watch;
use winit::event_loop::EventLoopProxy;

pub enum ResultData {
    Presentation(Result<Presentation, String>),
    Event(Result<Option<(String, serde_json::Value)>, String>),
}
pub enum Event {
    Prepared {
        id: u64,
        generation: u64,
        result: Result<Vec<Candidate>, String>,
    },
    Executed {
        ticket: PilotTicket,
        result: ResultData,
    },
}
struct Work {
    job: PilotWork,
    module: Arc<Prepared>,
    control: Control,
}
struct Active {
    ticket: PilotTicket,
    module: Arc<Prepared>,
    control: Control,
}
pub struct Worker {
    sender: SyncSender<Work>,
    active: Option<Active>,
}
fn error(e: impl std::fmt::Display) -> String {
    e.to_string().chars().take(1024).collect()
}
impl Worker {
    pub fn new(proxy: EventLoopProxy<AppEvent>) -> Result<Self, std::io::Error> {
        let (sender, receiver) = mpsc::sync_channel::<Work>(1);
        std::thread::Builder::new()
            .name("component-pilot".into())
            .stack_size(2 * 1024 * 1024)
            .spawn(move || {
                while let Ok(work) = receiver.recv() {
                    let result = if let Some(source) = &work.job.source {
                        ResultData::Event(
                            work.module
                                .activate(&work.job.properties, source, work.control)
                                .map_err(error),
                        )
                    } else {
                        ResultData::Presentation(
                            work.module
                                .present(&work.job.properties, work.control)
                                .map_err(error),
                        )
                    };
                    if proxy
                        .send_event(AppEvent::Pilot(Box::new(Event::Executed {
                            ticket: work.job.ticket,
                            result,
                        })))
                        .is_err()
                    {
                        break;
                    }
                }
            })?;
        Ok(Self {
            sender,
            active: None,
        })
    }
    pub fn busy(&self) -> bool {
        self.active.is_some()
    }
    pub fn submit(&mut self, job: PilotWork, module: Arc<Prepared>) -> Result<(), &'static str> {
        if self.busy() {
            return Err("Component worker is busy");
        }
        let control = Control::default();
        let active = Active {
            ticket: job.ticket.clone(),
            module: module.clone(),
            control: control.clone(),
        };
        self.sender
            .try_send(Work {
                job,
                module,
                control,
            })
            .map_err(|_| "Component worker is unavailable")?;
        self.active = Some(active);
        Ok(())
    }
    pub fn tick(&self) {
        if let Some(a) = &self.active {
            a.module.tick();
        }
    }
    pub fn cancel(&self, root: Option<json_browser_engine::NodeId>) {
        if let Some(a) = &self.active
            && root.is_none_or(|r| r == a.ticket.root)
        {
            a.control.cancel();
            a.module.tick();
        }
    }
    pub fn finish(&mut self, ticket: &PilotTicket) -> bool {
        if self.active.as_ref().is_none_or(|a| a.ticket != *ticket) {
            return false;
        }
        self.active = None;
        true
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel(None);
    }
}

#[derive(Clone)]
pub struct Request {
    pub id: u64,
    pub generation: u64,
    pub preparations: Vec<Preparation>,
}
pub struct Loader {
    sender: watch::Sender<Option<Request>>,
}
impl Loader {
    pub fn new(proxy: EventLoopProxy<AppEvent>) -> Result<Self, std::io::Error> {
        let (sender, mut receiver) = watch::channel::<Option<Request>>(None);
        let runtime = tokio::runtime::Builder::new_current_thread().build()?;
        std::thread::Builder::new()
            .name("component-pilot-loader".into())
            .stack_size(2 * 1024 * 1024)
            .spawn(move || {
                runtime.block_on(async move {
                    while receiver.changed().await.is_ok() {
                        let Some(request) = receiver.borrow_and_update().clone() else {
                            continue;
                        };
                        let result = request
                            .preparations
                            .into_iter()
                            .map(crate::pilot::prepare)
                            .collect();
                        if proxy
                            .send_event(AppEvent::Pilot(Box::new(Event::Prepared {
                                id: request.id,
                                generation: request.generation,
                                result,
                            })))
                            .is_err()
                        {
                            break;
                        }
                    }
                });
            })?;
        Ok(Self { sender })
    }
    pub fn request(&self, request: Request) -> Result<(), &'static str> {
        self.sender
            .send(Some(request))
            .map_err(|_| "Component loader unavailable")
    }
    pub fn cancel(&self) {
        let _ = self.sender.send(None);
    }
}
