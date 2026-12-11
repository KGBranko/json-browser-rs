//! EX2b host-owned event boundary. No guest execution, I/O or presentation.
use super::*;
use json_browser_protocol::ComponentEvent;
use std::sync::Arc;

/// Opaque capability tied to one engine/document and one generational root.
/// Retaining a token cannot keep runtime nodes or their subscriptions alive.
#[derive(Clone, Debug)]
pub struct ComponentInstance {
    document: Arc<()>,
    root: NodeId,
}
impl ComponentInstance {
    pub fn root(&self) -> NodeId {
        self.root
    }
}
impl PartialEq for ComponentInstance {
    fn eq(&self, other: &Self) -> bool {
        self.root == other.root && Arc::ptr_eq(&self.document, &other.document)
    }
}
impl Eq for ComponentInstance {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentEventIdentity {
    pub instance: ComponentInstance,
    pub source: NodeId,
    request: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentEventRequest {
    pub identity: ComponentEventIdentity,
    pub event: ComponentEvent,
    pub completed: bool,
}

struct Pending {
    request: ComponentEventRequest,
    output: String,
    changed: bool,
    dispatched: bool,
}

#[derive(Default)]
pub(super) struct Events {
    document: Option<Arc<()>>,
    mounts: HashMap<NodeId, String>,
    sources: HashMap<NodeId, NodeId>,
    pending: Option<Pending>,
    next_request: u64,
}

impl Events {
    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }
    pub fn state_changed(&mut self, key: &str) {
        if let Some(pending) = &mut self.pending
            && pending.output == key
        {
            pending.changed = true;
        }
    }
    pub fn remove_node(&mut self, node: NodeId) {
        self.mounts.remove(&node);
        self.sources.remove(&node);
        if self.pending.as_ref().is_some_and(|p| {
            p.request.identity.source == node || p.request.identity.instance.root == node
        }) {
            self.pending = None;
        }
    }
}

impl Engine {
    /// Trusted host entry point, after component/module and property validation.
    /// Only this mounted subtree can emit events; ordinary appends cannot.
    pub fn append_component_child(
        &mut self,
        parent: NodeId,
        source: Node,
        completed: &str,
    ) -> Result<ComponentInstance, Error> {
        if !self.state.get(completed).is_some_and(Value::is_boolean) {
            return Err(Error("component completed mapping must name a bool".into()));
        }
        let root = self.append_checked(parent, source, true)?;
        let document = self
            .component_events
            .document
            .get_or_insert_with(|| Arc::new(()))
            .clone();
        self.component_events.mounts.insert(root, completed.into());
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            let node = &self.nodes[id];
            stack.extend(&node.children);
            if matches!(&node.kind, Kind::Button(action) if matches!(action.underlying(), Action::Ex2Emit { .. }))
            {
                self.component_events.sources.insert(id, root);
            }
        }
        Ok(ComponentInstance { document, root })
    }

    fn component_is_live(&self, instance: &ComponentInstance) -> bool {
        self.component_events
            .document
            .as_ref()
            .is_some_and(|document| Arc::ptr_eq(document, &instance.document))
            && self.component_events.mounts.contains_key(&instance.root)
    }

    pub(super) fn request_component_event(
        &mut self,
        source: NodeId,
    ) -> Result<MutationResult, Error> {
        self.begin_change();
        let root = *self
            .component_events
            .sources
            .get(&source)
            .ok_or_else(|| Error("ex2emit: source has no component owner".into()))?;
        if self.component_events.pending.is_some() {
            return Err(Error("ex2emit: event is busy".into()));
        }
        let output = self.component_events.mounts[&root].clone();
        let request = self
            .component_events
            .next_request
            .checked_add(1)
            .ok_or_else(|| Error("ex2emit: request identity exhausted".into()))?;
        let instance = ComponentInstance {
            document: self.component_events.document.as_ref().unwrap().clone(),
            root,
        };
        self.component_events.next_request = request;
        self.component_events.pending = Some(Pending {
            request: ComponentEventRequest {
                identity: ComponentEventIdentity {
                    instance,
                    source,
                    request,
                },
                event: ComponentEvent::ToggleCompleted,
                completed: self.state[&output]
                    .as_bool()
                    .expect("checked scalar mapping"),
            },
            output,
            changed: false,
            dispatched: false,
        });
        Ok(MutationResult::default())
    }

    /// Take once; retain the output conflict guard until host completion/cancel.
    pub fn take_component_event(&mut self) -> Option<ComponentEventRequest> {
        let pending = self.component_events.pending.as_mut()?;
        if pending.dispatched {
            return None;
        }
        pending.dispatched = true;
        Some(pending.request.clone())
    }

    /// Matching failures/conflicts consume the request. Mismatches cannot consume
    /// a newer request. The only effect is a checked write to the host-mapped bool.
    pub fn complete_component_event(
        &mut self,
        identity: &ComponentEventIdentity,
        result: Result<bool, String>,
    ) -> Result<MutationResult, Error> {
        let pending = self
            .component_events
            .pending
            .as_ref()
            .filter(|p| p.dispatched && &p.request.identity == identity)
            .ok_or_else(|| Error("ex2emit: stale or unknown completion".into()))?;
        let live = self.component_is_live(&identity.instance)
            && self.component_events.sources.get(&identity.source) == Some(&identity.instance.root)
            && self.is_interactive(identity.source);
        let conflict = pending.changed;
        let pending = self
            .component_events
            .pending
            .take()
            .expect("matched pending event");
        if !live || conflict {
            return Err(Error(
                "ex2emit: source or output changed; result discarded".into(),
            ));
        }
        let value = result.map_err(|_| Error("ex2emit: guest failed; state preserved".into()))?;
        self.write_state(&pending.output, Value::Bool(value))
    }

    /// Invalidate results; a future host worker must retain occupied capacity
    /// separately until cancelled execution actually ends.
    pub fn cancel_component_event(&mut self) {
        self.component_events.pending = None;
    }

    pub fn remove_component(&mut self, instance: &ComponentInstance) -> Result<(), Error> {
        if !self.component_is_live(instance) {
            return Err(Error("component: stale instance".into()));
        }
        self.remove_subtree(instance.root)
    }
}
