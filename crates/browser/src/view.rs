//! Persistent Taffy nodes, cached Parley paragraphs, and current hit rectangles.
#[cfg(test)]
#[path = "clipboard_tests.rs"]
mod clipboard_tests;
#[cfg(test)]
#[path = "collection_tests.rs"]
mod collection_tests;
#[cfg(test)]
#[path = "control_tests.rs"]
mod control_tests;
#[path = "controls.rs"]
mod controls;
#[cfg(all(test, feature = "ex2"))]
#[path = "ex2_view_tests.rs"]
mod ex2_view_tests;
#[cfg(all(test, feature = "ex4"))]
#[path = "ex4_view_tests.rs"]
mod ex4_view_tests;
#[cfg(test)]
#[path = "keyboard_tests.rs"]
mod keyboard_tests;
#[cfg(all(test, feature = "component-pilot"))]
#[path = "pilot_view_tests.rs"]
mod pilot_view_tests;
#[cfg(test)]
#[path = "property_tests.rs"]
mod property_tests;
#[cfg(test)]
#[path = "scroll_tests.rs"]
mod scroll_tests;
#[path = "scrollbar.rs"]
mod scrollbar;
#[cfg(test)]
#[path = "scrollbar_tests.rs"]
mod scrollbar_tests;
#[cfg(test)]
#[path = "task_tests.rs"]
mod task_tests;
#[cfg(test)]
#[path = "textarea_tests.rs"]
mod textarea_tests;
#[cfg(test)]
#[path = "undo_tests.rs"]
mod undo_tests;
use crate::input::KeyboardInput;
pub use controls::SelectPopup;
use json_browser_engine::{Engine, Kind, NodeId, StructuralChange};
use json_browser_protocol::Direction;
use parley::{
    Alignment, AlignmentOptions, FontContext, Layout, LayoutContext, OverflowWrap, StyleProperty,
};
use std::collections::{BTreeSet, HashMap};
use taffy::prelude::*;
use vello_cpu::kurbo::{Point, Rect};

pub const BUTTON_PADDING: f32 = 10.0;
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ViewMetrics {
    pub layout_pass_count: u64,
    pub text_measure_count: u64,
}
pub struct TextBox {
    pub paragraph: Layout<()>,
    // Positioned ink can extend outside the advance/layout box.
    ink_bounds: std::cell::OnceCell<Option<Rect>>,
    wrap_width: Option<f32>,
    min_width: f32,
    pub shape_count: u64,
    single_line: bool,
}
impl TextBox {
    fn wrap(&mut self, width: Option<f32>) {
        let width = if self.single_line { None } else { width };
        if self.wrap_width != width {
            self.paragraph.break_all_lines(width);
            self.paragraph
                .align(Alignment::Start, AlignmentOptions::default());
            self.wrap_width = width;
            self.ink_bounds.take();
        }
    }
    pub(crate) fn ink_bounds(&self) -> Option<Rect> {
        *self.ink_bounds.get_or_init(|| {
            use read_fonts::{FontRef, TableProvider, types::Tag};
            let mut bounds = Rect::ZERO;
            for line in self.paragraph.lines() {
                for item in line.items() {
                    let parley::PositionedLayoutItem::GlyphRun(glyphs) = item else {
                        continue;
                    };
                    let run = glyphs.run();
                    let data = run.font();
                    let font = FontRef::from_index(data.data.as_ref(), data.index).ok()?;
                    // The head box covers default outlines. Keep drawing when another
                    // representation or a non-default variation can have different ink.
                    if run.normalized_coords().iter().any(|c| c.to_bits() != 0)
                        || [b"COLR", b"CBDT", b"EBDT", b"sbix", b"SVG "]
                            .iter()
                            .any(|tag| font.table_data(Tag::new(tag)).is_some())
                    {
                        return None;
                    }
                    let head = font.head().ok()?;
                    if head.units_per_em() == 0 {
                        return None;
                    }
                    let unit = f64::from(run.font_size()) / f64::from(head.units_per_em());
                    let face = Rect::new(
                        f64::from(head.x_min()) * unit,
                        -f64::from(head.y_max()) * unit,
                        f64::from(head.x_max()) * unit,
                        -f64::from(head.y_min()) * unit,
                    );
                    for glyph in glyphs.positioned_glyphs() {
                        bounds = bounds.union(
                            face + vello_cpu::kurbo::Vec2::new(
                                f64::from(glyph.x),
                                f64::from(glyph.y),
                            ),
                        );
                    }
                }
            }
            Some(bounds)
        })
    }
}

pub struct View {
    #[cfg(feature = "component-pilot")]
    pub pilot_drawings: HashMap<
        NodeId,
        (
            Vec<serde_json::Value>,
            std::sync::Arc<json_browser_component_pilot_host::Drawing>,
        ),
    >,
    #[cfg(feature = "ex4")]
    pub drawing: Option<(NodeId, std::sync::Arc<json_browser_ex4_host::Drawing>)>,
    pub(crate) find: Option<crate::find::Find>,
    pub images: crate::images::ImageCache,
    tree: TaffyTree<TextBox>,
    ids: HashMap<NodeId, taffy::NodeId>,
    pub order: Vec<NodeId>,
    viewport_sensitive: BTreeSet<NodeId>,
    pub rects: HashMap<NodeId, Rect>,
    pub(crate) inline_link_rects: HashMap<NodeId, Vec<Rect>>,
    font_context: FontContext,
    default_font_family: Option<String>,
    layout_context: LayoutContext<()>,
    viewport: (f32, f32),
    pub zoom_percent: u16,
    /// Top of this layer in its own logical units, after accounting for zoom.
    pub origin_y: f64,
    pub document_scrollbar: bool,
    gutter_width: f64,
    scrollbar_capture: Option<scrollbar::Capture>,
    pub(crate) autoscroll: Option<scrollbar::Autoscroll>,
    scroll_y: f64,
    content_height: f64,
    pub metrics: ViewMetrics,
    pub input: KeyboardInput,
    pub edit_history: crate::undo::Histories,
    pub(crate) last_action: Option<crate::last_action::LastAction>,
    pub select_popup: Option<SelectPopup>,
    layout_pending: bool,
}
fn node_display(kind: &Kind, visible: bool) -> Display {
    if !visible {
        Display::None
    } else if kind
        .container_layout()
        .is_some_and(|layout| layout.direction == Direction::Grid)
    {
        Display::Grid
    } else {
        Display::Flex
    }
}

