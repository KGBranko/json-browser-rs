//! Persistent runtime and exact subscriptions. No window or graphics dependencies.
use json_browser_protocol::{
    Action, Color, Document, Error, Expr, Layout, Node, Style, validate_action,
};
use serde_json::{Map, Number, Value};
use slotmap::{SlotMap, new_key_type};
use std::collections::{BTreeSet, HashMap};
mod calculation;
mod component;
mod controls;
mod pilot;
pub use component::{ComponentEventIdentity, ComponentEventRequest, ComponentInstance};
pub use pilot::{PilotCandidate, PilotMount, PilotSurface, PilotTicket, PilotWork};
mod request;
pub use request::{ApplicationRequest, MAX_REQUEST_BYTES};
mod collections;
mod removal_preview;
pub use removal_preview::{PreviewItem, RemovalPreview};
mod evaluation;
pub use calculation::{
    CalculationAuthority, CalculationIdentity, CalculationRequest, MAX_CALCULATION_RESULT_BYTES,
};
pub use collections::{Dependency, ItemContext};

new_key_type! { pub struct NodeId; pub struct BindingId; }

#[derive(Debug, Clone)]
pub enum Kind {
    Image(json_browser_protocol::Image),
    Container(Layout),
    Text,
    Paragraph(Vec<std::ops::Range<usize>>),
    Link(json_browser_protocol::LinkDestination),
    GroupLink(Layout, json_browser_protocol::LinkDestination),
    Button(Action),
    Input(Dependency),
    Number(Dependency),
    Textarea(Dependency),
    Checkbox(Dependency),
    Select {
        binding: Dependency,
        label: String,
        options: Vec<json_browser_protocol::SelectOption>,
    },
}
impl Kind {
    pub fn is_focusable(&self) -> bool {
        matches!(
            self,
            Self::Button(_)
                | Self::Link(_)
                | Self::GroupLink(..)
                | Self::Input(_)
                | Self::Number(_)
                | Self::Textarea(_)
                | Self::Checkbox(_)
                | Self::Select { .. }
        )
    }
    pub fn is_text_editable(&self) -> bool {
        matches!(self, Self::Input(_) | Self::Number(_) | Self::Textarea(_))
    }
    pub fn link_destination(&self) -> Option<&json_browser_protocol::LinkDestination> {
        match self {
            Self::Link(dest) | Self::GroupLink(_, dest) => Some(dest),
            _ => None,
        }
    }
    pub fn container_layout(&self) -> Option<&Layout> {
        match self {
            Self::Container(layout) | Self::GroupLink(layout, _) => Some(layout),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct RuntimeNode {
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub author_id: Option<String>,
    pub accessibility_label: Option<String>,
    pub heading_level: Option<u8>,
    pub kind: Kind,
    pub style: Style,
    pub text: Option<String>,
    pub value: Option<String>,
    pub text_binding: Option<BindingId>,
    pub visible: bool,
    pub enabled: bool,
    pub bindings: Vec<BindingId>,
    pub item: Option<ItemContext>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Property {
    Value,
    Text,
    Visible,
    Enabled,
    Color,
    Background,
}

#[derive(Debug)]
pub struct Binding {
    pub target: NodeId,
    pub property: Property,
    pub expression: Expr,
    pub dependencies: BTreeSet<Dependency>,
    pub cached_value: String,
    pub evaluation_count: u64,
}

#[derive(Debug, Default)]
pub struct Metrics {
    pub state_write_count: u64,
    pub binding_evaluation_count: u64,
    pub bindings_recomputed_for_last_change: Vec<BindingId>,
    pub nodes_created: u64,
    pub nodes_removed: u64,
    pub nodes_created_for_last_change: Vec<NodeId>,
    pub nodes_removed_for_last_change: Vec<NodeId>,
    pub nodes_with_changed_computed_properties: Vec<NodeId>,
}

/// Effects of this operation, independent of work queued by earlier mutations.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MutationResult {
    /// A document state value changed; structural edits alone leave this false.
    pub state_changed: bool,
    /// Computed properties or the live node tree changed and needs presentation work.
    pub view_changed: bool,
}

#[derive(Debug, Default)]
pub struct DirtyWork {
    pub text_measure: BTreeSet<NodeId>,
    pub layout: BTreeSet<NodeId>,
    pub paint: BTreeSet<NodeId>,
    pub hit_test: BTreeSet<NodeId>,
    pub structural: Vec<StructuralChange>,
    pub visibility: BTreeSet<NodeId>,
}

#[derive(Debug)]
pub enum StructuralChange {
    Reordered { parent: NodeId },
    Attached { parent: NodeId, node: NodeId },
    Removed { parent: NodeId, nodes: Vec<NodeId> },
}

pub struct FocusRequest {
    pub target: NodeId,
    /// Present only when a section link was activated, including links inside repeats.
    pub section_link: Option<NodeId>,
}

pub enum NavigationRequest {
    Button(String),
    Link(String),
}

struct Confirmation {
    message: String,
    then: Action,
    source: Option<NodeId>,
    removal: Option<RemovalPreview>,
}

pub struct Engine {
    pub title: String,
    pub section_link_warnings: Vec<String>,
    pub fonts: std::collections::BTreeMap<String, String>,
    pub default_font_family: Option<String>,
    root: NodeId,
    nodes: SlotMap<NodeId, RuntimeNode>,
    author_ids: HashMap<String, NodeId>,
    state: Map<String, Value>,
    bindings: SlotMap<BindingId, Binding>,
    dependency_index: HashMap<Dependency, BTreeSet<BindingId>>,
    metrics: Metrics,
    dirty: DirtyWork,
    changed_nodes: BTreeSet<NodeId>,
    schemas: HashMap<String, json_browser_protocol::Collection>,
    collection_indexes: HashMap<String, HashMap<String, usize>>,
    repeats: HashMap<NodeId, collections::Repeated>,
    scoped_ids: HashMap<(NodeId, String, String), NodeId>,
    next_item_key: u64,
    navigation_request: Option<NavigationRequest>,
    alert_message: Option<String>,
    clipboard_text: Option<String>,
    external_request: Option<String>,
    focus_request: Option<FocusRequest>,
    confirmation: Option<Confirmation>,
    calculation_authority: Option<CalculationAuthority>,
    pending_calculation: Option<calculation::PendingCalculation>,
    next_calculation_id: u64,
    pending_request: Option<request::PendingRequest>,
    next_request_id: u64,
    persistent_defaults: Map<String, Value>,
    scalar_defaults: Map<String, Value>,
    persistent_revision: u64,
    persistent_reset_requested: bool,
    component_events: component::Events,
    pilots: pilot::Mounts,
}

impl Engine {
    pub fn new(document: Document) -> Result<Self, Error> {
        Self::new_with_calculation(document, None)
    }

    /// Trusted host entry point for EX1 headless integration. This does not grant
    /// filesystem access or execute code; browser source/module preflight is separate.
    pub fn new_with_calculation_authority(
        document: Document,
        authority: CalculationAuthority,
    ) -> Result<Self, Error> {
        Self::new_with_calculation(document, Some(authority))
    }

    fn new_with_calculation(
        document: Document,
        authority: Option<CalculationAuthority>,
    ) -> Result<Self, Error> {
        document.validate()?;
        document.root.validate_component_events(false)?;
        document.root.validate_calculation_module(
            authority
                .as_ref()
                .map(|authority| authority.module.as_str()),
        )?;
        let mut engine = Self {
            scalar_defaults: document
                .state
                .iter()
                .filter(|(_, value)| !value.is_array())
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
            persistent_defaults: document
                .persist
                .iter()
                .map(|key| (key.clone(), document.state[key].clone()))
                .collect(),
            persistent_revision: 0,
            persistent_reset_requested: false,
            component_events: component::Events::default(),
            pilots: pilot::Mounts::default(),
            title: document.title,
            section_link_warnings: document.section_link_warnings,
            fonts: document.fonts,
            default_font_family: document.default_font_family,
            root: NodeId::default(),
            nodes: SlotMap::with_key(),
            author_ids: HashMap::new(),
            state: document.state,
            bindings: SlotMap::with_key(),
            dependency_index: HashMap::new(),
            metrics: Metrics::default(),
            dirty: DirtyWork::default(),
            changed_nodes: BTreeSet::new(),
            schemas: document.collections,
            collection_indexes: HashMap::new(),
            repeats: HashMap::new(),
            scoped_ids: HashMap::new(),
            next_item_key: 1,
            navigation_request: None,
            alert_message: None,
            clipboard_text: None,
            external_request: None,
            focus_request: None,
            confirmation: None,
            calculation_authority: authority,
            pending_calculation: None,
            next_calculation_id: 0,
            pending_request: None,
            next_request_id: 0,
        };
        engine.rebuild_indexes();
        engine.root = engine.instantiate(document.root, None);
        Ok(engine)
    }

    fn instantiate(&mut self, source: Node, parent: Option<NodeId>) -> NodeId {
        self.instantiate_scoped(source, parent, None)
    }
    fn instantiate_scoped(
        &mut self,
        source: Node,
        parent: Option<NodeId>,
        item: Option<ItemContext>,
    ) -> NodeId {
        let author_id = source.id().map(str::to_owned);
        let heading_level = source.heading_level();
        let accessibility_label = source.accessibility_label().map(str::to_owned);
        let style = source.style().clone();
        let mut properties = source.bindings().clone();
        let repeat = if let Node::Repeat {
            collection,
            template,
            ..
        } = &source
        {
            Some((collection.clone(), *template.clone()))
        } else {
            None
        };
        let control_value = match &source {
            Node::Checkbox { value, .. } | Node::Select { value, .. } => Some(value.clone()),
            _ => None,
        };
        let (kind, children, text) = match source {
            Node::Checkbox { label, value, .. } => (
                Kind::Checkbox(Self::control_dependency(&value, item.as_ref())),
                vec![],
                Some(Expr::String(label)),
            ),
            Node::Select {
                label,
                value,
                options,
                ..
            } => (
                Kind::Select {
                    binding: Self::control_dependency(&value, item.as_ref()),
                    label,
                    options,
                },
                vec![],
                None,
            ),
            Node::Image { image, .. } => (Kind::Image(image), vec![], None),
            Node::Repeat { layout, .. } => (Kind::Container(layout), vec![], None),
            Node::Container {
                destination: Some(dest),
                layout,
                children,
                ..
            } => (Kind::GroupLink(layout, dest), children, None),
            Node::Container {
                layout, children, ..
            } => (Kind::Container(layout), children, None),
            Node::Text { text, .. } => (Kind::Text, vec![], Some(text)),
            Node::Paragraph { runs, .. } => {
                let mut paragraph = String::new();
                let mut ranges = Vec::new();
                let mut links = Vec::new();
                for run in runs {
                    match run {
                        json_browser_protocol::ParagraphRun::Text(text) => {
                            paragraph.push_str(&text)
                        }
                        json_browser_protocol::ParagraphRun::Link { text, destination } => {
                            let start = paragraph.len();
                            paragraph.push_str(&text);
                            ranges.push(start..paragraph.len());
                            links.push(Node::Link {
                                id: None,
                                text: Expr::String(text),
                                destination,
                                style: Style::default(),
                                bindings: Default::default(),
                            });
                        }
                    }
                }
                (
                    Kind::Paragraph(ranges),
                    links,
                    Some(Expr::String(paragraph)),
                )
            }
            Node::Link {
                text, destination, ..
            } => (Kind::Link(destination), vec![], Some(text)),
            Node::Button { text, on_click, .. } => (Kind::Button(on_click), vec![], Some(text)),
            Node::Input { value, numeric, .. } => {
                let binding = Self::control_dependency(&value, item.as_ref());
                let kind = if numeric {
                    Kind::Number(binding)
                } else {
                    Kind::Input(binding)
                };
                (kind, vec![], Some(value))
            }
            Node::Textarea { value, .. } => (
                Kind::Textarea(Self::control_dependency(&value, item.as_ref())),
                vec![],
                Some(value),
            ),
        };
        let id = self.nodes.insert(RuntimeNode {
            parent,
            children: vec![],
            author_id: author_id.clone(),
            accessibility_label,
            heading_level,
            kind,
            style,
            text: None,
            value: None,
            text_binding: None,
            visible: true,
            enabled: true,
            bindings: vec![],
            item: item.clone(),
        });
        self.metrics.nodes_created += 1;
        self.metrics.nodes_created_for_last_change.push(id);
        if let Some(author_id) = author_id {
            if let Some(item) = &item {
                self.scoped_ids
                    .insert((item.repeat, item.key.clone(), author_id), id);
            } else {
                self.author_ids.insert(author_id, id);
            }
        }
        if let Some(expression) = text {
            if let Expr::String(literal) = expression {
                self.nodes[id].text = Some(literal);
            } else {
                self.nodes[id].text_binding =
                    Some(self.attach_binding(id, Property::Text, expression));
            }
            self.dirty.text_measure.insert(id);
        }
        if let Some(value) = control_value {
            self.attach_binding(id, Property::Value, value);
            if matches!(self.nodes[id].kind, Kind::Select { .. }) {
                self.dirty.text_measure.insert(id);
            }
        }
        self.dirty.layout.insert(id);
        self.dirty.paint.insert(id);
        self.dirty.hit_test.insert(id);
        let move_button = matches!(self.nodes[id].kind, Kind::Button(Action::MoveItem { .. }));
        if move_button {
            properties.enabled.get_or_insert(Expr::Bool(true));
        }
        for (property, expression) in [
            (Property::Visible, properties.visible),
            (Property::Enabled, properties.enabled),
            (Property::Color, properties.color),
            (Property::Background, properties.background),
        ] {
            if let Some(expression) = expression {
                if matches!(expression, Expr::Bool(_) | Expr::String(_))
                    && !(move_button && property == Property::Enabled)
                {
                    let (value, _) = self.evaluate(&expression, item.as_ref());
                    self.apply_value(id, property, &value);
                } else {
                    self.attach_binding(id, property, expression);
                }
            }
        }
        for child in children {
            let child_id = self.instantiate_scoped(child, Some(id), item.clone());
            self.nodes[id].children.push(child_id);
        }
        if let Some((collection, template)) = repeat {
            self.initialize_repeat(id, collection, template);
        }
        id
    }

    fn attach_binding(
        &mut self,
        target: NodeId,
        property: Property,
        expression: Expr,
    ) -> BindingId {
        let (cached_value, dependencies) = self.evaluate_property(target, property, &expression);
        self.metrics.binding_evaluation_count += 1;
        self.apply_value(target, property, &cached_value);
        let id = self.bindings.insert(Binding {
            target,
            property,
            expression,
            dependencies: dependencies.clone(),
            cached_value,
            evaluation_count: 1,
        });
        for key in dependencies {
            self.dependency_index.entry(key).or_default().insert(id);
        }
        self.nodes[target].bindings.push(id);
        id
    }

    fn apply_value(&mut self, target: NodeId, property: Property, value: &str) -> bool {
        let node = &mut self.nodes[target];
        match property {
            Property::Value => {
                if node.value.as_deref() == Some(value) {
                    return false;
                }
                node.value = Some(value.into());
                if let Kind::Select { label, options, .. } = &node.kind {
                    let option = options
                        .iter()
                        .find(|o| o.value == value)
                        .expect("validated select value");
                    node.text = Some(format!("{label}: {}", option.label));
                }
            }
            Property::Text => {
                if node.text.as_deref() == Some(value) {
                    return false;
                }
                node.text = Some(value.into());
            }
            Property::Visible | Property::Enabled => {
                let slot = if property == Property::Visible {
                    &mut node.visible
                } else {
                    &mut node.enabled
                };
                let next = value == "true"; // Protocol validates boolean results.
                if *slot == next {
                    return false;
                }
                *slot = next;
            }
            Property::Color | Property::Background => {
                let slot = if property == Property::Color {
                    &mut node.style.color
                } else {
                    &mut node.style.background
                };
                let next = Some(Color::parse(value).expect("validated conditional palette"));
                if *slot == next {
                    return false;
                }
                *slot = next;
            }
        }
        true
    }

    pub fn root(&self) -> NodeId {
        self.root
    }
    pub fn node(&self, id: NodeId) -> Option<&RuntimeNode> {
        self.nodes.get(id)
    }
    pub fn nodes(&self) -> impl Iterator<Item = (NodeId, &RuntimeNode)> {
        self.nodes.iter()
    }
    pub fn find(&self, author_id: &str) -> Option<NodeId> {
        self.author_ids.get(author_id).copied()
    }
    pub fn state(&self, key: &str) -> Option<&Value> {
        self.state.get(key)
    }
    pub fn state_values(&self) -> &Map<String, Value> {
        &self.state
    }
    pub fn persistent_defaults(&self) -> &Map<String, Value> {
        &self.persistent_defaults
    }
    pub fn persistent_revision(&self) -> u64 {
        self.persistent_revision
    }
    pub fn persistent_values(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.persistent_defaults
            .keys()
            .map(|key| (key.as_str(), &self.state[key]))
    }
    /// Exact allowlist and full preflight before saved values can mutate/allocate.
    pub fn validate_persistent_state(&self, values: &Map<String, Value>) -> Result<(), Error> {
        if values.len() != self.persistent_defaults.len()
            || values
                .keys()
                .any(|key| !self.persistent_defaults.contains_key(key))
        {
            return Err(Error(
                "saved state keys do not match the persist declaration".into(),
            ));
        }
        for (key, value) in values {
            self.validate_state_write(key, value)?;
        }
        Ok(())
    }
    pub fn restore_persistent_state(
        &mut self,
        mut values: Map<String, Value>,
    ) -> Result<MutationResult, Error> {
        // Bound copies of authored defaults across all rows before admitting the snapshot.
        let mut remaining = 2 * 1024 * 1024usize;
        for (key, saved) in &mut values {
            let (Some(schema), Some(rows)) = (self.schemas.get(key), saved.as_array_mut()) else {
                continue;
            };
            for field in &schema.restore_defaults {
                let default = &schema.fields[field];
                let cost = field.len() + default.as_str().map_or(0, str::len) + 32;
                for row in rows.iter_mut().filter_map(Value::as_object_mut) {
                    if !row.contains_key(field) {
                        remaining = remaining.checked_sub(cost).ok_or_else(|| {
                            Error("saved collection defaults exceed the restore limit".into())
                        })?;
                        row.insert(field.clone(), default.clone());
                    }
                }
            }
        }
        self.validate_persistent_state(&values)?;
        self.write_states(values)
    }
    pub fn take_persistent_reset_request(&mut self) -> bool {
        std::mem::take(&mut self.persistent_reset_requested)
    }
    pub fn binding(&self, id: BindingId) -> Option<&Binding> {
        self.bindings.get(id)
    }
    pub fn subscribers(&self, key: &str) -> BTreeSet<BindingId> {
        self.subscribers_for(&Dependency::State(key.into()))
    }
    pub fn subscribers_for(&self, key: &Dependency) -> BTreeSet<BindingId> {
        self.dependency_index.get(key).cloned().unwrap_or_default()
    }
    pub fn metrics(&self) -> &Metrics {
        &self.metrics
    }
    pub fn pending_work(&self) -> &DirtyWork {
        &self.dirty
    }
    pub fn is_visible(&self, id: NodeId) -> bool {
        let mut current = Some(id);
        while let Some(id) = current {
            let Some(node) = self.nodes.get(id) else {
                return false;
            };
            if !node.visible {
                return false;
            }
            current = node.parent;
        }
        true
    }
    pub fn is_interactive(&self, id: NodeId) -> bool {
        self.node(id)
            .is_some_and(|n| n.kind.is_focusable() && n.enabled)
            && self.is_visible(id)
    }
    // The protocol lowers each disclosure to a wrapper with two private children.
    fn disclosure_parts(&self, wrapper: NodeId) -> Option<(NodeId, NodeId)> {
        let [header, body] = *self.nodes.get(wrapper)?.children.as_slice() else {
            return None;
        };
        matches!(
            self.nodes[header].kind,
            Kind::Button(Action::ToggleDisclosure { .. })
        )
        .then_some((header, body))
    }

    fn disclosure_body(&self, header: NodeId) -> Option<NodeId> {
        let (summary, body) = self.disclosure_parts(self.nodes.get(header)?.parent?)?;
        (summary == header).then_some(body)
    }

    pub fn disclosure_expanded(&self, header: NodeId) -> Option<bool> {
        self.disclosure_body(header)
            .map(|body| self.nodes[body].visible)
    }
    pub fn is_focus_target(&self, id: NodeId) -> bool {
        self.node(id)
            .is_some_and(|n| n.enabled && (n.kind.is_focusable() || n.heading_level.is_some()))
            && self.is_visible(id)
    }
    pub fn take_dirty(&mut self) -> DirtyWork {
        std::mem::take(&mut self.dirty)
    }

    fn begin_change(&mut self) {
        self.changed_nodes.clear();
        self.metrics.bindings_recomputed_for_last_change.clear();
        self.metrics.nodes_with_changed_computed_properties.clear();
        self.metrics.nodes_created_for_last_change.clear();
        self.metrics.nodes_removed_for_last_change.clear();
    }

    fn dirty_ancestors(&mut self, target: NodeId) {
        let mut ancestor = Some(target);
        while let Some(node) = ancestor {
            self.dirty.layout.insert(node);
            ancestor = self.nodes[node].parent;
        }
    }
    fn within_group_link(&self, id: NodeId) -> bool {
        std::iter::successors(Some(id), |n| self.nodes.get(*n)?.parent).any(|n| {
            self.nodes
                .get(n)
                .is_some_and(|node| matches!(node.kind, Kind::GroupLink(..)))
        })
    }

    pub fn append_child(&mut self, parent: NodeId, source: Node) -> Result<NodeId, Error> {
        self.append_checked(parent, source, false)
    }

    fn append_checked(
        &mut self,
        parent: NodeId,
        source: Node,
        component: bool,
    ) -> Result<NodeId, Error> {
        self.begin_change();
        if self.pilot_owner(parent).is_some() {
            return Err(Error("component pilot: owned topology is immutable".into()));
        }
        source.validate_component_events(component)?;
        source.validate_persistence(&self.persistent_defaults.keys().cloned().collect())?;
        let parent = self
            .disclosure_parts(parent)
            .map_or(parent, |(_, body)| body);
        if !self
            .nodes
            .get(parent)
            .is_some_and(|n| matches!(n.kind, Kind::Container(_) | Kind::GroupLink(..)))
        {
            return Err(Error("append.parent: expected a live container".into()));
        }
        if self.nodes[parent].item.is_some() || self.repeats.contains_key(&parent) {
            return Err(Error(
                "append: repeated content is owned by its collection".into(),
            ));
        }
        // Inspect only the candidate subtree and look up its IDs in the live index.
        if self.within_group_link(parent) {
            source.validate_link_content("append.node")?;
        }
        // No mutations or allocations until the entire candidate passes preflight.
        source.validate_calculation_module(
            self.calculation_authority
                .as_ref()
                .map(|authority| authority.module.as_str()),
        )?;
        for id in source.validate_in(&json_browser_protocol::ValidationContext::new(
            &self.state,
            &self.schemas,
        ))? {
            if self.author_ids.contains_key(&id) {
                return Err(Error(format!(
                    "append.node.id: duplicate live author ID {id:?}"
                )));
            }
        }
        let node = self.instantiate(source, Some(parent));
        self.nodes[parent].children.push(node);
        self.dirty
            .structural
            .push(StructuralChange::Attached { parent, node });
        self.dirty_ancestors(parent);
        self.dirty.paint.insert(parent);
        self.dirty.hit_test.insert(parent);
        Ok(node)
    }

    pub fn remove_subtree(&mut self, target: NodeId) -> Result<(), Error> {
        self.begin_change();
        if self.pilot_owner(target).is_some_and(|root| root != target) {
            return Err(Error("component pilot: remove the owned root".into()));
        }
        let node = self
            .nodes
            .get(target)
            .ok_or_else(|| Error("remove.target: unknown runtime node".into()))?;
        let parent = node
            .parent
            .ok_or_else(|| Error("remove.target: cannot remove document root".into()))?;
        if self.disclosure_parts(parent).is_some() {
            return Err(Error(
                "remove.target: remove the enclosing disclosure".into(),
            ));
        }
        if matches!(self.nodes[parent].kind, Kind::Paragraph(_)) {
            return Err(Error(
                "remove.target: remove the enclosing paragraph".into(),
            ));
        }
        if node.item.is_some() {
            return Err(Error("remove: use removeitem for repeated content".into()));
        }
        self.nodes[parent].children.retain(|id| *id != target);
        let mut removed = vec![];
        self.delete_nodes(target, &mut removed);
        self.metrics.nodes_removed_for_last_change = removed.clone();
        self.dirty.structural.push(StructuralChange::Removed {
            parent,
            nodes: removed,
        });
        self.dirty_ancestors(parent);
        self.dirty.paint.insert(parent);
        self.dirty.hit_test.insert(parent);
        Ok(())
    }

    fn delete_nodes(&mut self, id: NodeId, removed: &mut Vec<NodeId>) {
        if self
            .confirmation
            .as_ref()
            .is_some_and(|c| c.source == Some(id))
        {
            self.confirmation = None;
        }
        self.pilots.remove(id);
        self.component_events.remove_node(id);
        let node = self.nodes.remove(id).expect("validated subtree node");
        for child in node.children {
            self.delete_nodes(child, removed);
        }
        self.repeats.remove(&id);
        if let Some(author_id) = node.author_id {
            if let Some(item) = node.item {
                self.scoped_ids.remove(&(item.repeat, item.key, author_id));
            } else {
                self.author_ids.remove(&author_id);
            }
        }
        for binding_id in node.bindings {
            let binding = self.bindings.remove(binding_id).expect("live node binding");
            for key in binding.dependencies {
                if let Some(edges) = self.dependency_index.get_mut(&key) {
                    edges.remove(&binding_id);
                    if edges.is_empty() {
                        self.dependency_index.remove(&key);
                    }
                }
            }
        }
        self.dirty.text_measure.remove(&id);
        self.dirty.layout.remove(&id);
        self.dirty.paint.remove(&id);
        self.dirty.hit_test.remove(&id);
        self.dirty.visibility.remove(&id);
        self.metrics.nodes_removed += 1;
        removed.push(id); // Children precede parents for presentation cleanup.
    }

    /// Explicit host writes share atomic validation and exact subscriber notification.
    pub fn write_state(&mut self, key: &str, value: Value) -> Result<MutationResult, Error> {
        self.write_states([(key.to_owned(), value)].into_iter().collect())
    }

    fn validate_state_write(&self, key: &str, value: &Value) -> Result<(), Error> {
        self.pilots.validate(key, value)?;
        if let Some(schema) = self.schemas.get(key) {
            schema.validate(value, &format!("state.{key}"))?;
            for repeat in self.repeats.values().filter(|r| r.collection == key) {
                repeat
                    .template
                    .validate_control_items(value.as_array().unwrap())?;
            }
            return Ok(());
        }
        let old = self
            .state
            .get(key)
            .ok_or_else(|| Error(format!("state.{key}: unknown key")))?;
        if !json_browser_protocol::same_scalar_type(old, value) {
            return Err(Error(format!(
                "state.{key}: writes must preserve the scalar type"
            )));
        }
        self.validate_control_dependency(&Dependency::State(key.into()), value)?;
        for repeat in self.repeats.values() {
            repeat.template.validate_control_state(key, value)?;
        }
        Ok(())
    }

    fn reevaluate(&mut self, id: BindingId) {
        let binding = &self.bindings[id];
        let (value, reads) =
            self.evaluate_property(binding.target, binding.property, &binding.expression);
        // Replace subscriptions using actual reads, including removal of obsolete edges.
        for key in binding.dependencies.difference(&reads) {
            if let Some(edges) = self.dependency_index.get_mut(key) {
                edges.remove(&id);
                if edges.is_empty() {
                    self.dependency_index.remove(key);
                }
            }
        }
        for key in reads.difference(&binding.dependencies) {
            self.dependency_index
                .entry(key.clone())
                .or_default()
                .insert(id);
        }
        let binding = &mut self.bindings[id];
        binding.dependencies = reads;
        binding.evaluation_count += 1;
        self.metrics.binding_evaluation_count += 1;
        self.metrics.bindings_recomputed_for_last_change.push(id);
        if binding.cached_value == value {
            return;
        }
        binding.cached_value = value.clone();
        let target = binding.target;
        let property = binding.property;
        if !self.apply_value(target, property, &value) {
            return;
        }
        self.mark_property_changed(target, property);
    }

    fn mark_property_changed(&mut self, target: NodeId, property: Property) {
        if self.changed_nodes.insert(target) {
            self.metrics
                .nodes_with_changed_computed_properties
                .push(target);
        }
        self.dirty.paint.insert(target);
        match property {
            Property::Value if !matches!(self.nodes[target].kind, Kind::Select { .. }) => {}
            Property::Text | Property::Value => {
                self.dirty.text_measure.insert(target);
                self.dirty.hit_test.insert(target);
                self.dirty_ancestors(target);
            }
            Property::Visible => {
                self.dirty.visibility.insert(target);
                self.dirty.hit_test.insert(target);
                self.dirty_ancestors(target);
            }
            Property::Enabled => {
                self.dirty.hit_test.insert(target);
            }
            Property::Color | Property::Background => {}
        }
    }

    /// Two-way text input uses the same state write/subscriber path as host updates.
    pub fn edit_text(&mut self, id: NodeId, value: String) -> Result<MutationResult, Error> {
        let (key, value) = match self.nodes.get(id).map(|node| &node.kind) {
            Some(Kind::Input(key) | Kind::Textarea(key)) => (key, Value::String(value)),
            Some(Kind::Number(key)) => {
                let number = value
                    .parse::<u64>()
                    .ok()
                    .filter(|_| !value.starts_with('+'))
                    .ok_or_else(|| Error("number: expected digits within the u64 range".into()))?;
                (key, Value::from(number))
            }
            _ => return Err(Error("input: expected a live input node".into())),
        };
        if !self.is_interactive(id) {
            return Err(Error("input: target is hidden or disabled".into()));
        }
        self.write_control(key.clone(), value)
    }

    /// Execute a button action, or return no changes for a live non-button node.
    pub fn click(&mut self, id: NodeId) -> Result<MutationResult, Error> {
        let node = self
            .nodes
            .get(id)
            .ok_or_else(|| Error("click: unknown runtime node".into()))?;
        if matches!(node.kind, Kind::Checkbox(_)) {
            return self.toggle_checkbox(id);
        }
        if let Some(destination) = node.kind.link_destination() {
            if self.is_interactive(id) {
                match destination {
                    json_browser_protocol::LinkDestination::Document(href) => {
                        self.navigation_request = Some(NavigationRequest::Link(href.clone()));
                    }
                    json_browser_protocol::LinkDestination::External(value) => {
                        self.external_request = Some(value.clone());
                    }
                    json_browser_protocol::LinkDestination::Section(target) => {
                        self.focus_request = self
                            .resolve_target(node.item.as_ref(), target)
                            .filter(|id| {
                                self.node(*id).is_some_and(|n| n.heading_level.is_some())
                                    && self.is_focus_target(*id)
                            })
                            .map(|target| FocusRequest {
                                target,
                                section_link: Some(id),
                            });
                    }
                }
            }
            return Ok(MutationResult::default());
        }
        let Kind::Button(action) = &node.kind else {
            return Ok(MutationResult::default());
        };
        if !self.is_interactive(id) {
            return Ok(MutationResult::default());
        }
        self.execute_scoped(action.clone(), Some(id))
    }
    pub fn execute(&mut self, action: Action) -> Result<MutationResult, Error> {
        self.execute_scoped(action, None)
    }
    /// The host consumes navigation after activation; the engine does no file I/O.
    pub fn take_navigation_request(&mut self) -> Option<String> {
        self.take_navigation().map(|request| match request {
            NavigationRequest::Button(path) | NavigationRequest::Link(path) => path,
        })
    }
    pub fn take_navigation(&mut self) -> Option<NavigationRequest> {
        self.navigation_request.take()
    }
    pub fn take_alert_message(&mut self) -> Option<String> {
        self.alert_message.take()
    }
    pub fn take_external_request(&mut self) -> Option<String> {
        self.external_request.take()
    }
    pub fn take_clipboard_text(&mut self) -> Option<String> {
        self.clipboard_text.take()
    }
    fn resolve_target(&self, item: Option<&ItemContext>, target: &str) -> Option<NodeId> {
        item.and_then(|row| self.find_repeated(row.repeat, &row.key, target))
            .or_else(|| self.find(target))
    }
    pub fn take_focus_request(&mut self) -> Option<NodeId> {
        self.take_focus().map(|request| request.target)
    }
    pub fn take_focus(&mut self) -> Option<FocusRequest> {
        self.focus_request.take().filter(|request| {
            self.is_focus_target(request.target)
                && request
                    .section_link
                    .is_none_or(|id| self.is_interactive(id))
        })
    }
    pub fn confirmation_message(&self) -> Option<&str> {
        self.confirmation.as_ref().map(|c| c.message.as_str())
    }
    pub fn removal_preview(&self) -> Option<&RemovalPreview> {
        self.confirmation.as_ref()?.removal.as_ref()
    }
    /// Consume the current modal decision exactly once, in the original button's scope.
    pub fn finish_confirmation(&mut self, accepted: bool) -> Result<MutationResult, Error> {
        let Some(pending) = self.confirmation.take() else {
            return Ok(MutationResult::default());
        };
        if !accepted || pending.source.is_some_and(|id| !self.is_interactive(id)) {
            return Ok(MutationResult::default());
        }
        if let Some(preview) = pending.removal {
            let item = pending.source.and_then(|id| self.nodes[id].item.as_ref());
            if self
                .preview_removal(&pending.then, Some(&preview.label_field), item)
                .as_ref()
                != Some(&preview)
            {
                return Err(Error("The list changed. Review the removal again.".into()));
            }
        }
        self.execute_scoped(pending.then, pending.source)
    }
    fn execute_scoped(
        &mut self,
        action: Action,
        source: Option<NodeId>,
    ) -> Result<MutationResult, Error> {
        self.begin_change();
        let item = source.and_then(|id| self.nodes[id].item.clone());
        let mut context = json_browser_protocol::ValidationContext::new(&self.state, &self.schemas);
        context.item = item.as_ref().map(|item| &self.schemas[&item.collection]);
        match action {
            Action::ToggleDisclosure { summary } => {
                let header = source.ok_or_else(|| Error("disclosure: missing summary".into()))?;
                let body = self
                    .disclosure_body(header)
                    .ok_or_else(|| Error("disclosure: missing body".into()))?;
                let open = !self.nodes[body].visible;
                self.nodes[body].visible = open;
                self.nodes[header].text =
                    Some(json_browser_protocol::disclosure_text(&summary, open));
                self.mark_property_changed(body, Property::Visible);
                self.mark_property_changed(header, Property::Text);
                Ok(MutationResult {
                    state_changed: false,
                    view_changed: true,
                })
            }
            Action::CopyText { ref text } => {
                validate_action(&action, "copytext", &context)?;
                self.clipboard_text = Some(self.evaluate(text, item.as_ref()).0);
                Ok(MutationResult::default())
            }
            Action::Focus { target } => {
                let id = self
                    .resolve_target(item.as_ref(), &target)
                    .ok_or_else(|| Error(format!("focus.target: unknown author ID {target:?}")))?;
                let id = self.disclosure_parts(id).map_or(id, |(header, _)| header);
                if self.is_focus_target(id) {
                    self.focus_request = Some(FocusRequest {
                        target: id,
                        section_link: None,
                    });
                }
                Ok(MutationResult::default())
            }
            Action::SetMany { ref values } => {
                validate_action(&action, "setmany", &context)?;
                let next = values
                    .iter()
                    .map(|(key, value)| (key.clone(), self.evaluate_value(value, item.as_ref()).0))
                    .collect();
                self.write_states(next)
            }
            Action::AddItem {
                ref path,
                ref value,
            } => {
                validate_action(&action, "additem", &context)?;
                let row = item.unwrap();
                let current = self
                    .item_value(&row.collection, &row.key, path)
                    .unwrap()
                    .as_number()
                    .unwrap();
                let next = add(current, value)
                    .ok_or_else(|| Error(format!("additem.{path}: numeric overflow")))?;
                self.write_item(&row.collection, &row.key, path, Value::Number(next))
            }
            Action::ResetItem { ref path } => {
                validate_action(&action, "resetitem", &context)?;
                let row = item.unwrap();
                let default = self.schemas[&row.collection].fields[path].clone();
                self.write_item(&row.collection, &row.key, path, default)
            }
            Action::MoveItem { direction } => {
                let row = item.ok_or_else(|| Error("moveitem: requires a repeat item".into()))?;
                let index = self.collection_indexes[&row.collection][&row.key];
                self.move_item(&row.collection, index, direction)
            }
            Action::DuplicateItem {} => {
                let row =
                    item.ok_or_else(|| Error("duplicateitem: requires a repeat item".into()))?;
                let index = self.collection_indexes[&row.collection][&row.key];
                let mut fields = self.state[&row.collection][index]
                    .as_object()
                    .unwrap()
                    .clone();
                fields.remove(&self.schemas[&row.collection].key);
                self.insert_item(&row.collection, fields)
            }
            Action::SortItems {
                ref collection,
                ref field,
                ref order,
            } => {
                validate_action(&action, "sortitems", &context)?;
                self.sort_items(collection, field, order)
            }
            Action::SetAll {
                ref collection,
                ref field,
                ref value,
            }
            | Action::RemoveBy {
                ref collection,
                ref field,
                ref value,
            } => {
                validate_action(&action, "collection action", &context)?;
                let value = self.evaluate_value(value, item.as_ref()).0;
                let mut rows = self.state[collection].as_array().unwrap().clone();
                if matches!(action, Action::RemoveBy { .. }) {
                    let matches = removal_preview::matching_field(field, &value);
                    rows.retain(|row| !matches(row));
                } else {
                    for row in &mut rows {
                        row[field] = value.clone();
                    }
                }
                self.replace_collection(collection, Value::Array(rows))
            }
            Action::Confirm {
                message,
                preview_label,
                then,
            } => {
                if self.confirmation.is_some() {
                    return Err(Error("confirm: already awaiting a decision".into()));
                }
                json_browser_protocol::validate_confirmation(
                    &message,
                    preview_label.as_deref(),
                    &then,
                    "confirm",
                    &context,
                )?;
                let removal = self.preview_removal(&then, preview_label.as_deref(), item.as_ref());
                let message = self.evaluate(&message, item.as_ref()).0;
                self.confirmation = Some(Confirmation {
                    message,
                    then: *then,
                    source,
                    removal,
                });
                Ok(MutationResult::default())
            }
            Action::Alert { message } => {
                json_browser_protocol::validate_expr(&message, "alert.message", &context)?;
                self.alert_message = Some(self.evaluate(&message, item.as_ref()).0);
                Ok(MutationResult::default())
            }
            Action::PilotEmit if let Some(id) = source => self.pilot_activate(id),
            Action::Ex2Emit { .. } if let Some(id) = source => self.request_component_event(id),
            Action::PilotEmit => Err(Error(
                "component pilot: activation requires an owned source".into(),
            )),
            Action::Ex2Emit { .. } => Err(Error(
                "ex2emit: activation requires an owned source node".into(),
            )),
            Action::ResetPersisted => {
                if self.persistent_defaults.is_empty() {
                    return Err(Error("resetpersisted: persistence is not declared".into()));
                }
                if self.pending_request.is_some()
                    || self.pending_calculation.is_some()
                    || self.component_events.is_pending()
                    || self.pilots.pending()
                {
                    return Err(Error(
                        "resetpersisted: wait for active requests/calculations/events to finish"
                            .into(),
                    ));
                }
                self.persistent_reset_requested = true;
                Ok(MutationResult::default())
            }
            Action::Request(request) => {
                if self.persistent_defaults.contains_key(&request.loading)
                    || self.persistent_defaults.contains_key(&request.error)
                {
                    return Err(Error(
                        "persist: request loading/error keys cannot be persisted".into(),
                    ));
                }
                request.validate(&context, "request")?;
                self.request_application(*request)
            }
            Action::Ex1Calculate {
                module,
                inputs,
                output,
            } => {
                json_browser_protocol::validate_calculation(
                    &module,
                    &inputs,
                    &output,
                    &context,
                    "ex1calculate",
                )?;
                self.request_calculation(module, inputs, output)?;
                Ok(MutationResult::default())
            }
            Action::Navigate { path } => {
                json_browser_protocol::validate_navigation_path(&path)?;
                self.navigation_request = Some(NavigationRequest::Button(path));
                Ok(MutationResult::default())
            }
            Action::Insert {
                ref collection,
                ref value,
                ref reset_state,
            } => {
                validate_action(&action, "insert", &context)?;
                let fields = value
                    .iter()
                    .map(|(field, expr)| {
                        (field.clone(), self.evaluate_value(expr, item.as_ref()).0)
                    })
                    .collect();
                self.insert_item_with_reset(collection, fields, reset_state)
            }
            Action::SetItem { path, value } => {
                json_browser_protocol::validate_item_write(
                    Some(&value),
                    &path,
                    &context,
                    "setitem",
                )?;
                let next = self.evaluate_value(&value, item.as_ref()).0;
                let item = item.unwrap();
                self.write_item(&item.collection, &item.key, &path, next)
            }
            Action::ToggleItem { path } => {
                json_browser_protocol::validate_item_write(None, &path, &context, "toggleitem")?;
                let item = item.unwrap();
                let next = !self
                    .item_value(&item.collection, &item.key, &path)
                    .unwrap()
                    .as_bool()
                    .unwrap();
                self.write_item(&item.collection, &item.key, &path, Value::Bool(next))
            }
            Action::RemoveItem => {
                let item =
                    item.ok_or_else(|| Error("removeitem: requires a repeat item".into()))?;
                self.remove_item(&item.collection, &item.key)
            }
            Action::Set { path, value } => {
                value.validate_write_in(&path, &context)?;
                let (next, _) = self.evaluate_value(&value, item.as_ref());
                self.write_state(&path, next)
            }
            Action::Toggle { path } => {
                let current = self
                    .state
                    .get(&path)
                    .and_then(Value::as_bool)
                    .ok_or_else(|| Error(format!("state.{path}: toggle requires a boolean key")))?;
                self.write_state(&path, Value::Bool(!current))
            }
            Action::Add { path, value } => {
                let current = self
                    .state
                    .get(&path)
                    .and_then(Value::as_number)
                    .ok_or_else(|| Error(format!("state.{path}: add requires a numeric key")))?;
                let next = add(current, &value)
                    .ok_or_else(|| Error(format!("state.{path}: numeric overflow in add")))?;
                self.write_state(&path, Value::Number(next))
            }
            Action::Append { parent, node } => {
                let parent = self
                    .find(&parent)
                    .ok_or_else(|| Error(format!("append.parent: unknown author ID {parent:?}")))?;
                self.append_child(parent, *node)?;
                Ok(MutationResult {
                    state_changed: false,
                    view_changed: true,
                })
            }
            Action::Remove { target } => {
                let target = self
                    .find(&target)
                    .ok_or_else(|| Error(format!("remove.target: unknown author ID {target:?}")))?;
                self.remove_subtree(target)?;
                Ok(MutationResult {
                    state_changed: false,
                    view_changed: true,
                })
            }
        }
    }
}

fn add(left: &Number, right: &Number) -> Option<Number> {
    if !left.is_f64() && !right.is_f64() {
        let integer = |n: &Number| {
            n.as_i64()
                .map(i128::from)
                .or_else(|| n.as_u64().map(i128::from))
        };
        let sum = integer(left)? + integer(right)?;
        i64::try_from(sum)
            .map(Number::from)
            .ok()
            .or_else(|| u64::try_from(sum).map(Number::from).ok())
    } else {
        Number::from_f64(left.as_f64()? + right.as_f64()?)
    }
}

fn scalar_text(value: Value) -> String {
    if let Value::String(text) = value {
        text
    } else {
        value.to_string()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    const DEMO: &str = include_str!("../../../examples/hello.json");
    fn demo() -> Engine {
        Engine::new(json_browser_protocol::parse(DEMO, "hello.json").unwrap()).unwrap()
    }
    fn text<'a>(engine: &'a Engine, id: &str) -> &'a str {
        engine
            .node(engine.find(id).unwrap())
            .unwrap()
            .text
            .as_deref()
            .unwrap()
    }

    #[test]
    fn initial_value_reads_and_links() {
        let engine = demo();
        assert_eq!(text(&engine, "counter-label"), "Count: 0");
        let node = engine.node(engine.find("counter-label").unwrap()).unwrap();
        assert_eq!(node.parent, Some(engine.root()));
        assert_eq!(engine.node(engine.root()).unwrap().children.len(), 5);
        let binding = engine.binding(node.text_binding.unwrap()).unwrap();
        assert_eq!(binding.dependencies, BTreeSet::from(["count".into()]));
        assert_eq!(engine.subscribers("count").len(), 1);
        assert_eq!(engine.metrics().binding_evaluation_count, 1);
        assert_eq!(engine.metrics().nodes_created, 6);
    }
    #[test]
    fn click_updates_only_subscriber_and_preserves_every_node() {
        let mut engine = demo();
        engine.take_dirty();
        let before: Vec<_> = engine
            .nodes()
            .map(|(id, n)| (id, n.text.clone(), n.text.as_ref().map(|t| t.as_ptr())))
            .collect();
        let counter = engine.find("counter-label").unwrap();
        let binding = engine.node(counter).unwrap().text_binding.unwrap();
        assert_eq!(
            engine
                .click(engine.find("increment-button").unwrap())
                .unwrap(),
            MutationResult {
                state_changed: true,
                view_changed: true
            }
        );
        assert_eq!(text(&engine, "counter-label"), "Count: 1");
        assert_eq!(
            engine.metrics().bindings_recomputed_for_last_change,
            [binding]
        );
        assert_eq!(
            engine.metrics().nodes_with_changed_computed_properties,
            [counter]
        );
        for (id, cached, pointer) in before {
            let node = engine.node(id).expect("all runtime IDs survive");
            if id != counter {
                assert_eq!(node.text, cached);
                assert_eq!(
                    node.text.as_ref().map(|t| t.as_ptr()),
                    pointer,
                    "untouched cached allocation"
                );
            }
        }
        let dirty = engine.take_dirty();
        assert_eq!(dirty.text_measure, BTreeSet::from([counter]));
        assert_eq!(dirty.paint, BTreeSet::from([counter]));
        assert_eq!(dirty.layout, BTreeSet::from([counter, engine.root()]));
        assert_eq!(engine.metrics().nodes_created, 6);
        assert_eq!(engine.metrics().nodes_removed, 0);
    }
    #[test]
    fn same_value_write_is_noop() {
        let mut engine = demo();
        engine.take_dirty();
        assert_eq!(
            engine.write_state("count", json!(0)).unwrap(),
            MutationResult::default()
        );
        assert_eq!(engine.metrics().binding_evaluation_count, 1);
        assert_eq!(engine.metrics().state_write_count, 0);
        assert!(
            engine
                .metrics()
                .bindings_recomputed_for_last_change
                .is_empty()
        );
        assert!(engine.take_dirty().layout.is_empty());
    }
    #[test]
    fn multiple_subscribers_and_unrelated_constant_binding() {
        let mut doc: Value = serde_json::from_str(DEMO).unwrap();
        doc["state"]["other"] = json!("unchanged");
        doc["root"]["children"].as_array_mut().unwrap().extend([
            json!({"id":"second", "type":"text", "text":["concat", {"state":"count"}, {"state":"count"}]}),
            json!({"id":"constant", "type":"text", "text":["concat", "fixed", true, 5]}),
            json!({"id":"other", "type":"text", "text":{"state":"other"}}),
        ]);
        let mut engine =
            Engine::new(json_browser_protocol::parse(&doc.to_string(), "test.json").unwrap())
                .unwrap();
        let constant = engine
            .node(engine.find("constant").unwrap())
            .unwrap()
            .text_binding
            .unwrap();
        let other = engine
            .node(engine.find("other").unwrap())
            .unwrap()
            .text_binding
            .unwrap();
        assert!(engine.binding(constant).unwrap().dependencies.is_empty());
        engine.write_state("count", json!(1)).unwrap();
        assert_eq!(text(&engine, "second"), "11");
        assert_eq!(
            engine.metrics().bindings_recomputed_for_last_change.len(),
            2
        );
        assert_eq!(engine.binding(constant).unwrap().evaluation_count, 1);
        assert_eq!(engine.binding(other).unwrap().evaluation_count, 1);
        assert_eq!(text(&engine, "constant"), "fixedtrue5");
    }
    #[test]
    fn changed_state_same_computed_text_does_not_dirty() {
        let json = r#"{"version":1,"title":"test","state":{"a":"a","b":"bc"},"root":{"type":"text","text":["concat",{"state":"a"},{"state":"b"}]}}"#;
        let mut engine =
            Engine::new(json_browser_protocol::parse(json, "test.json").unwrap()).unwrap();
        engine.take_dirty();
        // Test evaluator cache equality independently of state equality.
        engine.state.insert("a".into(), json!("ab"));
        engine.state.insert("b".into(), json!("c"));
        let id = engine.node(engine.root()).unwrap().text_binding.unwrap();
        engine.reevaluate(id);
        assert_eq!(engine.binding(id).unwrap().cached_value, "abc");
        assert_eq!(engine.metrics().binding_evaluation_count, 2);
        assert!(engine.take_dirty().text_measure.is_empty());
    }
    #[test]
    fn errors_are_atomic_and_integer_add_is_exact() {
        let mut engine = demo();
        assert!(engine.write_state("count", json!("bad")).is_err());
        assert!(engine.write_state("absent", json!(1)).is_err());
        assert_eq!(engine.state("count"), Some(&json!(0)));
        engine.write_state("count", json!(u64::MAX)).unwrap();
        assert!(
            engine
                .click(engine.find("increment-button").unwrap())
                .is_err()
        );
        assert_eq!(engine.state("count"), Some(&json!(u64::MAX)));
        assert_eq!(
            add(&Number::from(9_007_199_254_740_992_u64), &Number::from(1)),
            Some(Number::from(9_007_199_254_740_993_u64))
        );
    }

    #[test]
    fn mutation_results_distinguish_state_changes_from_pending_view_work() {
        let mut doc: Value = serde_json::from_str(DEMO).unwrap();
        doc["state"]["unused"] = json!(0);
        let mut engine =
            Engine::new(json_browser_protocol::parse(&doc.to_string(), "results.json").unwrap())
                .unwrap();
        engine.take_dirty();
        let visible = engine.write_state("count", json!(1)).unwrap();
        assert_eq!(
            visible,
            MutationResult {
                state_changed: true,
                view_changed: true
            }
        );
        // Results describe this operation even when a preceding write awaits presentation.
        let state_only = engine
            .execute(Action::Add {
                path: "unused".into(),
                value: Number::from(1),
            })
            .unwrap();
        assert_eq!(
            state_only,
            MutationResult {
                state_changed: true,
                view_changed: false
            }
        );
        assert_eq!(engine.state("unused"), Some(&json!(1)));
        assert_eq!(
            engine.write_state("count", json!(1)).unwrap(),
            MutationResult::default()
        );
        assert_eq!(
            engine.click(engine.root()).unwrap(),
            MutationResult::default()
        );
        assert!(
            !engine.take_dirty().text_measure.is_empty(),
            "later no-ops must not discard queued work"
        );
        assert!(engine.take_dirty().layout.is_empty());
        assert_eq!(engine.metrics().state_write_count, 2);
        assert_eq!(engine.metrics().binding_evaluation_count, 2);
    }
}
