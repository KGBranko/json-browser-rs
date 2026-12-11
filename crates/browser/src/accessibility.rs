//! Native semantics over persistent runtime nodes; never evaluates document expressions.
use crate::{
    App, AppEvent,
    view::{BUTTON_PADDING, View},
};
use accesskit::{
    Action, ActionData, ActionRequest, Node, NodeId, Rect, Role, TextPosition, TextSelection,
    TreeId, TreeInfo, TreeUpdate,
};
use json_browser_engine::{Engine, Kind, NodeId as RuntimeId};
use parley::Affinity;
use std::collections::{BTreeMap, HashMap, HashSet};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};

const ROOT: NodeId = NodeId(1);
const BAR: NodeId = NodeId(2);
const DOCUMENT: NodeId = NodeId(3);
const SCROLLBAR: NodeId = NodeId(4);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Control,
    Line(usize),
    Prose(usize),
    Option(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Target {
    pub bar: bool,
    pub generation: u64,
    pub runtime: RuntimeId,
    pub part: Part,
}
pub struct Sources<'a> {
    pub bar: (&'a Engine, &'a View),
    pub document: (&'a Engine, &'a View),
    pub generation: u64,
    pub bar_focus: bool,
    pub scale: f64,
}
impl Sources<'_> {
    fn layer(&self, bar: bool) -> (&Engine, &View) {
        if bar { self.bar } else { self.document }
    }
}