fn grid_tracks(
    layout: &json_browser_protocol::Layout,
    width: f32,
) -> Vec<GridTemplateComponent<String>> {
    if layout.stack_at.is_some_and(|at| width <= at) {
        return vec![flex(1.0_f32)];
    }
    let columns = layout.columns.as_deref().expect("validated grid");
    let largest = columns.iter().copied().fold(0.0, f32::max);
    columns
        .iter()
        .map(|weight| flex(weight / largest))
        .collect()
}

impl View {
    #[cfg(feature = "ex4")]
    pub fn attach_drawing(
        &mut self,
        engine: &Engine,
        drawing: std::sync::Arc<json_browser_ex4_host::Drawing>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let target = engine
            .find(&format!("ex2/status/{}", drawing.target()))
            .ok_or("EX4 drawing target was not found")?;
        let node = engine
            .node(target)
            .ok_or("EX4 drawing target was removed")?;
        if !matches!(node.kind, Kind::Button(_))
            || !drawing.has_frame(node.text.as_deref().unwrap_or(""))
        {
            return Err(
                "EX4 target must be a component button with a matching initial frame".into(),
            );
        }
        let id = self.ids[&target];
        let mut style = self.tree.style(id)?.clone();
        let (width, height) = drawing.size();
        style.size = Size {
            width: Dimension::length(width),
            height: Dimension::length(height),
        };
        style.padding = taffy::Rect::length(0.0_f32);
        self.tree.set_style(id, style)?;
        self.drawing = Some((target, drawing));
        self.layout_pending = true;
        Ok(())
    }
    pub fn new(engine: &mut Engine) -> Result<Self, taffy::TaffyError> {
        Self::with_fonts(engine, FontContext::new())
    }
    pub(crate) fn with_fonts(
        engine: &mut Engine,
        font_context: FontContext,
    ) -> Result<Self, taffy::TaffyError> {
        let mut view = Self {
            #[cfg(feature = "component-pilot")]
            pilot_drawings: HashMap::new(),
            #[cfg(feature = "ex4")]
            drawing: None,
            find: None,
            images: crate::images::ImageCache::default(),
            tree: TaffyTree::new(),
            ids: HashMap::new(),
            order: vec![],
            viewport_sensitive: BTreeSet::new(),
            rects: HashMap::new(),
            inline_link_rects: HashMap::new(),
            font_context,
            default_font_family: engine.default_font_family.clone(),
            layout_context: LayoutContext::new(),
            viewport: (0.0, 0.0),
            zoom_percent: 100,
            origin_y: 0.0,
            document_scrollbar: false,
            gutter_width: 0.0,
            scrollbar_capture: None,
            autoscroll: None,
            scroll_y: 0.0,
            content_height: 0.0,
            metrics: ViewMetrics::default(),
            input: KeyboardInput::default(),
            edit_history: crate::undo::Histories::default(),
            last_action: Some(Default::default()),
            select_popup: None,
            layout_pending: true,
        };
        view.tree.disable_rounding();
        view.insert(engine, engine.root())?;
        view.images.reconcile(engine, &view.order);
        engine.take_dirty(); // Text was shaped during insertion.
        Ok(view)
    }
    fn shape(
        &mut self,
        text: &str,
        style: &json_browser_protocol::Style,
        count: u64,
        single_line: bool,
        links: &[std::ops::Range<usize>],
    ) -> TextBox {
        let mut builder =
            self.layout_context
                .ranged_builder(&mut self.font_context, text, 1.0, true);
        let font_size = style
            .fluid_font_size
            .as_ref()
            .map_or(style.font_size, |size| size.at(self.viewport.0));
        builder.push_default(StyleProperty::FontSize(font_size));
        if let Some(name) = style
            .font_family
            .as_ref()
            .or(self.default_font_family.as_ref())
        {
            builder.push_default(parley::FontFamilyName::named(name));
        }
        if let Some(weight) = style.font_weight {
            builder.push_default(StyleProperty::FontWeight(parley::FontWeight::new(
                f32::from(weight),
            )));
        }
        if let Some(height) = style.line_height {
            builder.push_default(parley::LineHeight::FontSizeRelative(height));
        }
        if let Some(spacing) = style.letter_spacing {
            builder.push_default(StyleProperty::LetterSpacing(spacing.at(font_size)));
        }
        builder.push_default(StyleProperty::OverflowWrap(OverflowWrap::BreakWord));
        for range in links {
            builder.push(StyleProperty::Underline(true), range.clone());
        }
        let mut paragraph = builder.build(text);
        let min_width = paragraph.calculate_content_widths().min;
        paragraph.break_all_lines(None);
        paragraph.align(Alignment::Start, AlignmentOptions::default());
        TextBox {
            paragraph,
            ink_bounds: Default::default(),
            wrap_width: None,
            min_width,
            shape_count: count,
            single_line,
        }
    }
    fn insert(&mut self, engine: &Engine, id: NodeId) -> Result<taffy::NodeId, taffy::TaffyError> {
        self.order.push(id);
        let node = engine.node(id).expect("engine-owned node");
        if node.style.fluid_font_size.is_some()
            || node
                .kind
                .container_layout()
                .is_some_and(|layout| layout.stack_at.is_some())
        {
            self.viewport_sensitive.insert(id);
        }
        let parent_row = node
            .parent
            .and_then(|id| engine.node(id)?.kind.container_layout())
            .filter(|layout| layout.direction == Direction::Row);
        let in_row = parent_row.is_some();
        let grouped_child = parent_row.is_some_and(|row| row.keep_together);
        let is_group = node
            .kind
            .container_layout()
            .is_some_and(|layout| layout.keep_together);
        let default_leaf_alignment = if parent_row.is_some_and(|row| row.align_items.is_some()) {
            None
        } else {
            Some(AlignSelf::FLEX_START)
        };
        let mut style = Style {
            display: node_display(&node.kind, node.visible),
            min_size: Size {
                width: if in_row && !grouped_child && !is_group {
                    Dimension::auto()
                } else {
                    Dimension::length(0.0)
                },
                height: Dimension::length(0.0),
            },
            max_size: Size {
                width: Dimension::percent(1.0),
                height: Dimension::auto(),
            },
            // Shrink horizontally inside rows, without compressing column heights.
            flex_shrink: if in_row { 1.0 } else { 0.0 },
            ..Style::default()
        };
        // Flexible content shares each row's remaining width. Its min-content
        // width decides when Taffy moves the next item onto another line.
        if in_row
            && !is_group
            && !grouped_child
            && !matches!(
                node.kind,
                Kind::Button(_)
                    | Kind::Link(_)
                    | Kind::Image(_)
                    | Kind::Checkbox(_)
                    | Kind::Select { .. }
            )
        {
            style.flex_basis = Dimension::length(0.0);
            style.flex_grow = 1.0;
        }
        #[cfg(feature = "component-pilot")]
        if let Some(surface) = engine.pilot_surface(id) {
            style.size = Size {
                width: Dimension::length(surface.width as f32),
                height: Dimension::length(surface.height as f32),
            };
            style.flex_basis = Dimension::auto();
            style.flex_grow = 0.0;
        }
        let layout_id = match &node.kind {
            Kind::Image(image) => {
                style.size = Size {
                    width: Dimension::length(image.width),
                    height: Dimension::length(image.height),
                };
                if image.responsive {
                    style.size.width = Dimension::percent(1.0);
                    style.size.height = Dimension::auto();
                    style.aspect_ratio = Some(image.width / image.height);
                }
                // Explicit image boxes do not stretch or shrink with row siblings.
                style.align_self = default_leaf_alignment;
                style.flex_shrink = 0.0;
                self.tree.new_leaf(style)?
            }
            Kind::Container(layout) | Kind::GroupLink(layout, _) => {
                style.flex_direction = match layout.direction {
                    Direction::Row => FlexDirection::Row,
                    Direction::Column | Direction::Grid => FlexDirection::Column,
                };
                if layout.direction == Direction::Grid {
                    style.grid_template_columns = grid_tracks(layout, self.viewport.0);
                }
                if let Some(max_width) = layout.max_width {
                    style.max_size.width = Dimension::length(max_width);
                    if !in_row {
                        style.size.width = Dimension::percent(1.0);
                        style.align_self = Some(AlignSelf::CENTER);
                        style.justify_self = Some(AlignSelf::CENTER);
                    }
                }
                if layout.direction == Direction::Row {
                    // A kept row takes its natural width during outer line breaking.
                    // Within that row, text can shrink and wrap beside the icon.
                    style.flex_wrap = if layout.keep_together {
                        FlexWrap::NoWrap
                    } else {
                        FlexWrap::Wrap
                    };
                    style.align_items = layout.align_items.map(|align| match align {
                        json_browser_protocol::RowAlignment::Top => AlignItems::FLEX_START,
                        json_browser_protocol::RowAlignment::Center => AlignItems::CENTER,
                        json_browser_protocol::RowAlignment::Bottom => AlignItems::FLEX_END,
                    });
                }
                style.gap = Size {
                    width: LengthPercentage::length(layout.gap),
                    height: LengthPercentage::length(layout.gap),
                };
                style.padding = taffy::Rect::length(layout.padding);
                let children = node
                    .children
                    .iter()
                    .map(|child| self.insert(engine, *child))
                    .collect::<Result<Vec<_>, _>>()?;
                self.tree.new_with_children(style, &children)?
            }
            Kind::Text
            | Kind::Paragraph(_)
            | Kind::Link(_)
            | Kind::Button(_)
            | Kind::Input(_)
            | Kind::Number(_)
            | Kind::Textarea(_)
            | Kind::Checkbox(_)
            | Kind::Select { .. } => {
                if node.kind.is_focusable() {
                    style.align_self = default_leaf_alignment;
                    style.padding = taffy::Rect::length(BUTTON_PADDING);
                }
                if matches!(node.kind, Kind::Checkbox(_)) {
                    style.padding.left = LengthPercentage::length(BUTTON_PADDING + 28.0);
                    style.min_size.height = Dimension::length(40.0);
                }
                if matches!(node.kind, Kind::Select { .. }) {
                    style.padding.right = LengthPercentage::length(BUTTON_PADDING + 24.0);
                }
                let input = node.kind.is_text_editable();
                if input {
                    style.size.width = Dimension::percent(1.0);
                    style.min_size.width = Dimension::length(0.0);
                    let lines = if matches!(node.kind, Kind::Textarea(_)) {
                        3.0
                    } else {
                        1.0
                    };
                    style.min_size.height = Dimension::length(
                        node.style.font_size * 1.3 * lines + 2.0 * BUTTON_PADDING,
                    );
                }
                let links = if let Kind::Paragraph(ranges) = &node.kind {
                    // The single Parley layout owns every glyph. Links need focus IDs only.
                    self.order.extend(&node.children);
                    ranges.as_slice()
                } else {
                    &[]
                };
                let text = self.shape(
                    &display_text(node),
                    &node.style,
                    1,
                    matches!(node.kind, Kind::Input(_) | Kind::Number(_)),
                    links,
                );
                self.tree.new_leaf_with_context(style, text)?
            }
        };
        self.ids.insert(id, layout_id);
        Ok(layout_id)
    }
    pub fn sync(
        &mut self,
        engine: &mut Engine,
        width: f32,
        height: f32,
    ) -> Result<(), taffy::TaffyError> {
        self.gutter_width = if self.document_scrollbar {
            f64::from(width.clamp(0.0, scrollbar::WIDTH))
        } else {
            0.0
        };
        let width = (width - self.gutter_width as f32).max(0.0);
        #[cfg(feature = "ex4")]
        if self
            .drawing
            .as_ref()
            .is_some_and(|(id, _)| engine.node(*id).is_none())
        {
            self.drawing = None;
        }
        self.edit_history.reconcile(engine);
        if self.viewport != (width, height) && self.select_popup.take().is_some() {
            self.input.held = None;
        }
        self.sync_select_popup(engine);
        let old_width = self.viewport.0;
        self.viewport = (width, height);
        let mut dirty = engine.take_dirty();
        if self
            .input
            .document_text
            .is_some_and(|id| dirty.text_measure.contains(&id))
        {
            self.input.document_text = None;
        }
        if width != old_width {
            for id in &self.viewport_sensitive {
                let Some(node) = engine.node(*id) else {
                    continue;
                };
                if let Some(layout) = node.kind.container_layout() {
                    if layout
                        .stack_at
                        .is_some_and(|at| (old_width <= at) != (width <= at))
                    {
                        let tree_id = self.ids[id];
                        let mut style = self.tree.style(tree_id)?.clone();
                        style.grid_template_columns = grid_tracks(layout, width);
                        self.tree.set_style(tree_id, style)?;
                    }
                } else if node
                    .style
                    .fluid_font_size
                    .as_ref()
                    .is_some_and(|size| size.at(old_width) != size.at(width))
                {
                    dirty.text_measure.insert(*id);
                }
            }
        }
        let fresh_text: BTreeSet<_> = dirty
            .text_measure
            .iter()
            .copied()
            .filter(|id| !self.ids.contains_key(id))
            .collect();
        let mut parents = BTreeSet::new();
        // Process removals first: multiple mutations may arrive before a redraw.
        for change in &dirty.structural {
            if let StructuralChange::Reordered { parent } = change {
                parents.insert(*parent);
            }
            if let StructuralChange::Removed { parent, nodes } = change {
                parents.insert(*parent);
                for id in nodes {
                    if let Some(layout_id) = self.ids.remove(id) {
                        // Taffy 0.11 remove does not drop its secondary context map.
                        self.tree.set_node_context(layout_id, None)?;
                        self.tree.remove(layout_id)?;
                    }
                    self.rects.remove(id);
                    self.viewport_sensitive.remove(id);
                }
            }
        }
        for change in &dirty.structural {
            if let StructuralChange::Attached { parent, node } = change {
                parents.insert(*parent);
                if engine.node(*node).is_some() && !self.ids.contains_key(node) {
                    self.insert(engine, *node)?;
                }
            }
        }
        #[cfg(feature = "component-pilot")]
        {
            self.pilot_drawings
                .retain(|id, _| engine.node(*id).is_some());
            for id in &self.order {
                if let Some(surface) = engine.pilot_surface(*id)
                    && self
                        .pilot_drawings
                        .get(id)
                        .is_none_or(|(commands, _)| *commands != surface.commands)
                {
                    let drawing = json_browser_component_pilot_host::drawing(
                        surface.width,
                        surface.height,
                        &surface.commands,
                    )
                    .expect("validated pilot geometry");
                    self.pilot_drawings
                        .insert(*id, (surface.commands, std::sync::Arc::new(drawing)));
                }
            }
        }
        for parent in parents {
            if let Some(node) = engine.node(parent) {
                let children: Vec<_> = node.children.iter().map(|id| self.ids[id]).collect();
                self.tree.set_children(self.ids[&parent], &children)?;
            }
        }
        for id in dirty.visibility {
            let layout_id = self.ids[&id];
            let mut style = self.tree.style(layout_id)?.clone();
            let node = engine.node(id).unwrap();
            style.display = node_display(&node.kind, node.visible);
            self.tree.set_style(layout_id, style)?;
            self.layout_pending = true;
        }
        if !dirty.structural.is_empty() {
            // Refresh only paint ordering metadata; runtime/layout nodes persist.
            self.order.clear();
            self.collect_order(engine, engine.root());
            self.images.reconcile(engine, &self.order);
            self.layout_pending = true;
        }
        for id in dirty.text_measure {
            if fresh_text.contains(&id) {
                continue;
            } // insert already shaped it.
            let layout_id = self.ids[&id];
            let count = self
                .tree
                .get_node_context(layout_id)
                .map_or(0, |t| t.shape_count);
            let node = engine.node(id).expect("engine-owned node");
            let text = self.shape(
                &display_text(node),
                &node.style,
                count + 1,
                matches!(node.kind, Kind::Input(_) | Kind::Number(_)),
                if let Kind::Paragraph(ranges) = &node.kind {
                    ranges
                } else {
                    &[]
                },
            );
            self.tree.set_node_context(layout_id, Some(text))?;
            self.layout_pending = true;
        }
        let root = self.ids[&engine.root()];
        if old_width != width {
            let mut style = self.tree.style(root)?.clone();
            style.size.width = Dimension::length(match &engine.node(engine.root()).unwrap().kind {
                Kind::Image(image) if !image.responsive => image.width.min(width),
                _ => width,
            });
            self.tree.set_style(root, style)?;
            self.layout_pending = true;
        }
        if !dirty.layout.is_empty() {
            self.layout_pending = true;
        }
        if !self.layout_pending {
            self.clamp_scroll();
            self.sync_focus(engine);
            return Ok(());
        }
        let mut measures = 0;
        self.tree.compute_layout_with_measure(
            root,
            Size {
                width: AvailableSpace::Definite(width),
                height: AvailableSpace::MaxContent,
            },
            |_, available, _, context, _| {
                measures += 1;
                let Some(text) = context else {
                    return Size::ZERO;
                };
                // Taffy's available width already excludes padding. Known
                // dimensions are border-box sizes and would undercount wrapped height.
                let limit = match available.width {
                    AvailableSpace::Definite(w) => Some(w.max(0.0)),
                    AvailableSpace::MinContent => Some(text.min_width),
                    AvailableSpace::MaxContent => None,
                };
                text.wrap(limit);
                Size {
                    // An input clips its value, so it has no min-content text
                    // width. Otherwise a long value controls ancestor columns.
                    width: if text.single_line && available.width == AvailableSpace::MinContent {
                        0.0
                    } else {
                        text.paragraph.width()
                    },
                    height: text.paragraph.height(),
                }
            },
        )?;
        self.metrics.layout_pass_count += 1;
        self.metrics.text_measure_count += measures;
        self.rects.clear();
        self.inline_link_rects.clear();
        let root_x = match &engine.node(engine.root()).unwrap().kind {
            Kind::Container(layout) | Kind::GroupLink(layout, _) if layout.max_width.is_some() => {
                (width - self.tree.layout(root)?.size.width).max(0.0) / 2.0
            }
            _ => 0.0,
        };
        self.collect_rects(engine, engine.root(), (root_x, 0.0))?;
        self.content_height = self
            .rects
            .get(&engine.root())
            .map_or(0.0, |rect| rect.y1.max(0.0));
        self.clamp_scroll();
        self.layout_pending = false;
        self.sync_focus(engine);
        Ok(())
    }
    fn collect_order(&mut self, engine: &Engine, id: NodeId) {
        self.order.push(id);
        for child in &engine.node(id).expect("engine-owned node").children {
            self.collect_order(engine, *child);
        }
    }
    fn collect_rects(
        &mut self,
        engine: &Engine,
        id: NodeId,
        parent: (f32, f32),
    ) -> Result<(), taffy::TaffyError> {
        if !engine.node(id).unwrap().visible {
            return Ok(());
        }
        let layout = *self.tree.layout(self.ids[&id])?;
        let x = parent.0 + layout.location.x;
        let y = parent.1 + layout.location.y;
        self.rects.insert(
            id,
            Rect::new(
                x as f64,
                y as f64,
                (x + layout.size.width) as f64,
                (y + layout.size.height) as f64,
            ),
        );
        let node = engine.node(id).expect("engine-owned node");
        if let Some(text) = self.tree.get_node_context_mut(self.ids[&id]) {
            // Measurement may end on a trial intrinsic size; draw at final width.
            let padding = if node.kind.is_focusable() {
                BUTTON_PADDING * 2.0
            } else {
                0.0
            };
            let extra = match node.kind {
                Kind::Checkbox(_) => 28.0,
                Kind::Select { .. } => 24.0,
                _ => 0.0,
            };
            text.wrap(Some((layout.size.width - padding - extra).max(0.0)));
        }
        if let Kind::Paragraph(ranges) = &node.kind {
            for (&link, range) in node.children.iter().zip(ranges) {
                let fragments = self.range_rects(id, range.clone());
                if let Some(bounds) = fragments.iter().copied().reduce(|a, b| a.union(b)) {
                    self.rects.insert(link, bounds);
                }
                self.inline_link_rects.insert(link, fragments);
            }
        } else {
            for child in &node.children {
                self.collect_rects(engine, *child, (x, y))?;
            }
        }
        Ok(())
    }
    pub fn text(&self, id: NodeId) -> Option<&TextBox> {
        self.tree.get_node_context(*self.ids.get(&id)?)
    }

