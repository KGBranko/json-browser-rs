//! Explicit local configuration and native host operations for the component pilot.
use crate::{
    App, AppEvent, Source,
    pilot_worker::{self, ResultData},
};
use json_browser_component_pilot_host::{Control, Prepared};
use json_browser_engine::{Engine, NodeId, PilotCandidate, PilotTicket};
use json_browser_protocol::pilot::{self, Input, Presentation};
use serde::Deserialize;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, ffi::OsString, io::Read, path::PathBuf, sync::Arc};
use winit::{
    event::ElementState,
    event_loop::EventLoopProxy,
    keyboard::{Key, NamedKey},
};

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mount {
    pub instance: String,
    pub parent: String,
    pub candidates: Vec<PathBuf>,
    pub properties: BTreeMap<String, Input>,
    pub events: BTreeMap<String, String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileGrant {
    version: u32,
    mounts: Vec<Mount>,
}
pub struct Grant {
    pub source: Source,
    pub mounts: Vec<Mount>,
}
pub fn launch(args: Vec<OsString>) -> Result<(Vec<OsString>, Option<Grant>), Box<dyn Error>> {
    if args.first().is_none_or(|a| a != "--component-pilot") {
        return Ok((args, None));
    }
    if args.len() != 3 {
        return Err("usage: json-browser --component-pilot DOCUMENT.json GRANT.json".into());
    }
    let source = Source::from_argument(&args[1])?;
    if !matches!(source, Source::File(_)) {
        return Err("component pilot requires a local document".into());
    }
    let Source::File(path) = Source::from_argument(&args[2])? else {
        return Err("component grant must be local".into());
    };
    let mut text = String::new();
    std::fs::File::open(&path)?
        .take((pilot::MAX_BYTES + 1) as u64)
        .read_to_string(&mut text)?;
    let mut file: FileGrant = pilot::parse(&text)?;
    if file.version != 1 || file.mounts.is_empty() || file.mounts.len() > 8 {
        return Err("component grant version/mount limit".into());
    }
    let mut names = std::collections::HashSet::new();
    for m in &mut file.mounts {
        if !pilot::identifier(&m.instance)
            || !names.insert(m.instance.clone())
            || m.parent.is_empty()
            || !(1..=4).contains(&m.candidates.len())
        {
            return Err("invalid component instance/parent/candidate count".into());
        }
        for candidate in &mut m.candidates {
            // Validate the original syntax before resolving relative to the grant.
            if !matches!(
                Source::from_argument(candidate.as_os_str())?,
                Source::File(_)
            ) {
                return Err("component candidates must be local".into());
            }
            let joined = path.parent().unwrap().join(&*candidate);
            let Source::File(absolute) = Source::from_argument(joined.as_os_str())? else {
                unreachable!()
            };
            *candidate = absolute;
        }
    }
    Ok((
        vec![args[1].clone()],
        Some(Grant {
            source,
            mounts: file.mounts,
        }),
    ))
}
pub struct Entry {
    pub config: Mount,
    pub selected: usize,
    pub module: Option<Arc<Prepared>>,
    pub root: Option<NodeId>,
}
pub struct Session {
    pub source: Source,
    pub entries: Vec<Entry>,
    pub selected: usize,
    pub worker: pilot_worker::Worker,
    loader: pilot_worker::Loader,
    request: u64,
    pub pending: Option<u64>,
    cursor: usize,
    pub status: String,
}
impl Session {
    pub fn new(grant: Grant, proxy: EventLoopProxy<AppEvent>) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            source: grant.source,
            entries: grant
                .mounts
                .into_iter()
                .map(|config| Entry {
                    config,
                    selected: 0,
                    module: None,
                    root: None,
                })
                .collect(),
            selected: 0,
            worker: pilot_worker::Worker::new(proxy.clone())?,
            loader: pilot_worker::Loader::new(proxy)?,
            request: 0,
            pending: None,
            cursor: 0,
            status: "Preparing components".into(),
        })
    }
    fn request(
        &mut self,
        engine: &mut Engine,
        generation: u64,
        targets: &[usize],
        replace: bool,
    ) -> Result<(), Box<dyn Error>> {
        let preparations = targets
            .iter()
            .map(|index| {
                let e = &self.entries[*index];
                let parent = engine
                    .find(&e.config.parent)
                    .ok_or("component parent not found")?;
                let checkpoint = e
                    .root
                    .filter(|r| engine.node(*r).is_some())
                    .map(|r| engine.pilot_checkpoint(r))
                    .transpose()?;
                let mut state = Map::new();
                for input in e.config.properties.values() {
                    if let Input::State { state: key } = input
                        && let Some(v) = engine.state(key)
                    {
                        state.insert(key.clone(), v.clone());
                    }
                }
                let candidate = if replace {
                    (e.selected + 1) % e.config.candidates.len()
                } else {
                    e.selected
                };
                Ok(Preparation {
                    index: *index,
                    config: e.config.clone(),
                    parent,
                    checkpoint: checkpoint.map(|w| w.ticket),
                    selected: candidate,
                    module: if replace { None } else { e.module.clone() },
                    state,
                })
            })
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
        self.request += 1;
        self.pending = Some(self.request);
        self.loader.request(pilot_worker::Request {
            id: self.request,
            generation,
            preparations,
        })?;
        self.status = "Preparing selected components; current application remains active".into();
        Ok(())
    }
    fn cancel(&mut self) {
        self.worker.cancel(None);
        self.loader.cancel();
        self.pending = None;
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        self.cancel();
    }
}
#[derive(Clone)]
pub struct Preparation {
    pub index: usize,
    config: Mount,
    parent: NodeId,
    checkpoint: Option<PilotTicket>,
    selected: usize,
    module: Option<Arc<Prepared>>,
    state: Map<String, Value>,
}
pub struct Candidate {
    preparation: Preparation,
    module: Arc<Prepared>,
    presentation: Presentation,
    values: BTreeMap<String, Value>,
}
pub fn prepare(preparation: Preparation) -> Result<Candidate, String> {
    let result = (|| -> Result<_, Box<dyn Error>> {
        let module = if let Some(module) = &preparation.module {
            module.clone()
        } else {
            let bytes = json_browser_component_pilot_host::read_bounded(
                &preparation.config.candidates[preparation.selected],
            )?;
            Arc::new(Prepared::new(
                &bytes,
                format!("{:x}", Sha256::digest(&bytes)),
            )?)
        };
        let values = module
            .descriptor
            .snapshot(&preparation.config.properties, &preparation.state)?;
        let presentation = module.present(&values, Control::default())?;
        Ok(Candidate {
            preparation,
            module,
            presentation,
            values,
        })
    })();
    result.map_err(|e| e.to_string().chars().take(1024).collect())
}
impl App {
    pub(super) fn start_pilot(&mut self) -> Result<(), Box<dyn Error>> {
        if let Some(s) = &mut self.pilot {
            let targets: Vec<_> = (0..s.entries.len()).collect();
            s.request(&mut self.engine, self.document_generation, &targets, false)?;
        }
        self.pilot_status();
        Ok(())
    }
    pub(super) fn pilot_status(&mut self) {
        let text = self
            .pilot
            .as_ref()
            .map(|s| {
                let stale = self.engine.pilot_mounts().values().any(|m| !m.ready);
                format!(
                    "Components — target: {} (F8). {}{}",
                    s.entries[s.selected].config.instance,
                    s.status,
                    if stale {
                        " Displayed component data is stale/unavailable."
                    } else {
                        ""
                    }
                )
            })
            .unwrap_or_default();
        let _ = self
            .bar
            .engine
            .write_state("pilotVisible", self.pilot.is_some().into());
        if self
            .bar
            .engine
            .write_state("pilotStatus", text.into())
            .is_ok_and(|r| r.view_changed)
        {
            self.request_redraw();
        }
    }
    pub(super) fn drive_pilot(&mut self) {
        let Some(s) = &mut self.pilot else {
            return;
        };
        for e in &mut s.entries {
            if e.root.is_some_and(|r| self.engine.node(r).is_none()) {
                s.worker.cancel(e.root);
                e.root = None;
            }
        }
        if let Some(work) = self.engine.pilot_take_event() {
            let module = s
                .entries
                .iter()
                .find(|e| e.root == Some(work.ticket.root))
                .and_then(|e| e.module.clone());
            let ticket = work.ticket.clone();
            let result = module
                .ok_or("Component authorization unavailable")
                .and_then(|m| s.worker.submit(work, m));
            if let Err(e) = result {
                let _ = self.engine.pilot_finish_event(&ticket, Err(e.into()));
                s.status = e.into();
            }
        }
        if !s.worker.busy() {
            let dirty = self.engine.pilot_dirty();
            for offset in 0..s.entries.len() {
                let index = (s.cursor + offset) % s.entries.len();
                let e = &s.entries[index];
                if let Some(root) = e.root.filter(|r| dirty.contains(r))
                    && let Some(module) = &e.module
                {
                    match self.engine.pilot_present(root) {
                        Ok(work) => {
                            let ticket = work.ticket.clone();
                            if let Err(err) = s.worker.submit(work, module.clone()) {
                                let _ = self.engine.pilot_finish_present(&ticket, Err(err.into()));
                            }
                        }
                        Err(e) => s.status = e.to_string(),
                    }
                    s.cursor = (index + 1) % s.entries.len();
                    break;
                }
            }
        }
        self.pilot_status();
    }
    pub(super) fn finish_pilot(&mut self, event: pilot_worker::Event) -> bool {
        let Some(s) = &mut self.pilot else {
            return false;
        };
        match event {
            pilot_worker::Event::Executed { ticket, result } => {
                if !s.worker.finish(&ticket) {
                    return false;
                }
                let result = match result {
                    ResultData::Presentation(p) => self.engine.pilot_finish_present(&ticket, p),
                    ResultData::Event(e) => self.engine.pilot_finish_event(&ticket, e).map(|_| ()),
                };
                s.status = result.map_or_else(|e| e.to_string(), |()| "Ready".into());
            }
            pilot_worker::Event::Prepared {
                id,
                generation,
                result,
            } => {
                if s.pending != Some(id) || generation != self.document_generation {
                    return false;
                }
                s.pending = None;
                let result = result.and_then(|candidates| {
                    let mut mounts = Vec::new();
                    for c in &candidates {
                        let p = &c.preparation;
                        if p.checkpoint
                            .as_ref()
                            .is_some_and(|t| !self.engine.pilot_current(t))
                            || self.engine.find(&p.config.parent) != Some(p.parent)
                        {
                            return Err("Component target/inputs changed; retry replacement".into());
                        }
                        let state: Map<_, _> = p
                            .config
                            .properties
                            .values()
                            .filter_map(|input| match input {
                                Input::State { state } => {
                                    self.engine.state(state).map(|v| (state.clone(), v.clone()))
                                }
                                _ => None,
                            })
                            .collect();
                        if c.module
                            .descriptor
                            .snapshot(&p.config.properties, &state)
                            .map_err(|e| e.to_string())?
                            != c.values
                        {
                            return Err("Component inputs changed; retry preparation".into());
                        }
                        let mount = PilotCandidate {
                            name: p.config.instance.clone(),
                            parent: p.parent,
                            descriptor: c.module.descriptor.clone(),
                            bindings: p.config.properties.clone(),
                            events: p.config.events.clone(),
                            presentation: c.presentation.clone(),
                        };
                        self.engine
                            .pilot_validate_mount(&mount)
                            .map_err(|e| e.to_string())?;
                        mounts.push(mount);
                    }
                    for (c, mount) in candidates.into_iter().zip(mounts) {
                        let e = &mut s.entries[c.preparation.index];
                        if let Some(old) = e.root {
                            s.worker.cancel(Some(old));
                        }
                        let focused = self.view.input.focused.and_then(|id| {
                            e.root
                                .and_then(|r| self.engine.pilot_mounts().get(&r))
                                .and_then(|m| {
                                    m.ids
                                        .iter()
                                        .find_map(|(name, v)| (*v == id).then(|| name.clone()))
                                })
                        });
                        let root = self.engine.pilot_mount(mount).map_err(|e| e.to_string())?;
                        if let Some(local) = focused {
                            self.view.input.focused = self.engine.pilot_mounts()[&root]
                                .ids
                                .get(&local)
                                .copied()
                                .filter(|id| {
                                    self.engine.node(*id).is_some_and(|n| {
                                        matches!(n.kind, json_browser_engine::Kind::Button(_))
                                    })
                                });
                        }
                        e.root = Some(root);
                        e.selected = c.preparation.selected;
                        e.module = Some(c.module);
                    }
                    Ok(())
                });
                s.status =
                    result.map_or_else(|e| format!("Candidate rejected: {e}"), |()| "Ready".into());
            }
        }
        self.drive_pilot();
        self.update_title();
        true
    }
    pub(super) fn pilot_key(
        &mut self,
        key: &Key,
        state: ElementState,
        repeat: bool,
    ) -> Option<bool> {
        let s = self.pilot.as_mut()?;
        let mods = self.view.input.modifiers;
        let select = *key == Key::Named(NamedKey::F8) && mods.is_empty();
        let command = if mods.is_empty() {
            match key {
                Key::Named(NamedKey::F9) => Some("r"),
                Key::Named(NamedKey::F10) => Some("d"),
                Key::Named(NamedKey::F11) => Some("m"),
                Key::Named(NamedKey::F12) => Some("p"),
                _ => None,
            }
        } else {
            None
        };
        if !select && command.is_none() {
            return None;
        }
        if state != ElementState::Pressed || repeat {
            return Some(false);
        }
        let result = if select {
            s.selected = (s.selected + 1) % s.entries.len();
            s.status = "F9 replace, F10 remove, F11 remount, F12 retry".into();
            Ok(())
        } else {
            match command {
                Some("r") => s.request(
                    &mut self.engine,
                    self.document_generation,
                    &[s.selected],
                    true,
                ),
                Some("m") => {
                    if s.entries[s.selected].root.is_none() {
                        s.request(
                            &mut self.engine,
                            self.document_generation,
                            &[s.selected],
                            false,
                        )
                    } else {
                        Err("Remove the selected instance before remounting".into())
                    }
                }
                Some("d") => {
                    let root = s.entries[s.selected].root;
                    if let Some(root) = root {
                        s.worker.cancel(Some(root));
                        s.entries[s.selected].root = None;
                        self.engine.remove_subtree(root).map_err(Into::into)
                    } else {
                        Ok(())
                    }
                }
                Some("p") => {
                    if let Some(root) = s.entries[s.selected].root {
                        self.engine.pilot_retry(root);
                    }
                    Ok(())
                }
                _ => unreachable!(),
            }
        };
        if let Err(e) = result {
            s.status = e.to_string();
        }
        self.drive_pilot();
        Some(true)
    }
    pub(super) fn pilot_document_committed(&mut self, kind: crate::NavigationKind) {
        if let Some(s) = &mut self.pilot {
            s.cancel();
            if kind == crate::NavigationKind::Bookmark || self.source.as_ref() != Some(&s.source) {
                self.pilot = None;
            } else {
                for e in &mut s.entries {
                    e.root = None;
                }
                if let Err(e) = self.start_pilot()
                    && let Some(s) = &mut self.pilot
                {
                    s.status = e.to_string();
                }
            }
        }
        self.pilot_status();
    }
}