pub struct Tree {
    next: u64,
    pub ids: HashMap<Target, NodeId>,
    pub nodes: BTreeMap<NodeId, Node>,
    live: HashSet<Target>,
}
impl Default for Tree {
    fn default() -> Self {
        Self {
            next: 5,
            ids: HashMap::new(),
            nodes: BTreeMap::new(),
            live: HashSet::new(),
        }
    }
}
impl Tree {
    fn id(&mut self, target: Target) -> NodeId {
        self.live.insert(target);
        *self.ids.entry(target).or_insert_with(|| {
            let id = NodeId(self.next);
            self.next += 1;
            id
        })
    }
    pub fn target(&self, id: NodeId) -> Option<Target> {
        self.ids
            .iter()
            .find_map(|(target, mapped)| (*mapped == id).then_some(*target))
    }
    pub fn reset(&mut self) {
        self.nodes.clear();
    }
    pub fn update(&mut self, sources: Sources<'_>) -> TreeUpdate {
        self.live.clear();
        let mut nodes = BTreeMap::new();
        let mut root = Node::new(Role::Window);
        root.set_label(&sources.document.0.title);
        root.set_children([BAR, DOCUMENT]);
        nodes.insert(ROOT, root);
        let mut focus = ROOT;
        for bar in [true, false] {
            let (engine, view) = sources.layer(bar);
            let scale = sources.scale * view.zoom();
            let generation = if bar { 0 } else { sources.generation };
            let mut layer = Node::new(if bar { Role::Group } else { Role::ScrollView });
            layer.set_label(if bar {
                "Browser controls"
            } else {
                &engine.title
            });
            layer.set_clips_children();
            layer.set_bounds(rect(view.outer_rect(), scale));
            if !bar {
                layer.set_scroll_y(view.scroll_y() * scale);
                layer.set_scroll_y_min(0.0);
                layer.set_scroll_y_max(view.max_scroll_y() * scale);
                layer.add_action(Action::ScrollUp);
                layer.add_action(Action::ScrollDown);
            }
            let target = Target {
                bar,
                generation,
                runtime: engine.root(),
                part: Part::Control,
            };
            let mut children = Vec::new();
            if let Some(id) = self.add_node(&sources, target, &mut nodes) {
                children.push(id);
            }
            if !bar && let Some((track, _)) = view.scrollbar_geometry() {
                let mut scrollbar = Node::new(Role::ScrollBar);
                scrollbar.set_label("Document scroll");
                scrollbar.set_orientation(accesskit::Orientation::Vertical);
                scrollbar.set_bounds(rect(track, scale));
                scrollbar.set_min_numeric_value(0.0);
                scrollbar.set_max_numeric_value(view.max_scroll_y() * scale);
                scrollbar.set_numeric_value(view.scroll_y() * scale);
                scrollbar.set_numeric_value_step(crate::SCROLL_LINE_PIXELS * scale);
                scrollbar.set_numeric_value_jump(view.page_step() * scale);
                scrollbar.set_controls([DOCUMENT]);
                scrollbar.add_action(Action::SetValue);
                scrollbar.add_action(Action::Increment);
                scrollbar.add_action(Action::Decrement);
                children.push(SCROLLBAR);
                nodes.insert(SCROLLBAR, scrollbar);
            }
            layer.set_children(children);
            nodes.insert(if bar { BAR } else { DOCUMENT }, layer);
            if bar == sources.bar_focus
                && let Some(runtime) = view.input.focused
            {
                let target = Target { runtime, ..target };
                if let Some(id) = self.ids.get(&target).filter(|id| nodes.contains_key(id)) {
                    focus = *id;
                }
                if let Some(popup) = &view.select_popup {
                    let option = Target {
                        runtime: popup.id,
                        part: Part::Option(popup.active),
                        ..target
                    };
                    if let Some(id) = self.ids.get(&option) {
                        focus = *id;
                    }
                }
            }
        }
        self.ids.retain(|key, _| self.live.contains(key));
        let changed = nodes
            .iter()
            .filter(|(id, node)| self.nodes.get(id) != Some(*node))
            .map(|(id, n)| (*id, n.clone()))
            .collect();
        let initial = self.nodes.is_empty();
        self.nodes = nodes;
        TreeUpdate {
            nodes: changed,
            tree: initial.then(|| TreeInfo::new(ROOT)),
            tree_id: TreeId::ROOT,
            focus,
        }
    }
    fn add_node(
        &mut self,
        sources: &Sources<'_>,
        target: Target,
        nodes: &mut BTreeMap<NodeId, Node>,
    ) -> Option<NodeId> {
        let (engine, view) = sources.layer(target.bar);
        let scale = sources.scale * view.zoom();
        let runtime = engine.node(target.runtime)?;
        if !runtime.visible {
            return None;
        }
        if matches!(&runtime.kind, Kind::Image(image) if image.alt.is_none()) {
            return None;
        }
        let bounds = *view.rects.get(&target.runtime)?;
        let id = self.id(target);
        let role = match runtime.kind {
            Kind::Container(_) => Role::Group,
            Kind::Text => Role::Label,
            Kind::Paragraph(_) => Role::Paragraph,
            Kind::Button(_) => Role::Button,
            Kind::Link(_) | Kind::GroupLink(..) => Role::Link,
            Kind::Input(_) => Role::TextInput,
            Kind::Number(_) => Role::NumberInput,
            Kind::Textarea(_) => Role::MultilineTextInput,
            Kind::Checkbox(_) => Role::CheckBox,
            Kind::Select { .. } => Role::ComboBox,
            Kind::Image(_) => Role::Image,
        };
        let mut node = Node::new(role);
        if let Some(level) = runtime.heading_level {
            node.set_role(Role::Heading);
            node.set_level(usize::from(level - 1));
            node.set_label(
                runtime
                    .accessibility_label
                    .as_deref()
                    .or(runtime.text.as_deref())
                    .unwrap_or(""),
            );
        }
        if target.bar && engine.find("load-feedback") == Some(target.runtime) {
            node.set_role(Role::Status);
            node.set_live(accesskit::Live::Polite);
            node.set_live_atomic();
            node.set_label(
                ["feedback-title", "feedback-source", "feedback-detail"]
                    .iter()
                    .filter_map(|name| {
                        engine
                            .find(name)
                            .and_then(|id| engine.node(id))
                            .and_then(|node| node.text.as_deref())
                    })
                    .filter(|text| !text.is_empty())
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
        }
        let bounds = bounds + vello_cpu::kurbo::Vec2::new(0.0, view.origin_y - view.scroll_y());
        node.set_bounds(rect(bounds, scale));
        if !runtime.enabled {
            node.set_disabled();
        }
        if engine.is_focus_target(target.runtime) {
            node.add_action(Action::Focus);
            node.add_action(Action::ScrollIntoView);
        }
        let mut children = Vec::new();
        match &runtime.kind {
            Kind::Text => node.set_value(runtime.text.as_deref().unwrap_or("")),
            Kind::Paragraph(ranges) => {
                let text = runtime.text.as_deref().unwrap_or("");
                let mut start = 0;
                for index in 0..=ranges.len() {
                    let end = ranges.get(index).map_or(text.len(), |r| r.start);
                    if start < end {
                        let part = self.id(Target {
                            part: Part::Prose(index),
                            ..target
                        });
                        let mut label = Node::new(Role::Label);
                        label.set_value(&text[start..end]);
                        if let Some(bounds) = view
                            .range_rects(target.runtime, start..end)
                            .into_iter()
                            .reduce(|a, b| a.union(b))
                        {
                            label.set_bounds(rect(
                                bounds
                                    + vello_cpu::kurbo::Vec2::new(
                                        0.0,
                                        view.origin_y - view.scroll_y(),
                                    ),
                                scale,
                            ));
                        }
                        nodes.insert(part, label);
                        children.push(part);
                    }
                    if let Some(range) = ranges.get(index) {
                        let link = Target {
                            runtime: runtime.children[index],
                            ..target
                        };
                        if let Some(id) = self.add_node(sources, link, nodes) {
                            children.push(id);
                        }
                        start = range.end;
                    }
                }
            }
            Kind::Button(_) | Kind::Link(_) | Kind::GroupLink(..) => {
                node.set_label(
                    runtime
                        .accessibility_label
                        .as_deref()
                        .or(runtime.text.as_deref())
                        .unwrap_or(""),
                );
                if let Kind::Button(json_browser_protocol::Action::ToggleDisclosure { summary }) =
                    &runtime.kind
                    && let Some(open) = engine.disclosure_expanded(target.runtime)
                {
                    node.set_label(summary.as_str());
                    node.set_expanded(open);
                    if runtime.enabled {
                        node.add_action(if open {
                            Action::Collapse
                        } else {
                            Action::Expand
                        });
                    }
                }
                if let Some(
                    json_browser_protocol::LinkDestination::Document(href)
                    | json_browser_protocol::LinkDestination::External(href),
                ) = runtime.kind.link_destination()
                {
                    node.set_url(href.as_str());
                }
                if runtime.enabled {
                    node.add_action(Action::Click);
                }
            }
            Kind::Checkbox(_) => {
                node.set_label(runtime.text.as_deref().unwrap_or(""));
                node.set_toggled((runtime.value.as_deref() == Some("true")).into());
                if runtime.enabled {
                    node.add_action(Action::Click);
                }
            }
            Kind::Select { label, options, .. } => {
                node.set_label(label);
                let selected = options
                    .iter()
                    .position(|o| Some(o.value.as_str()) == runtime.value.as_deref())
                    .unwrap();
                node.set_value(&options[selected].label);
                let popup = view
                    .select_popup
                    .as_ref()
                    .filter(|p| p.id == target.runtime);
                node.set_expanded(popup.is_some());
                if runtime.enabled {
                    node.add_action(Action::Expand);
                    node.add_action(Action::Collapse);
                    node.add_action(Action::SetValue);
                }
                if let Some(popup) = popup {
                    let (popup_bounds, row, count) = view.select_popup_geometry(engine).unwrap();
                    for (index, option) in options.iter().enumerate() {
                        let option_id = self.id(Target {
                            part: Part::Option(index),
                            ..target
                        });
                        let mut option_node = Node::new(Role::ListBoxOption);
                        option_node.set_label(&option.label);
                        option_node.set_selected(index == selected);
                        option_node.add_action(Action::Click);
                        option_node.add_action(Action::Focus);
                        let y = popup_bounds.y0
                            + (index as f64 - popup.first as f64) * row
                            + view.origin_y
                            - view.scroll_y();
                        // Unpainted choices remain navigable but must not intercept
                        // native hit testing over unrelated controls.
                        if (popup.first..popup.first + count).contains(&index) {
                            option_node.set_bounds(Rect {
                                x0: popup_bounds.x0 * scale,
                                y0: y * scale,
                                x1: popup_bounds.x1 * scale,
                                y1: (y + row) * scale,
                            });
                        }
                        nodes.insert(option_id, option_node);
                        children.push(option_id);
                    }
                }
            }
            Kind::Input(_) | Kind::Number(_) | Kind::Textarea(_) => {
                node.set_label(runtime.accessibility_label.as_deref().unwrap_or(
                    if matches!(runtime.kind, Kind::Textarea(_)) {
                        "Multiline text input"
                    } else if matches!(runtime.kind, Kind::Number(_)) {
                        "Whole number"
                    } else {
                        "Text input"
                    },
                ));
                let value = runtime.text.as_deref().unwrap();
                node.set_value(value);
                node.set_clips_children();
                if runtime.enabled {
                    node.add_action(Action::SetValue);
                    node.add_action(Action::ReplaceSelectedText);
                    node.add_action(Action::SetTextSelection);
                }
                let paragraph = &view.text(target.runtime).unwrap().paragraph;
                let mut lines = Vec::new();
                for (index, line) in paragraph.lines().enumerate() {
                    let line_id = self.id(Target {
                        part: Part::Line(index),
                        ..target
                    });
                    // Empty editors are measured using a space placeholder; never expose it.
                    let raw = line.text_range();
                    let range = raw.start.min(value.len())..raw.end.min(value.len());
                    let mut boundaries = vec![range.start, range.end];
                    for run in line.runs() {
                        for cluster in run.clusters() {
                            boundaries.push(cluster.text_range().start);
                            boundaries.push(cluster.text_range().end);
                        }
                    }
                    boundaries.retain(|i| range.contains(i) || *i == range.end);
                    boundaries.sort_unstable();
                    boundaries.dedup();
                    let mut lengths = Vec::new();
                    for pair in boundaries.windows(2) {
                        let text = &value[pair[0]..pair[1]];
                        if let Ok(length) = u8::try_from(text.len()) {
                            lengths.push(length);
                        } else {
                            lengths.extend(text.chars().map(|c| c.len_utf8() as u8));
                        }
                    }
                    let mut text = Node::new(Role::TextRun);
                    text.set_value(&value[range.clone()]);
                    text.set_character_lengths(lengths);
                    let m = line.metrics();
                    let x = bounds.x0 + f64::from(BUTTON_PADDING)
                        - if view.input.focused == Some(target.runtime) {
                            view.input.offset_x
                        } else {
                            0.0
                        };
                    text.set_bounds(Rect {
                        x0: (x + f64::from(m.inline_min_coord)) * scale,
                        y0: (bounds.y0 + f64::from(BUTTON_PADDING + m.block_min_coord)) * scale,
                        x1: (x + f64::from(m.inline_max_coord)) * scale,
                        y1: (bounds.y0 + f64::from(BUTTON_PADDING + m.block_max_coord)) * scale,
                    });
                    lines.push((line_id, range));
                    children.push(line_id);
                    nodes.insert(line_id, text);
                }
                if !lines.is_empty() {
                    let selection = if view.input.focused == Some(target.runtime) {
                        view.input.selection
                    } else {
                        parley::Selection::from_byte_index(
                            paragraph,
                            value.len(),
                            Affinity::Upstream,
                        )
                    };
                    let position = |cursor: parley::Cursor| {
                        let index = cursor.index().min(value.len());
                        let (line_id, range) = lines
                            .iter()
                            .find(|(_, r)| {
                                index < r.end
                                    || index == r.end
                                        && cursor.affinity() == Affinity::Upstream
                                        && !value[r.clone()].ends_with('\n')
                            })
                            .unwrap_or_else(|| lines.last().unwrap());
                        let lengths = nodes[line_id].character_lengths();
                        let mut bytes = range.start;
                        let mut character_index = 0;
                        while character_index < lengths.len() && bytes < index {
                            bytes += usize::from(lengths[character_index]);
                            character_index += 1;
                        }
                        TextPosition {
                            node: *line_id,
                            character_index,
                        }
                    };
                    node.set_text_selection(TextSelection {
                        anchor: position(selection.anchor()),
                        focus: position(selection.focus()),
                    });
                }
            }
            Kind::Image(image) => node.set_label(image.alt.as_deref().unwrap()),
            Kind::Container(_) => {}
        }
        if matches!(runtime.kind, Kind::Container(_) | Kind::GroupLink(..)) {
            for child in &runtime.children {
                if let Some(id) = self.add_node(
                    sources,
                    Target {
                        runtime: *child,
                        ..target
                    },
                    nodes,
                ) {
                    children.push(id);
                }
            }
        }
        if !children.is_empty() {
            node.set_children(children);
        }
        #[cfg(feature = "component-pilot")]
        {
            if let Some(root) = engine.pilot_owner(target.runtime)
                && !engine.pilot_mounts()[&root].ready
            {
                node.set_busy();
                node.set_disabled();
                node.remove_action(Action::Click);
                node.set_description("Displayed component data is stale or unavailable");
            }
            if let Some(surface) = engine.pilot_surface(target.runtime) {
                node.set_role(Role::ProgressIndicator);
                node.clear_value();
                node.set_label(surface.label);
                node.set_numeric_value(f64::from(surface.value));
                node.set_min_numeric_value(f64::from(surface.min));
                node.set_max_numeric_value(f64::from(surface.max));
                if !surface.available {
                    node.set_disabled();
                }
            }
            if target.bar && engine.find("component-status") == Some(target.runtime) {
                node.set_role(Role::Status);
                node.set_live(accesskit::Live::Polite);
                node.set_live_atomic();
            }
        }
        nodes.insert(id, node);
        Some(id)
    }
}
fn rect(r: vello_cpu::kurbo::Rect, scale: f64) -> Rect {
    Rect {
        x0: r.x0 * scale,
        y0: r.y0 * scale,
        x1: r.x1 * scale,
        y1: r.y1 * scale,
    }
}

#[derive(Default)]
pub struct Bridge {
    pub tree: Tree,
    pub adapter: Option<accesskit_winit::Adapter>,
    pub proxy: Option<EventLoopProxy<AppEvent>>,
}
impl Bridge {
    pub fn attach(&mut self, event_loop: &ActiveEventLoop, window: &winit::window::Window) {
        self.tree.reset();
        self.adapter = Some(accesskit_winit::Adapter::with_event_loop_proxy(
            event_loop,
            window,
            self.proxy.as_ref().unwrap().clone(),
        ));
    }
    pub fn publish(&mut self, sources: Sources<'_>) {
        if let Some(adapter) = &mut self.adapter {
            adapter.update_if_active(|| self.tree.update(sources));
        }
    }
}

impl From<accesskit_winit::Event> for AppEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::Accessibility(event)
    }
}