    pub(crate) fn range_rects(&self, id: NodeId, range: std::ops::Range<usize>) -> Vec<Rect> {
        use parley::{Affinity, Cursor, Selection};
        let paragraph = &self.text(id).unwrap().paragraph;
        let origin = self.rects[&id].origin().to_vec2();
        Selection::new(
            Cursor::from_byte_index(paragraph, range.start, Affinity::Downstream),
            Cursor::from_byte_index(paragraph, range.end, Affinity::Upstream),
        )
        .geometry(paragraph)
        .into_iter()
        .map(|(r, _)| Rect::new(r.x0, r.y0, r.x1, r.y1) + origin)
        .collect()
    }
    pub fn zoom(&self) -> f64 {
        f64::from(self.zoom_percent) / 100.0
    }

    pub(crate) fn logical_point(&self, physical: (f64, f64), window_scale: f64) -> Point {
        let scale = window_scale * self.zoom();
        Point::new(physical.0 / scale, physical.1 / scale)
    }

    pub(super) fn document_viewport(&self) -> Rect {
        self.viewport_rect() + vello_cpu::kurbo::Vec2::new(0.0, self.scroll_y() - self.origin_y)
    }

    pub(super) fn next_image(&mut self, engine: &Engine) -> Option<String> {
        let viewport = self.document_viewport();
        self.images.next(engine, &self.rects, viewport)
    }

