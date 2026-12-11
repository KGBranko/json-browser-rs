//! Host-owned component identity, scalar constraints and presentation commits.
use super::*;
use json_browser_protocol::pilot::{Descriptor, Domain, Input, Leaf, Part, Presentation};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Debug)]
pub struct PilotTicket {
    document: Arc<()>,
    pub root: NodeId,
    serial: u64,
    revision: u64,
    pub source: Option<NodeId>,
}
impl PartialEq for PilotTicket {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.document, &other.document)
            && self.root == other.root
            && self.serial == other.serial
    }
}
impl Eq for PilotTicket {}
#[derive(Clone)]
pub struct PilotWork {
    pub ticket: PilotTicket,
    pub properties: BTreeMap<String, Value>,
    pub source: Option<String>,
}
pub struct PilotSurface {
    pub width: f64,
    pub height: f64,
    pub label: String,
    pub value: u32,
    pub min: u32,
    pub max: u32,
    pub commands: Vec<Value>,
    pub available: bool,
}
pub struct PilotMount {
    pub name: String,
    pub descriptor: Arc<Descriptor>,
    pub bindings: BTreeMap<String, Input>,
    pub events: BTreeMap<String, String>,
    pub ids: BTreeMap<String, NodeId>,
    revision: u64,
    job: Option<u64>,
    dirty: bool,
    pub ready: bool,
    pub error: Option<String>,
    presentation: Presentation,
}
pub struct PilotCandidate {
    pub name: String,
    pub parent: NodeId,
    pub descriptor: Arc<Descriptor>,
    pub bindings: BTreeMap<String, Input>,
    pub events: BTreeMap<String, String>,
    pub presentation: Presentation,
}
struct Pending {
    work: PilotWork,
    dispatched: bool,
    output_changed: bool,
}
pub(super) struct Mounts {
    document: Arc<()>,
    next: u64,
    pub mounts: BTreeMap<NodeId, PilotMount>,
    pending: Option<Pending>,
}
impl Default for Mounts {
    fn default() -> Self {
        Self {
            document: Arc::new(()),
            next: 0,
            mounts: BTreeMap::new(),
            pending: None,
        }
    }
}
impl Mounts {
    pub fn remove(&mut self, id: NodeId) {
        self.mounts.remove(&id);
        if self
            .pending
            .as_ref()
            .is_some_and(|p| p.work.ticket.root == id)
        {
            self.pending = None;
        }
    }
    pub fn pending(&self) -> bool {
        self.pending.is_some()
    }
    pub fn validate(&self, key: &str, value: &Value) -> Result<(), Error> {
        for mount in self.mounts.values() {
            for (p, input) in &mount.bindings {
                if matches!(input, Input::State { state } if state == key)
                    && !mount.descriptor.properties[p].accepts(value)
                {
                    return Err(Error(format!(
                        "component pilot: {key} violates {}.{p}",
                        mount.name
                    )));
                }
                if matches!(input, Input::State { state } if state == key)
                    && value.as_str() == Some("")
                    && mount.descriptor.parts().iter().any(|part| matches!(part, Part::Surface { semantics, .. } if semantics.label == *p))
                { return Err(Error("component pilot: progress label cannot be empty".into())); }
            }
            for (event, output) in &mount.events {
                if output == key
                    && !mount.descriptor.properties[&mount.descriptor.events[event]].accepts(value)
                {
                    return Err(Error(format!(
                        "component pilot: {key} violates event {event}"
                    )));
                }
            }
        }
        Ok(())
    }
}
impl Engine {
    pub fn pilot_mounts(&self) -> &BTreeMap<NodeId, PilotMount> {
        &self.pilots.mounts
    }
    pub fn pilot_owner(&self, node: NodeId) -> Option<NodeId> {
        self.pilots
            .mounts
            .iter()
            .find_map(|(root, m)| m.ids.values().any(|id| *id == node).then_some(*root))
    }
    pub fn pilot_available(&self, node: NodeId) -> bool {
        self.pilot_owner(node)
            .is_none_or(|root| self.pilots.mounts[&root].ready)
    }
    pub fn pilot_validate_mount(&self, candidate: &PilotCandidate) -> Result<(), Error> {
        self.pilot_check(candidate).map(|_| ())
    }
    fn pilot_check(&self, candidate: &PilotCandidate) -> Result<(Option<NodeId>, Node), Error> {
        let PilotCandidate {
            name,
            parent,
            descriptor,
            bindings,
            events,
            presentation,
        } = candidate;
        let parent = *parent;
        descriptor.validate()?;
        presentation.validate(descriptor)?;
        if !json_browser_protocol::pilot::identifier(name) {
            return Err(Error("component pilot: invalid instance name".into()));
        }
        let old = self
            .pilots
            .mounts
            .iter()
            .find_map(|(id, m)| (m.name == *name).then_some(*id));
        if old.is_none() && self.pilots.mounts.len() >= 8 {
            return Err(Error("component pilot: mount limit".into()));
        }
        if !self
            .nodes
            .get(parent)
            .is_some_and(|n| matches!(n.kind, Kind::Container(_)) && n.item.is_none())
            || self.pilot_owner(parent).is_some()
            || self.within_group_link(parent)
            || self.repeats.contains_key(&parent)
        {
            return Err(Error(
                "component pilot: expected an ordinary live container".into(),
            ));
        }
        let snapshot = descriptor.snapshot(bindings, &self.state)?;
        if events.len() != descriptor.events.len() {
            return Err(Error("component pilot: event mapping count".into()));
        }
        for (event, prop) in &descriptor.events {
            let key = events
                .get(event)
                .ok_or_else(|| Error("component pilot: missing event mapping".into()))?;
            if !self
                .state
                .get(key)
                .is_some_and(|v| descriptor.properties[prop].accepts(v))
            {
                return Err(Error("component pilot: invalid event destination".into()));
            }
        }
        for part in descriptor.parts() {
            if let Part::Surface { semantics, .. } = part
                && snapshot[&semantics.label]
                    .as_str()
                    .is_none_or(str::is_empty)
            {
                return Err(Error("component pilot: empty progress label".into()));
            }
        }
        let source = part_node(&descriptor.root, name, presentation);
        for id in source.validate_in(&json_browser_protocol::ValidationContext::new(
            &self.state,
            &self.schemas,
        ))? {
            if let Some(live) = self.author_ids.get(&id)
                && Some(self.pilot_owner(*live).unwrap_or(*live)) != old
            {
                return Err(Error("component pilot: live ID collision".into()));
            }
        }
        Ok((old, source))
    }
    pub fn pilot_mount(&mut self, candidate: PilotCandidate) -> Result<NodeId, Error> {
        let (old, source) = self.pilot_check(&candidate)?;
        let PilotCandidate {
            name,
            parent,
            descriptor,
            bindings,
            events,
            presentation,
        } = candidate;
        let position = old
            .and_then(|old| self.nodes[parent].children.iter().position(|id| *id == old))
            .unwrap_or(self.nodes[parent].children.len());
        // All fallible validation precedes removal/allocation, including replacement.
        if let Some(old) = old {
            self.remove_subtree(old)?;
        } else {
            self.begin_change();
        }
        let root = self.instantiate(source, Some(parent));
        self.nodes[parent].children.insert(position, root);
        self.dirty
            .structural
            .push(StructuralChange::Attached { parent, node: root });
        self.dirty_ancestors(parent);
        let ids = descriptor
            .parts()
            .iter()
            .map(|p| {
                (
                    p.id().into(),
                    self.find(&format!("pilot/{name}/{}", p.id())).unwrap(),
                )
            })
            .collect();
        self.pilots.mounts.insert(
            root,
            PilotMount {
                name,
                descriptor,
                bindings,
                events,
                ids,
                revision: 0,
                job: None,
                dirty: false,
                ready: true,
                error: None,
                presentation,
            },
        );
        self.pilot_buttons(root);
        Ok(root)
    }
    fn pilot_buttons(&mut self, root: NodeId) {
        let Some(mount) = self.pilots.mounts.get(&root) else {
            return;
        };
        let values = mount
            .descriptor
            .snapshot(&mount.bindings, &self.state)
            .expect("validated live domains");
        let changes: Vec<_> = mount
            .descriptor
            .parts()
            .into_iter()
            .filter_map(|p| {
                if let Part::Button { id, enabled, .. } = p {
                    Some((
                        mount.ids[id],
                        enabled.as_ref().is_none_or(|p| values[p] == true),
                    ))
                } else {
                    None
                }
            })
            .collect();
        for (id, enabled) in changes {
            if self.nodes[id].enabled != enabled {
                self.nodes[id].enabled = enabled;
                self.dirty.paint.insert(id);
                self.dirty.hit_test.insert(id);
            }
        }
    }
    pub(super) fn pilot_changed(&mut self, key: &str) {
        let mut changed = Vec::new();
        for (root, m) in &mut self.pilots.mounts {
            if m.bindings
                .values()
                .any(|p| matches!(p, Input::State { state } if state == key))
            {
                m.revision = m
                    .revision
                    .checked_add(1)
                    .expect("component input revision exhausted");
                m.dirty = true;
                m.ready = false;
                m.error = None;
                changed.push(*root);
            }
        }
        if let Some(p) = &mut self.pilots.pending
            && self
                .pilots
                .mounts
                .get(&p.work.ticket.root)
                .is_some_and(|m| m.events.values().any(|s| s == key))
        {
            p.output_changed = true;
        }
        // Busy state gates activation separately, retaining the focused node.
        for root in changed {
            let ids: Vec<_> = self.pilots.mounts[&root].ids.values().copied().collect();
            for id in ids {
                if matches!(self.nodes[id].kind, Kind::Button(_)) {
                    self.dirty.paint.insert(id);
                    self.dirty.hit_test.insert(id);
                }
            }
        }
    }
    fn pilot_ticket(&mut self, root: NodeId, source: Option<NodeId>) -> Result<PilotWork, Error> {
        let m = self
            .pilots
            .mounts
            .get(&root)
            .ok_or_else(|| Error("component pilot: removed instance".into()))?;
        let properties = m.descriptor.snapshot(&m.bindings, &self.state)?;
        self.pilots.next = self
            .pilots
            .next
            .checked_add(1)
            .ok_or_else(|| Error("component pilot: request identity exhausted".into()))?;
        Ok(PilotWork {
            ticket: PilotTicket {
                document: self.pilots.document.clone(),
                root,
                revision: m.revision,
                serial: self.pilots.next,
                source,
            },
            properties,
            source: source.and_then(|id| {
                m.ids
                    .iter()
                    .find_map(|(name, v)| (*v == id).then(|| name.clone()))
            }),
        })
    }
    pub fn pilot_present(&mut self, root: NodeId) -> Result<PilotWork, Error> {
        let work = self.pilot_ticket(root, None)?;
        let m = self.pilots.mounts.get_mut(&root).unwrap();
        m.dirty = false;
        m.ready = false;
        m.job = Some(work.ticket.serial);
        self.pilot_buttons(root);
        Ok(work)
    }
    pub fn pilot_dirty(&self) -> Vec<NodeId> {
        self.pilots
            .mounts
            .iter()
            .filter_map(|(id, m)| (m.dirty && m.job.is_none()).then_some(*id))
            .collect()
    }
    pub fn pilot_retry(&mut self, root: NodeId) {
        if let Some(m) = self.pilots.mounts.get_mut(&root) {
            m.dirty = true;
        }
    }
    pub fn pilot_checkpoint(&mut self, root: NodeId) -> Result<PilotWork, Error> {
        self.pilot_ticket(root, None)
    }
    pub fn pilot_current(&self, ticket: &PilotTicket) -> bool {
        Arc::ptr_eq(&ticket.document, &self.pilots.document)
            && self
                .pilots
                .mounts
                .get(&ticket.root)
                .is_some_and(|m| m.revision == ticket.revision)
    }
    pub fn pilot_finish_present(
        &mut self,
        ticket: &PilotTicket,
        result: Result<Presentation, String>,
    ) -> Result<(), Error> {
        if !Arc::ptr_eq(&ticket.document, &self.pilots.document) {
            return Err(Error("component pilot: old document".into()));
        }
        let m = self
            .pilots
            .mounts
            .get_mut(&ticket.root)
            .filter(|m| m.job == Some(ticket.serial))
            .ok_or_else(|| Error("component pilot: obsolete presentation".into()))?;
        m.job = None;
        if m.revision != ticket.revision {
            return Err(Error("component pilot: changed inputs".into()));
        }
        let presentation = match result.and_then(|p| {
            p.validate(&m.descriptor)
                .map(|()| p)
                .map_err(|e| e.to_string())
        }) {
            Ok(p) => p,
            Err(e) => {
                m.error = Some(e.chars().take(1024).collect());
                return Err(Error(
                    "component pilot: presentation failed; displayed data is stale".into(),
                ));
            }
        };
        let changes: Vec<_> = presentation
            .nodes
            .iter()
            .filter_map(|p| {
                if let Leaf::Text { id, text } = p {
                    Some((m.ids[id], text.clone()))
                } else {
                    None
                }
            })
            .collect();
        m.presentation = presentation;
        m.ready = true;
        m.error = None;
        for (id, text) in changes {
            if self.nodes[id].text.as_ref() != Some(&text) {
                self.nodes[id].text = Some(text);
                self.dirty.text_measure.insert(id);
                self.dirty.paint.insert(id);
                self.dirty.hit_test.insert(id);
                self.dirty_ancestors(id);
            }
        }
        self.pilot_buttons(ticket.root);
        Ok(())
    }
    pub(super) fn pilot_activate(&mut self, source: NodeId) -> Result<MutationResult, Error> {
        if !self.pilot_available(source) {
            return Err(Error(
                "component pilot: displayed data is stale; activation blocked".into(),
            ));
        }
        if self.pilots.pending.is_some() {
            return Err(Error("component pilot: event busy".into()));
        }
        let root = self
            .pilot_owner(source)
            .ok_or_else(|| Error("component pilot: unowned activation".into()))?;
        let work = self.pilot_ticket(root, Some(source))?;
        self.pilots.pending = Some(Pending {
            work,
            dispatched: false,
            output_changed: false,
        });
        Ok(MutationResult::default())
    }
    pub fn pilot_take_event(&mut self) -> Option<PilotWork> {
        let p = self.pilots.pending.as_mut()?;
        if p.dispatched {
            None
        } else {
            p.dispatched = true;
            Some(p.work.clone())
        }
    }
    pub fn pilot_finish_event(
        &mut self,
        ticket: &PilotTicket,
        result: Result<Option<(String, Value)>, String>,
    ) -> Result<MutationResult, Error> {
        let p = self
            .pilots
            .pending
            .as_ref()
            .filter(|p| p.dispatched && p.work.ticket == *ticket)
            .ok_or_else(|| Error("component pilot: obsolete event".into()))?;
        let m = self.pilots.mounts.get(&ticket.root);
        let valid = !p.output_changed
            && m.is_some_and(|m| m.revision == ticket.revision && m.ready)
            && ticket.source.is_some_and(|s| self.is_interactive(s));
        self.pilots.pending = None;
        if !valid {
            return Err(Error("component pilot: event conflict".into()));
        }
        let Some((event, value)) = result.map_err(|e| Error(e.chars().take(1024).collect()))?
        else {
            return Ok(MutationResult::default());
        };
        let m = &self.pilots.mounts[&ticket.root];
        let source = ticket.source.unwrap();
        let expected = m.descriptor.parts().into_iter().find_map(|p| match p {
            Part::Button { id, event, .. } if m.ids[id] == source => Some(event),
            _ => None,
        });
        if expected != Some(&event)
            || !m.descriptor.properties[&m.descriptor.events[&event]].accepts(&value)
        {
            return Err(Error("component pilot: invalid event/domain".into()));
        }
        let key = m.events[&event].clone();
        self.write_state(&key, value)
    }
    pub fn pilot_surface(&self, id: NodeId) -> Option<PilotSurface> {
        let m = &self.pilots.mounts[&self.pilot_owner(id)?];
        let p = m
            .descriptor
            .parts()
            .into_iter()
            .find(|p| m.ids[p.id()] == id)?;
        let Part::Surface {
            width,
            height,
            semantics,
            ..
        } = p
        else {
            return None;
        };
        let values = m.descriptor.snapshot(&m.bindings, &self.state).ok()?;
        let Domain::U32 { min, max } = m.descriptor.properties[&semantics.value] else {
            return None;
        };
        let commands = m.presentation.nodes.iter().find_map(|p| {
            if let Leaf::Surface { id: name, commands } = p {
                (m.ids[name] == id).then(|| commands.clone())
            } else {
                None
            }
        })?;
        Some(PilotSurface {
            width: *width,
            height: *height,
            label: values[&semantics.label].as_str()?.into(),
            value: values[&semantics.value].as_u64()? as u32,
            min,
            max,
            commands,
            available: m.ready,
        })
    }
}
fn part_node(part: &Part, name: &str, presentation: &Presentation) -> Node {
    let id = Some(format!("pilot/{name}/{}", part.id()));
    let bindings = Default::default();
    let text = Expr::String(
        presentation
            .nodes
            .iter()
            .find_map(|n| match n {
                Leaf::Text { id, text } if id == part.id() => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_default(),
    );
    match part {
        Part::Container {
            style,
            layout,
            children,
            ..
        } => Node::Container {
            destination: None,
            heading_level: None,
            label: None,
            id,
            bindings,
            style: style.clone(),
            layout: layout.clone(),
            children: children
                .iter()
                .map(|p| part_node(p, name, presentation))
                .collect(),
        },
        Part::Button { style, .. } => Node::Button {
            id,
            bindings,
            style: style.clone(),
            text,
            on_click: Action::PilotEmit,
        },
        Part::Text { style, .. } | Part::Surface { style, .. } => Node::Text {
            heading_level: None,
            id,
            bindings,
            style: style.clone(),
            text,
        },
    }
}