impl App {
    pub fn accessibility_event(&mut self, event: accesskit_winit::Event) -> bool {
        if self
            .native
            .as_ref()
            .is_none_or(|n| n.window.id() != event.window_id)
        {
            return false;
        }
        use accesskit_winit::WindowEvent;
        if matches!(event.window_event, WindowEvent::AccessibilityDeactivated) {
            self.accessibility.tree.reset();
            return false;
        }
        if matches!(event.window_event, WindowEvent::InitialTreeRequested) {
            self.accessibility.tree.reset();
        }
        let result = self.prepare().and_then(|_| match event.window_event {
            WindowEvent::ActionRequested(request) => self.accessibility_action(request),
            _ => Ok(false),
        });
        match result {
            Ok(changed) => {
                // Apply any action's text/layout changes before publishing its result.
                if let Err(error) = self.prepare() {
                    eprintln!("accessibility: {error}");
                }
                self.publish_accessibility();
                changed
            }
            Err(error) => {
                eprintln!("accessibility: {error}");
                false
            }
        }
    }
    pub fn publish_accessibility(&mut self) {
        let scale = self
            .native
            .as_ref()
            .map_or(1.0, |n| n.window.scale_factor());
        self.accessibility.publish(Sources {
            bar: (&self.bar.engine, &self.bar.view),
            document: (&self.engine, &self.view),
            generation: self.document_generation,
            bar_focus: self.bar_focus,
            scale,
        });
    }
    pub fn accessibility_action(
        &mut self,
        request: ActionRequest,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if request.target_tree != TreeId::ROOT {
            return Ok(false);
        }
        if request.target_node == DOCUMENT
            && matches!(request.action, Action::ScrollUp | Action::ScrollDown)
        {
            return Ok(self.scroll_document(if request.action == Action::ScrollUp {
                -crate::SCROLL_LINE_PIXELS
            } else {
                crate::SCROLL_LINE_PIXELS
            }));
        }
        if request.target_node == SCROLLBAR {
            if self.view.scrollbar_geometry().is_none() {
                return Ok(false);
            }
            let delta = match (request.action, request.data) {
                (Action::Increment, _) => crate::SCROLL_LINE_PIXELS,
                (Action::Decrement, _) => -crate::SCROLL_LINE_PIXELS,
                (Action::SetValue, Some(ActionData::NumericValue(value))) if value.is_finite() => {
                    let scale = self
                        .native
                        .as_ref()
                        .map_or(1.0, |n| n.window.scale_factor());
                    value / (scale * self.view.zoom()) - self.view.scroll_y()
                }
                _ => return Ok(false),
            };
            return Ok(self.scroll_document(delta));
        }
        let Some(target) = self.accessibility.tree.target(request.target_node) else {
            return Ok(false);
        };
        if !target.bar && target.generation != self.document_generation {
            return Ok(false);
        }
        if !target.bar
            && self.picking_element()
            && request.action == Action::Click
            && target.part == Part::Control
            && self.engine.is_interactive(target.runtime)
        {
            self.pick_element(target.runtime);
            return Ok(true);
        }
        let (engine, view) = if target.bar {
            (&mut self.bar.engine, &mut self.bar.view)
        } else {
            (&mut self.engine, &mut self.view)
        };
        if !engine.is_focus_target(target.runtime) {
            return Ok(false);
        }
        let Some(cached) = self.accessibility.tree.nodes.get(&request.target_node) else {
            return Ok(false);
        };
        if !cached.supports_action(request.action) {
            return Ok(false);
        }
        let node = engine.node(target.runtime).unwrap();
        let changed = match (request.action, target.part) {
            (Action::Focus, Part::Control) => {
                view.set_focus(engine, Some(target.runtime), true);
                view.reveal_focused_control(engine, target.runtime);
                true
            }
            (Action::ScrollIntoView, Part::Control) => view.reveal_control(target.runtime),
            (Action::Click, Part::Control) => {
                view.set_focus(engine, Some(target.runtime), true);
                view.reveal_focused_control(engine, target.runtime);
                view.activate_control(engine, target.runtime)?;
                true
            }
            (Action::Expand | Action::Collapse, Part::Control)
                if let Some(open) = engine.disclosure_expanded(target.runtime) =>
            {
                if open != (request.action == Action::Expand) {
                    view.set_focus(engine, Some(target.runtime), true);
                    view.reveal_focused_control(engine, target.runtime);
                    view.activate_control(engine, target.runtime)?;
                }
                true
            }
            (Action::Expand | Action::Collapse, Part::Control)
                if matches!(node.kind, Kind::Select { .. }) =>
            {
                view.set_focus(engine, Some(target.runtime), true);
                let expanded = view
                    .select_popup
                    .as_ref()
                    .is_some_and(|p| p.id == target.runtime);
                if request.action == Action::Collapse {
                    view.select_popup = None;
                } else if !expanded {
                    view.activate_control(engine, target.runtime)?;
                }
                true
            }
            (Action::Click | Action::Focus, Part::Option(index)) => {
                let Kind::Select { options, .. } = &node.kind else {
                    return Ok(false);
                };
                if view
                    .select_popup
                    .as_ref()
                    .is_none_or(|p| p.id != target.runtime)
                {
                    return Ok(false);
                }
                let Some(option) = options.get(index) else {
                    return Ok(false);
                };
                if request.action == Action::Click {
                    let value = option.value.clone();
                    engine.select_value(target.runtime, &value)?;
                    view.select_popup = None;
                } else {
                    view.accessibility_option(engine, index);
                }
                true
            }
            (Action::SetValue | Action::ReplaceSelectedText, Part::Control) => {
                let Some(ActionData::Value(value)) = request.data else {
                    return Ok(false);
                };
                if node.kind.is_text_editable() {
                    view.set_focus(engine, Some(target.runtime), true);
                    view.accessibility_edit(engine, &value, request.action == Action::SetValue)?;
                    true
                } else if let Kind::Select { .. } = node.kind {
                    engine.select_value(target.runtime, &value)?.view_changed
                } else {
                    false
                }
            }
            (Action::SetTextSelection, Part::Control) => {
                let Some(ActionData::SetTextSelection(selection)) = request.data else {
                    return Ok(false);
                };
                if node.text.as_deref() != cached.value() {
                    return Ok(false);
                }
                let offset = |position: TextPosition| -> Option<usize> {
                    let line = self.accessibility.tree.target(position.node)?;
                    if line.runtime != target.runtime
                        || line.bar != target.bar
                        || line.generation != target.generation
                    {
                        return None;
                    }
                    let Part::Line(index) = line.part else {
                        return None;
                    };
                    let paragraph = &view.text(target.runtime)?.paragraph;
                    let raw = paragraph.get(index)?.text_range();
                    let len = node.text.as_deref()?.len();
                    let range = raw.start.min(len)..raw.end.min(len);
                    let text = self.accessibility.tree.nodes.get(&position.node)?;
                    if text.value()? != &node.text.as_deref()?[range.clone()]
                        || position.character_index > text.character_lengths().len()
                    {
                        return None;
                    }
                    Some(
                        range.start
                            + text.character_lengths()[..position.character_index]
                                .iter()
                                .map(|n| usize::from(*n))
                                .sum::<usize>(),
                    )
                };
                let (Some(anchor), Some(focus)) =
                    (offset(selection.anchor), offset(selection.focus))
                else {
                    return Ok(false);
                };
                view.set_focus(engine, Some(target.runtime), true);
                view.accessibility_selection(engine, anchor, focus);
                true
            }
            _ => false,
        };
        if changed && request.action != Action::ScrollIntoView {
            self.pointer.pressed = None;
            self.bar.pointer.pressed = None;
            self.bar_focus = target.bar;
            if target.bar {
                self.view.set_focus(&self.engine, None, false);
            } else {
                self.bar.view.set_focus(&self.bar.engine, None, false);
            }
            if target.bar {
                self.handle_bar_command();
            } else {
                self.handle_document_actions();
            }
        }
        Ok(changed)
    }
}