    pub fn viewport_rect(&self) -> Rect {
        Rect::new(
            0.0,
            self.origin_y,
            self.viewport.0 as f64,
            self.origin_y + self.viewport.1 as f64,
        )
    }
    pub fn scroll_y(&self) -> f64 {
        self.scroll_y
    }
    pub fn max_scroll_y(&self) -> f64 {
        (self.content_height - self.viewport.1 as f64).max(0.0)
    }
    fn clamp_scroll(&mut self) {
        self.scroll_y = self.scroll_y.clamp(0.0, self.max_scroll_y());
        if self.max_scroll_y() == 0.0 {
            self.autoscroll = None;
            // Keep the release captured even if content disappeared while held.
            if let Some(capture) = &mut self.scrollbar_capture {
                capture.grab = None;
            }
        }
    }
    /// Presentation only: rectangles, paragraphs and engine data stay untouched.
    pub fn scroll_by(&mut self, delta: f64) -> bool {
        if !delta.is_finite() || self.viewport.0 <= 0.0 || self.viewport.1 <= 0.0 {
            return false;
        }
        let before = self.scroll_y;
        self.scroll_y = (self.scroll_y + delta).clamp(0.0, self.max_scroll_y());
        if before != self.scroll_y && self.select_popup.take().is_some() {
            self.input.held = None;
        }
        before != self.scroll_y
    }
    pub fn hit_test(&self, engine: &Engine, physical: (f64, f64), scale: f64) -> Option<NodeId> {
        self.element_at(physical, scale, |id| {
            let node = engine.node(id).unwrap();
            node.enabled && node.kind.is_focusable()
        })
    }

    pub(crate) fn element_at(
        &self,
        physical: (f64, f64),
        scale: f64,
        include: impl Fn(NodeId) -> bool,
    ) -> Option<NodeId> {
        let mut point = self.logical_point(physical, scale);
        point.y -= self.origin_y;
        if point.x < 0.0
            || point.y < 0.0
            || point.x >= self.viewport.0 as f64
            || point.y >= self.viewport.1 as f64
        {
            return None;
        }
        // Reject outside the viewport before translating into document space.
        point.y += self.scroll_y;
        self.order.iter().rev().copied().find(|id| {
            self.rects.get(id).is_some_and(|rect| rect.contains(point))
                && self
                    .inline_link_rects
                    .get(id)
                    .is_none_or(|parts| parts.iter().any(|r| r.contains(point)))
                && include(*id)
        })
    }
}

pub(super) fn display_text(node: &json_browser_engine::RuntimeNode) -> std::borrow::Cow<'_, str> {
    let text = node.text.as_deref().unwrap_or("");
    if let Kind::Link(json_browser_protocol::LinkDestination::Document(href)) = &node.kind
        && text != href
    {
        return format!("{text}  ({href})").into();
    }
    text.into()
}

#[derive(Default)]
pub struct PointerInput {
    pub position: Option<(f64, f64)>,
    pub hovered: Option<NodeId>,
    pub pressed: Option<NodeId>,
}
impl PointerInput {
    /// Only a press over the hovered button affects its painted appearance.
    pub fn visual_state(&self) -> (Option<NodeId>, Option<NodeId>) {
        (
            self.hovered,
            self.pressed.filter(|id| Some(*id) == self.hovered),
        )
    }
    pub fn update_hit(&mut self, view: &View, engine: &Engine, scale: f64) -> bool {
        let before = self.visual_state();
        if self
            .pressed
            .is_some_and(|id| view.input.document_text != Some(id) && !engine.is_interactive(id))
        {
            self.pressed = None;
        }
        self.hovered = self.position.and_then(|p| view.hit_test(engine, p, scale));
        before != self.visual_state()
    }
    pub fn press(&mut self) {
        self.pressed = self.hovered;
    }
    pub fn release(&mut self) -> Option<NodeId> {
        self.pressed.take().filter(|id| Some(*id) == self.hovered)
    }
    pub fn clear(&mut self) -> bool {
        let changed = self.visual_state() != (None, None);
        *self = Self::default();
        changed
    }
}

#[cfg(test)]
mod structural_tests {
    use super::*;
    use json_browser_protocol::{Node, parse};
    use serde_json::json;

    fn demo() -> (Engine, View) {
        let mut engine = Engine::new(
            parse(
                include_str!("../../../examples/dynamic.json"),
                "dynamic.json",
            )
            .unwrap(),
        )
        .unwrap();
        let mut view = View::new(&mut engine).unwrap();
        view.sync(&mut engine, 720.0, 600.0).unwrap();
        (engine, view)
    }
    fn node(value: serde_json::Value) -> Node {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn image_completion_and_state_updates_keep_taffy_ids() {
        let mut engine = Engine::new(
            parse(
                &json!({"version":1,"title":"Image IDs","state":{"count":0},"root":{
                "type":"container","children":[
                    {"type":"image","source":"icon.png","width":32,"height":32},
                    {"type":"text","text":{"state":"count"}}
                ]}})
                .to_string(),
                "image IDs",
            )
            .unwrap(),
        )
        .unwrap();
        let mut view = View::new(&mut engine).unwrap();
        view.sync(&mut engine, 320.0, 160.0).unwrap();
        let ids = view.ids.clone();
        let metrics = view.metrics;
        let source = view.next_image(&engine).unwrap();
        view.images.finish(
            &source,
            Ok(crate::images::DecodedImage::Raster(std::sync::Arc::new(
                vello_cpu::Pixmap::new(2, 2),
            ))),
        );
        view.sync(&mut engine, 320.0, 160.0).unwrap();
        assert_eq!(view.ids, ids);
        assert_eq!(view.metrics, metrics);
        engine.write_state("count", json!(1)).unwrap();
        view.sync(&mut engine, 320.0, 160.0).unwrap();
        assert_eq!(view.ids, ids);
        assert_eq!(
            engine.metrics().bindings_recomputed_for_last_change.len(),
            1
        );
        assert_eq!(view.images.attempts, 1);
        let mut image_root = Engine::new(
            parse(
                &json!({"version":1,"title":"Image root","root":{
                    "type":"image","source":"icon.png","width":32,"height":24
                }})
                .to_string(),
                "image root",
            )
            .unwrap(),
        )
        .unwrap();
        let mut root_view = View::new(&mut image_root).unwrap();
        for width in [320.0, 16.0, 320.0] {
            root_view.sync(&mut image_root, width, 160.0).unwrap();
            let rect = root_view.rects[&image_root.root()];
            assert_eq!(rect.width(), f64::from(width.min(32.0)));
            assert_eq!(rect.height(), 24.0);
        }
    }

    #[test]
    fn kept_row_moves_as_one_item_then_wraps_its_label_at_the_available_width() {
        for align in ["top", "center", "bottom"] {
            let doc = json!({"version":1,"title":"Tools","root":{"type":"container","layout":{"direction":"row","gap":8,"padding":0,"alignItems":align},"children":[
                {"type":"button","id":"first","text":"Earlier control","onClick":{"action":"alert","message":"First"}},
                {"type":"container","id":"group","layout":{"direction":"row","gap":6,"padding":0,"keepTogether":true,"alignItems":align},"children":[
                    {"type":"image","id":"icon","source":"icon.png","width":24,"height":48},
                    {"type":"text","id":"label","text":"Review pending tasks"}
                ]}
            ]}});
            let mut engine = Engine::new(parse(&doc.to_string(), "tools").unwrap()).unwrap();
            let mut view = View::new(&mut engine).unwrap();
            let [first, group, icon, label] =
                ["first", "group", "icon", "label"].map(|s| engine.find(s).unwrap());
            let edge = |r: Rect| match align {
                "top" => r.y0,
                "center" => r.center().y,
                _ => r.y1,
            };
            view.sync(&mut engine, 700.0, 400.0).unwrap();
            let ids = view.ids.clone();
            let natural = view.rects[&group].width();
            let height = view.rects[&label].height();
            assert!((edge(view.rects[&first]) - edge(view.rects[&group])).abs() < 0.1);
            assert!((edge(view.rects[&icon]) - edge(view.rects[&label])).abs() < 0.1);
            let width = (view.rects[&first].width() + natural * 0.8).ceil() as f32;
            view.sync(&mut engine, width, 400.0).unwrap();
            assert!(view.rects[&group].y0 >= view.rects[&first].y1 + 7.9);
            assert!((view.rects[&group].width() - natural).abs() < 0.1);
            view.sync(&mut engine, 90.0, 400.0).unwrap();
            assert_eq!(view.ids, ids);
            assert_eq!(view.rects[&icon].width(), 24.0);
            assert!(view.rects[&label].height() > height);
            assert!(view.rects[&label].x0 >= view.rects[&icon].x1 + 5.9);
            assert!(view.rects[&label].x1 <= 90.1);
            assert!((edge(view.rects[&icon]) - edge(view.rects[&label])).abs() < 0.1);
        }
    }

    #[test]
    fn row_containers_wrap_without_losing_controls_or_column_height() {
        let mut engine = Engine::new(
            parse(
                include_str!("../tests/fixtures/wrapping-row.json"),
                "wrapping-row.json",
            )
            .unwrap(),
        )
        .unwrap();
        let mut view = View::new(&mut engine).unwrap();
        let original_ids = view.ids.clone();
        let copy = engine.find("copy").unwrap();
        let note = engine.find("note").unwrap();
        let row = engine.find("row").unwrap();
        let button = engine.find("button").unwrap();
        let footer = engine.find("footer").unwrap();
        let mut wide_height = 0.0;
        for width in [720.0, 320.0, 240.0, 160.0, 100.0, 80.0, 720.0] {
            view.sync(&mut engine, width, 3000.0).unwrap();
            let button_rect = view.rects[&button];
            assert!(
                button_rect.x1 <= f64::from(width - 20.0) + 0.01,
                "{width}: {button_rect:?}"
            );
            let details = view.rects[&engine.find("details").unwrap()];
            if width >= 240.0 {
                assert!(button_rect.x0 >= details.x1);
            } else {
                assert!(
                    button_rect.y0 >= details.y1 + 11.99,
                    "{width}: button must move to a new line"
                );
            }
            assert!(
                button_rect.width()
                    >= f64::from(
                        view.text(button).unwrap().paragraph.width() + BUTTON_PADDING * 2.0
                    ) - 0.01,
                "button text must fit its box: {width}: {button_rect:?}"
            );
            assert!(view.rects[&note].y0 >= view.rects[&copy].y1 + 7.99);
            assert!(view.rects[&row].y1 >= view.rects[&note].y1);
            assert!(view.rects[&footer].y0 >= view.rects[&row].y1 + 13.99);
            assert!(
                view.rects[&copy].height()
                    >= f64::from(view.text(copy).unwrap().paragraph.height()) - 0.01,
                "{width}: copy {:?}, paragraph height {}, wrap width {:?}",
                view.rects[&copy],
                view.text(copy).unwrap().paragraph.height(),
                view.text(copy).unwrap().wrap_width
            );
            if width == 720.0 {
                wide_height = view.rects[&copy].height();
            } else {
                assert!(view.rects[&copy].height() > wide_height);
            }
            let point = button_rect.center();
            assert_eq!(
                view.hit_test(&engine, (point.x, point.y), 1.0),
                Some(button)
            );
            assert_eq!(view.ids, original_ids);
            assert_eq!(view.text(copy).unwrap().shape_count, 1);
        }
        engine.write_state("copy", json!("Short text")).unwrap();
        view.sync(&mut engine, 320.0, 900.0).unwrap();
        assert!(view.rects[&button].x1 <= 300.01);
        assert_eq!(view.ids, original_ids);
        assert_eq!(view.text(copy).unwrap().shape_count, 2);
        assert_eq!(view.text(button).unwrap().shape_count, 1);
    }

    #[test]
    fn wrapping_rows_constrain_long_labels_and_survive_resize_and_structural_edits() {
        let mut engine = Engine::new(
            parse(
                include_str!("../tests/fixtures/wrapping-buttons.json"),
                "wrapping-buttons.json",
            )
            .unwrap(),
        )
        .unwrap();
        let mut view = View::new(&mut engine).unwrap();
        let original_ids = view.ids.clone();
        let buttons = ["one", "long", "three"].map(|name| engine.find(name).unwrap());
        let controls = engine.find("controls").unwrap();
        let footer = engine.find("footer").unwrap();
        let evaluations = engine.metrics().binding_evaluation_count;
        for width in [720.0, 320.0, 160.0, 120.0, 96.0, 720.0] {
            view.sync(&mut engine, width, 3000.0).unwrap();
            assert_contained(&engine, &view, width);
            for pair in buttons.windows(2) {
                let left = view.rects[&pair[0]];
                let right = view.rects[&pair[1]];
                if width == 720.0 {
                    assert!((left.y0 - right.y0).abs() < 0.01);
                    assert!(right.x0 >= left.x1 + 11.99);
                } else if width <= 160.0 {
                    assert!(right.y0 >= left.y1 + 11.99, "{width}: {left:?}, {right:?}");
                }
            }
            assert!(view.rects[&footer].y0 >= view.rects[&controls].y1 + 13.99);
            assert_eq!(view.ids, original_ids);
            for id in buttons {
                assert_eq!(view.text(id).unwrap().shape_count, 1);
            }
            assert_eq!(engine.metrics().binding_evaluation_count, evaluations);
        }

        view.sync(&mut engine, 160.0, 3000.0).unwrap();
        let before = view.rects.clone();
        let nested = engine.append_child(controls, node(json!({
            "type":"container", "layout":{"direction":"row","gap":16,"padding":4},
            "children":[
                {"type":"button","text":"Nested first","onClick":{"action":"add","path":"count","value":1}},
                {"type":"button","text":"Nested second","onClick":{"action":"add","path":"count","value":2}}
            ]
        }))).unwrap();
        view.sync(&mut engine, 160.0, 3000.0).unwrap();
        assert_contained(&engine, &view, 160.0);
        let children = &engine.node(nested).unwrap().children;
        assert!(view.rects[&children[1]].y0 >= view.rects[&children[0]].y1 + 15.99);
        for (id, layout_id) in &original_ids {
            assert_eq!(view.ids[id], *layout_id);
        }
        engine.remove_subtree(nested).unwrap();
        view.sync(&mut engine, 160.0, 3000.0).unwrap();
        assert_eq!(view.rects, before);
        assert_eq!(view.ids, original_ids);

        engine
            .write_state(
                "label",
                json!("AChangedAndEvenLongerButtonLabelWithoutSpaces"),
            )
            .unwrap();
        view.sync(&mut engine, 120.0, 3000.0).unwrap();
        assert_contained(&engine, &view, 120.0);
        assert_eq!(view.ids, original_ids);
        assert_eq!(view.text(buttons[1]).unwrap().shape_count, 2);
        assert_eq!(view.text(buttons[0]).unwrap().shape_count, 1);
        assert_eq!(view.text(buttons[2]).unwrap().shape_count, 1);
    }

    fn assert_contained(engine: &Engine, view: &View, width: f32) {
        for (id, node) in engine.nodes() {
            let rect = view.rects[&id];
            assert!(
                rect.x0 >= -0.01 && rect.x1 <= f64::from(width) + 0.01,
                "{width}: {:?}: {rect:?}",
                node.author_id
            );
            if let Some(text) = view.text(id) {
                let padding = if matches!(node.kind, Kind::Button(_)) {
                    2.0 * BUTTON_PADDING
                } else {
                    0.0
                };
                assert!(
                    f64::from(text.paragraph.width() + padding) <= rect.width() + 0.01,
                    "{width}: text wider than {:?}: {rect:?}",
                    node.author_id
                );
                assert!(
                    f64::from(text.paragraph.height() + padding) <= rect.height() + 0.01,
                    "text taller than {:?}: {rect:?}",
                    node.author_id
                );
            }
            if matches!(node.kind, Kind::Button(_)) {
                let center = rect.center();
                for scale in [1.0, 1.25, 2.0] {
                    assert_eq!(
                        view.hit_test(engine, (center.x * scale, center.y * scale), scale),
                        Some(id)
                    );
                }
            }
        }
    }

    #[test]
    fn structural_sync_preserves_layout_ids_shaping_and_releases_text_contexts() {
        let (mut engine, mut view) = demo();
        let ids = view.ids.clone();
        let shapes: Vec<_> = view
            .order
            .iter()
            .filter_map(|id| view.text(*id).map(|text| (*id, text.shape_count)))
            .collect();
        let footer = engine.find("static-label").unwrap();
        let before_y = view.rects[&footer].y0;
        engine.click(engine.find("append-button").unwrap()).unwrap();
        let card = engine.find("dynamic-card").unwrap();
        let label = engine.find("dynamic-label").unwrap();
        let button = engine.find("remove-button").unwrap();
        view.sync(&mut engine, 720.0, 600.0).unwrap();
        for (id, layout_id) in &ids {
            assert_eq!(view.ids[id], *layout_id);
        }
        for (id, count) in &shapes {
            assert_eq!(view.text(*id).unwrap().shape_count, *count);
        }
        assert_eq!(
            view.text(label).unwrap().shape_count,
            1,
            "new text is shaped once"
        );
        assert!(view.rects[&footer].y0 > before_y);
        assert_eq!(view.order.len(), engine.nodes().count());
        let point = view.rects[&button].center();
        let mut pointer = PointerInput {
            position: Some((point.x, point.y)),
            ..Default::default()
        };
        pointer.update_hit(&view, &engine, 1.0);
        pointer.press();
        assert_eq!(pointer.pressed, Some(button));
        let old_label_layout = view.ids[&label];
        let old_button_layout = view.ids[&button];
        engine.click(button).unwrap();
        view.sync(&mut engine, 720.0, 600.0).unwrap();
        pointer.update_hit(&view, &engine, 1.0);
        assert_eq!(
            pointer.pressed, None,
            "removed pressed IDs cannot activate a replacement"
        );
        assert_eq!(pointer.release(), None);
        assert!(view.tree.get_node_context(old_label_layout).is_none());
        assert!(view.tree.get_node_context(old_button_layout).is_none());
        for removed in [card, label, button] {
            assert!(!view.ids.contains_key(&removed));
            assert!(!view.rects.contains_key(&removed));
            assert!(!view.order.contains(&removed));
        }
        assert_eq!(view.rects[&footer].y0, before_y);
        for (id, layout_id) in ids {
            assert_eq!(view.ids[&id], layout_id);
        }
        for (id, count) in shapes {
            assert_eq!(view.text(id).unwrap().shape_count, count);
        }
    }

    #[test]
    fn batched_nested_append_remove_reappend_uses_only_final_live_nodes() {
        let (mut engine, mut view) = demo();
        let original = view.ids.clone();
        let parent = engine.find("cards").unwrap();
        let first = engine
            .append_child(parent, node(json!({"type":"container","children":[]})))
            .unwrap();
        let nested = engine
            .append_child(first, node(json!({"type":"text","text":{"state":"count"}})))
            .unwrap();
        view.sync(&mut engine, 720.0, 600.0).unwrap();
        assert_eq!(view.text(nested).unwrap().shape_count, 1);
        assert_eq!(view.order.iter().filter(|id| **id == nested).count(), 1);
        engine.remove_subtree(first).unwrap();
        let fleeting = engine
            .append_child(
                parent,
                node(json!({"id":"reused","type":"text","text":"gone before presentation"})),
            )
            .unwrap();
        engine.remove_subtree(fleeting).unwrap();
        let live = engine
            .append_child(
                parent,
                node(json!({"id":"reused","type":"text","text":{"state":"count"}})),
            )
            .unwrap();
        engine.write_state("count", json!(3)).unwrap();
        view.sync(&mut engine, 720.0, 600.0).unwrap();
        assert_eq!(view.text(live).unwrap().shape_count, 1);
        for id in [first, nested, fleeting] {
            assert!(!view.ids.contains_key(&id));
        }
        assert_eq!(view.ids.len(), engine.nodes().count());
        assert_eq!(view.order.len(), engine.nodes().count());
        for (id, layout_id) in original {
            assert_eq!(view.ids[&id], layout_id);
        }
        // Removing an ancestor with a newly appended child before presentation.
        let pending = engine
            .append_child(parent, node(json!({"type":"container","children":[]})))
            .unwrap();
        let child = engine
            .append_child(
                pending,
                node(json!({"type":"text","text":{"state":"count"}})),
            )
            .unwrap();
        engine.remove_subtree(parent).unwrap();
        view.sync(&mut engine, 720.0, 600.0).unwrap();
        assert!(!view.ids.contains_key(&parent));
        assert!(!view.ids.contains_key(&live));
        assert!(!view.ids.contains_key(&pending));
        assert!(!view.ids.contains_key(&child));
        assert_eq!(view.order.len(), engine.nodes().count());
    }
}
