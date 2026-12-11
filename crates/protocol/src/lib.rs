//! Strict, window-independent JSON v0 syntax and validation.
use serde::{Deserialize, Deserializer, de::Error as _};
use serde_json::{Map, Number, Value};
use std::{collections::HashSet, fmt};
mod collections;
mod component;
mod controls;
mod external;
mod fragments;
pub use external::ExternalTarget;
pub mod pilot;
pub use component::ComponentEvent;
pub use controls::{SelectOption, validate_number};
mod request;
mod section_links;
mod styles;
pub use collections::{Collection, ValidationContext, validate_insert, validate_item_write};
pub use request::{RequestAction, RequestMethod};

#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "styles::AuthoredDocument")]
pub struct Document {
    pub version: u32,
    pub title: String,
    pub section_link_warnings: Vec<String>,
    pub state: Map<String, Value>,
    pub persist: Vec<String>,
    pub collections: std::collections::HashMap<String, Collection>,
    pub fonts: std::collections::BTreeMap<String, String>,
    pub default_font_family: Option<String>,
    pub root: Node,
}

#[derive(Debug, Clone)]
pub enum Node {
    Checkbox {
        id: Option<String>,
        bindings: PropertyBindings,
        style: Style,
        label: String,
        value: Expr,
    },
    Select {
        id: Option<String>,
        bindings: PropertyBindings,
        style: Style,
        label: String,
        value: Expr,
        options: Vec<SelectOption>,
    },
    Image {
        id: Option<String>,
        bindings: PropertyBindings,
        style: Style,
        image: Image,
    },
    Repeat {
        id: Option<String>,
        bindings: PropertyBindings,
        layout: Layout,
        style: Style,
        collection: String,
        template: Box<Node>,
    },
    Container {
        destination: Option<LinkDestination>,
        heading_level: Option<u8>,
        label: Option<String>,
        id: Option<String>,
        bindings: PropertyBindings,
        layout: Layout,
        style: Style,
        children: Vec<Node>,
    },
    Text {
        heading_level: Option<u8>,
        id: Option<String>,
        bindings: PropertyBindings,
        text: Expr,
        style: Style,
    },
    Paragraph {
        id: Option<String>,
        bindings: PropertyBindings,
        style: Style,
        runs: Vec<ParagraphRun>,
    },
    Link {
        id: Option<String>,
        bindings: PropertyBindings,
        text: Expr,
        destination: LinkDestination,
        style: Style,
    },
    Button {
        id: Option<String>,
        bindings: PropertyBindings,
        text: Expr,
        style: Style,
        on_click: Action,
    },
    Input {
        numeric: bool,
        id: Option<String>,
        label: Option<String>,
        bindings: PropertyBindings,
        value: Expr,
        style: Style,
    },
    Textarea {
        id: Option<String>,
        label: Option<String>,
        bindings: PropertyBindings,
        value: Expr,
        style: Style,
    },
}

#[derive(Debug, Clone)]
pub enum LinkDestination {
    Document(String),
    Section(String),
    External(String),
}

#[derive(Debug, Clone)]
pub enum ParagraphRun {
    Text(String),
    Link {
        text: String,
        destination: LinkDestination,
    },
}

impl LinkDestination {
    fn take(fields: &mut Map<String, Value>) -> Result<Self, String> {
        let names = ["href", "target", "external"];
        let mut present = names.into_iter().filter(|name| fields.contains_key(*name));
        let Some(name) = present.next().filter(|_| present.next().is_none()) else {
            return Err("link: provide exactly one of href, target or external".into());
        };
        let Value::String(value) = fields.remove(name).unwrap() else {
            return Err(format!("{name}: expected a string"));
        };
        Ok(match name {
            "href" => Self::Document(value),
            "target" => Self::Section(value),
            _ => Self::External(value),
        })
    }

    fn validate(&self, path: &str) -> Result<(), Error> {
        match self {
            Self::Document(href) => validate_navigation_path(href)
                .map_err(|error| Error(format!("{path}.href: {error}"))),
            Self::External(value) => ExternalTarget::parse(value)
                .map(|_| ())
                .map_err(|error| Error(format!("{path}.external: {error}"))),
            Self::Section(id) if id.trim().is_empty() => {
                Err(Error(format!("{path}.target: expected a heading ID")))
            }
            Self::Section(_) => Ok(()),
        }
    }
}

impl<'de> Deserialize<'de> for ParagraphRun {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Value::deserialize(deserializer)? {
            Value::String(text) => Ok(Self::Text(text)),
            Value::Object(mut fields) => {
                let Some(Value::String(text)) = fields.remove("text") else {
                    return Err(D::Error::custom("text: expected a link label"));
                };
                let destination = LinkDestination::take(&mut fields).map_err(D::Error::custom)?;
                if let Some(key) = fields.keys().next() {
                    return Err(D::Error::custom(format!(
                        "{key}: unsupported inline link field"
                    )));
                }
                Ok(Self::Link { text, destination })
            }
            _ => Err(D::Error::custom("expected a string or inline link")),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Image {
    pub source: String,
    pub alt: Option<String>,
    pub width: f32,
    pub height: f32,
    pub fit: ImageFit,
    pub responsive: bool,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageFit {
    #[default]
    Contain,
    Cover,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropertyBindings {
    pub visible: Option<Expr>,
    pub enabled: Option<Expr>,
    pub color: Option<Expr>,
    pub background: Option<Expr>,
}

/// Characters accepted by the single-line input control.
pub fn is_input_character(character: char) -> bool {
    !character.is_control() && !matches!(character, '\u{2028}' | '\u{2029}')
}

/// Multiline values use LF exclusively; other control characters remain invalid.
pub fn is_textarea_character(character: char) -> bool {
    character == '\n' || is_input_character(character)
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::from_value(Value::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

impl Node {
    fn from_value(value: Value) -> Result<Self, String> {
        fn field<T: serde::de::DeserializeOwned>(
            o: &mut Map<String, Value>,
            key: &str,
        ) -> Result<T, String> {
            let value = o
                .remove(key)
                .ok_or_else(|| format!("{key}: missing required field"))?;
            serde_path_to_error::deserialize(value).map_err(|e| format!("{key}: {e}"))
        }
        fn node(value: Value) -> Result<Node, String> {
            let Value::Object(mut o) = value else {
                return Err("expected node object".into());
            };
            let kind: String = field(&mut o, "type")?;
            let group_link = kind == "link" && o.contains_key("children");
            if group_link && o.contains_key("text") {
                return Err("link: provide either text or children".into());
            }
            let allowed: &[&str] = match kind.as_str() {
                "image" => &[
                    "id",
                    "style",
                    "bindings",
                    "source",
                    "width",
                    "height",
                    "fit",
                    "alt",
                    "responsive",
                ],
                "repeat" => &[
                    "id",
                    "style",
                    "bindings",
                    "layout",
                    "collection",
                    "template",
                ],
                "container" => &[
                    "id",
                    "style",
                    "bindings",
                    "layout",
                    "children",
                    "headingLevel",
                    "label",
                ],
                "text" => &["id", "style", "bindings", "text", "headingLevel"],
                "paragraph" => &["id", "style", "bindings", "runs"],
                "link" if group_link => &[
                    "id", "style", "bindings", "label", "layout", "children", "href", "target",
                    "external",
                ],
                "link" => &[
                    "id", "style", "bindings", "text", "href", "target", "external",
                ],
                "button" => &["id", "style", "bindings", "text", "onClick"],
                "disclosure" => &[
                    "id", "style", "bindings", "summary", "open", "layout", "children",
                ],
                "input" | "number" | "textarea" => &["id", "style", "bindings", "value", "label"],
                "checkbox" => &["id", "style", "bindings", "label", "value"],
                "select" => &["id", "style", "bindings", "label", "value", "options"],
                "fragment" => return Err("use: unknown fragment or nested fragment use".into()),
                _ => return Err(format!("type: unsupported node type {kind:?}")),
            };
            if let Some(key) = o.keys().find(|key| !allowed.contains(&key.as_str())) {
                return Err(format!("{key}: unsupported field for {kind}"));
            }
            let heading_level = o
                .contains_key("headingLevel")
                .then(|| field(&mut o, "headingLevel"))
                .transpose()?;
            let id = if o.contains_key("id") {
                field(&mut o, "id")?
            } else {
                None
            };
            let style = if o.contains_key("style") {
                field(&mut o, "style")?
            } else {
                Style::default()
            };
            let mut bindings: PropertyBindings = if o.contains_key("bindings") {
                field(&mut o, "bindings")?
            } else {
                PropertyBindings::default()
            };
            match kind.as_str() {
                "checkbox" => Ok(Node::Checkbox {
                    id,
                    bindings,
                    style,
                    label: field(&mut o, "label")?,
                    value: field(&mut o, "value")?,
                }),
                "select" => Ok(Node::Select {
                    id,
                    bindings,
                    style,
                    label: field(&mut o, "label")?,
                    value: field(&mut o, "value")?,
                    options: field(&mut o, "options")?,
                }),
                "image" => Ok(Node::Image {
                    id,
                    bindings,
                    style,
                    image: Image {
                        source: field(&mut o, "source")?,
                        alt: o
                            .remove("alt")
                            .map(serde_json::from_value)
                            .transpose()
                            .map_err(|e| format!("alt: {e}"))?,
                        width: field(&mut o, "width")?,
                        height: field(&mut o, "height")?,
                        responsive: if o.contains_key("responsive") {
                            field(&mut o, "responsive")?
                        } else {
                            false
                        },
                        fit: if o.contains_key("fit") {
                            field(&mut o, "fit")?
                        } else {
                            ImageFit::default()
                        },
                    },
                }),
                "repeat" => Ok(Node::Repeat {
                    id,
                    bindings,
                    style,
                    layout: o
                        .remove("layout")
                        .map(serde_json::from_value)
                        .transpose()
                        .map_err(|e| format!("layout: {e}"))?
                        .unwrap_or_default(),
                    collection: field(&mut o, "collection")?,
                    template: Box::new(
                        node(
                            o.remove("template")
                                .ok_or("template: missing required field")?,
                        )
                        .map_err(|e| format!("template.{e}"))?,
                    ),
                }),
                "container" | "disclosure" | "link" if kind != "link" || group_link => {
                    let layout = if o.contains_key("layout") {
                        field(&mut o, "layout")?
                    } else {
                        Layout::default()
                    };
                    let children: Vec<Value> = field(&mut o, "children")?;
                    let children = children
                        .into_iter()
                        .enumerate()
                        .map(|(i, v)| node(v).map_err(|e| format!("children[{i}].{e}")))
                        .collect::<Result<_, _>>()?;
                    if kind == "disclosure" {
                        let summary: String = field(&mut o, "summary")?;
                        if summary.trim().is_empty() || !summary.chars().all(is_input_character) {
                            return Err("summary: expected nonempty single-line text".into());
                        }
                        let open = if o.contains_key("open") {
                            field(&mut o, "open")?
                        } else {
                            false
                        };
                        let visible = bindings.visible.take();
                        let header = Node::Button {
                            id: None,
                            bindings,
                            style,
                            text: Expr::String(disclosure_text(&summary, open)),
                            on_click: Action::ToggleDisclosure { summary },
                        };
                        let body = Node::Container {
                            destination: None,
                            heading_level: None,
                            label: None,
                            id: None,
                            bindings: PropertyBindings {
                                visible: Some(Expr::Bool(open)),
                                ..Default::default()
                            },
                            style: Style::default(),
                            layout,
                            children,
                        };
                        return Ok(Node::Container {
                            destination: None,
                            heading_level: None,
                            label: None,
                            id,
                            bindings: PropertyBindings {
                                visible,
                                ..Default::default()
                            },
                            layout: Layout::default(),
                            style: Style::default(),
                            children: vec![header, body],
                        });
                    }
                    Ok(Node::Container {
                        destination: group_link
                            .then(|| LinkDestination::take(&mut o))
                            .transpose()?,
                        heading_level,
                        label: o
                            .contains_key("label")
                            .then(|| field(&mut o, "label"))
                            .transpose()?,
                        id,
                        bindings,
                        layout,
                        style,
                        children,
                    })
                }
                "text" => Ok(Node::Text {
                    heading_level,
                    id,
                    bindings,
                    text: field(&mut o, "text")?,
                    style,
                }),
                "paragraph" => Ok(Node::Paragraph {
                    id,
                    style,
                    bindings,
                    runs: field(&mut o, "runs")?,
                }),
                "link" => Ok(Node::Link {
                    id,
                    bindings,
                    text: field(&mut o, "text")?,
                    destination: LinkDestination::take(&mut o)?,
                    style,
                }),
                "input" | "number" => Ok(Node::Input {
                    numeric: kind == "number",
                    id,
                    label: o
                        .remove("label")
                        .map(serde_json::from_value)
                        .transpose()
                        .map_err(|e| format!("label: {e}"))?,
                    bindings,
                    value: field(&mut o, "value")?,
                    style,
                }),
                "textarea" => Ok(Node::Textarea {
                    id,
                    label: o
                        .remove("label")
                        .map(serde_json::from_value)
                        .transpose()
                        .map_err(|e| format!("label: {e}"))?,
                    bindings,
                    value: field(&mut o, "value")?,
                    style,
                }),
                _ => Ok(Node::Button {
                    id,
                    bindings,
                    text: field(&mut o, "text")?,
                    style,
                    on_click: field(&mut o, "onClick")?,
                }),
            }
        }
        node(value)
    }
}

impl Node {
    pub fn heading_level(&self) -> Option<u8> {
        match self {
            Self::Text { heading_level, .. } | Self::Container { heading_level, .. } => {
                *heading_level
            }
            _ => None,
        }
    }
    /// Also used before appending a subtree to an existing group link.
    pub fn validate_link_content(&self, path: &str) -> Result<(), Error> {
        match self {
            Self::Text { .. } | Self::Image { .. } => Ok(()),
            Self::Paragraph { runs, .. } => {
                if let Some(i) = runs
                    .iter()
                    .position(|run| matches!(run, ParagraphRun::Link { .. }))
                {
                    return Err(Error(format!(
                        "{path}.runs[{i}]: interactive content inside a link"
                    )));
                }
                Ok(())
            }
            Self::Container {
                destination: None,
                children,
                ..
            } => {
                if matches!(
                    children.first(),
                    Some(Self::Button {
                        on_click: Action::ToggleDisclosure { .. },
                        ..
                    })
                ) {
                    return Err(Error(format!("{path}: disclosure inside a link")));
                }
                for (i, child) in children.iter().enumerate() {
                    child.validate_link_content(&format!("{path}.children[{i}]"))?;
                }
                Ok(())
            }
            Self::Repeat { template, .. } => {
                template.validate_link_content(&format!("{path}.template"))
            }
            _ => Err(Error(format!("{path}: interactive content inside a link"))),
        }
    }
    pub fn accessibility_label(&self) -> Option<&str> {
        match self {
            Self::Container { label, .. }
            | Self::Input { label, .. }
            | Self::Textarea { label, .. } => label.as_deref(),
            _ => None,
        }
    }
    /// Persistent declarations never include request feedback or runtime work.
    pub fn validate_persistence(&self, keys: &HashSet<String>) -> Result<(), Error> {
        match self {
            Self::Button { on_click, .. } => match on_click.underlying() {
                Action::Request(request)
                    if keys.contains(&request.loading) || keys.contains(&request.error) =>
                {
                    return Err(Error(
                        "persist: request loading/error keys cannot be persisted".into(),
                    ));
                }
                Action::ResetPersisted if keys.is_empty() => {
                    return Err(Error(
                        "resetpersisted: requires a nonempty persist declaration".into(),
                    ));
                }
                Action::Append { node, .. } => node.validate_persistence(keys)?,
                _ => {}
            },
            Self::Container { children, .. } => {
                for child in children {
                    child.validate_persistence(keys)?;
                }
            }
            Self::Repeat { template, .. } => template.validate_persistence(keys)?,
            _ => {}
        }
        Ok(())
    }
    /// Host-selected logical module only; inspect hidden nodes and action templates
    /// without evaluating bindings or allocating runtime nodes.
    pub fn validate_calculation_module(&self, module: Option<&str>) -> Result<(), Error> {
        match self {
            Self::Button { on_click, .. } => match on_click.underlying() {
                Action::Ex1Calculate {
                    module: requested, ..
                } if module != Some(requested.as_str()) => {
                    return Err(Error(format!(
                        "ex1calculate: module {requested:?} has no host authorization"
                    )));
                }
                Action::Append { node, .. } => node.validate_calculation_module(module)?,
                _ => {}
            },
            Self::Container { children, .. } => {
                for child in children {
                    child.validate_calculation_module(module)?;
                }
            }
            Self::Repeat { template, .. } => template.validate_calculation_module(module)?,
            _ => {}
        }
        Ok(())
    }
    pub fn bindings(&self) -> &PropertyBindings {
        match self {
            Self::Image { bindings, .. }
            | Self::Repeat { bindings, .. }
            | Self::Container { bindings, .. }
            | Self::Text { bindings, .. }
            | Self::Paragraph { bindings, .. }
            | Self::Link { bindings, .. }
            | Self::Button { bindings, .. }
            | Self::Input { bindings, .. }
            | Self::Textarea { bindings, .. }
            | Self::Checkbox { bindings, .. }
            | Self::Select { bindings, .. } => bindings,
        }
    }
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Image { id, .. }
            | Self::Repeat { id, .. }
            | Self::Container { id, .. }
            | Self::Text { id, .. }
            | Self::Paragraph { id, .. }
            | Self::Link { id, .. }
            | Self::Button { id, .. }
            | Self::Input { id, .. }
            | Self::Textarea { id, .. }
            | Self::Checkbox { id, .. }
            | Self::Select { id, .. } => id.as_deref(),
        }
    }
    pub fn style(&self) -> &Style {
        match self {
            Self::Image { style, .. }
            | Self::Repeat { style, .. }
            | Self::Container { style, .. }
            | Self::Text { style, .. }
            | Self::Paragraph { style, .. }
            | Self::Link { style, .. }
            | Self::Button { style, .. }
            | Self::Input { style, .. }
            | Self::Textarea { style, .. }
            | Self::Checkbox { style, .. }
            | Self::Select { style, .. } => style,
        }
    }
    /// Validate a candidate subtree without treating action payloads as live IDs.
    pub fn validate(&self, state: &Map<String, Value>) -> Result<HashSet<String>, Error> {
        let mut ids = HashSet::new();
        validate_node(self, "node", &ValidationContext::scalar(state), &mut ids)?;
        Ok(ids)
    }
    pub fn validate_in(&self, context: &ValidationContext<'_>) -> Result<HashSet<String>, Error> {
        let mut ids = HashSet::new();
        validate_node(self, "node", context, &mut ids)?;
        Ok(ids)
    }
}

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Row,
    Grid,
    #[default]
    Column,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RowAlignment {
    Top,
    Center,
    Bottom,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Layout {
    #[serde(default)]
    pub direction: Direction,
    #[serde(default)]
    pub gap: f32,
    #[serde(default)]
    pub padding: f32,
    pub max_width: Option<f32>,
    pub columns: Option<Vec<f32>>,
    pub stack_at: Option<f32>,
    #[serde(default)]
    pub keep_together: bool,
    pub align_items: Option<RowAlignment>,
}

impl Layout {
    fn validate(&self, path: &str) -> Result<(), Error> {
        for (name, value) in [("gap", self.gap), ("padding", self.padding)] {
            if !value.is_finite() || value < 0.0 {
                return Err(Error(format!(
                    "{path}.{name}: expected nonnegative finite value"
                )));
            }
        }
        for (name, value) in [("maxWidth", self.max_width), ("stackAt", self.stack_at)] {
            if value.is_some_and(|v| !v.is_finite() || v <= 0.0) {
                return Err(Error(format!(
                    "{path}.{name}: expected positive finite value"
                )));
            }
        }
        if self.direction != Direction::Row && (self.keep_together || self.align_items.is_some()) {
            return Err(Error(format!(
                "{path}: keepTogether and alignItems require row direction"
            )));
        }
        if self.direction == Direction::Grid {
            if !self.columns.as_ref().is_some_and(|c| {
                (1..=16).contains(&c.len()) && c.iter().all(|w| w.is_finite() && *w > 0.0)
            }) {
                return Err(Error(format!(
                    "{path}.columns: expected 1 to 16 positive finite grid weights"
                )));
            }
        } else if self.columns.is_some() || self.stack_at.is_some() {
            return Err(Error(format!(
                "{path}: columns and stackAt require grid direction"
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Style {
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    pub fluid_font_size: Option<FluidFontSize>,
    pub font_family: Option<String>,
    pub font_weight: Option<u16>,
    pub line_height: Option<f32>,
    pub letter_spacing: Option<LetterSpacing>,
    pub color: Option<Color>,
    pub background: Option<Color>,
}
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum LetterSpacing {
    Pixels(f32),
    Em { em: f32 },
}

impl LetterSpacing {
    pub fn at(self, font_size: f32) -> f32 {
        match self {
            Self::Pixels(value) => value,
            Self::Em { em } => em * font_size,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum FluidFontSize {
    Single(FontSizeRange),
    ByWidth(Vec<FontSizeRange>),
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FontSizeRange {
    pub up_to: Option<f32>,
    pub min: f32,
    pub max: f32,
    pub viewport_percent: f32,
}

impl FluidFontSize {
    fn ranges(&self) -> &[FontSizeRange] {
        match self {
            Self::Single(range) => std::slice::from_ref(range),
            Self::ByWidth(ranges) => ranges,
        }
    }

    fn validate(&self) -> Result<f32, &'static str> {
        let ranges = self.ranges();
        if !(1..=16).contains(&ranges.len()) {
            return Err("fluidFontSize: expected 1 to 16 size ranges");
        }
        let mut previous = 0.0;
        let mut maximum = 0.0_f32;
        for (index, range) in ranges.iter().enumerate() {
            if !range.min.is_finite()
                || range.min <= 0.0
                || !range.max.is_finite()
                || range.max < range.min
                || !range.viewport_percent.is_finite()
                || range.viewport_percent <= 0.0
            {
                return Err(
                    "fluidFontSize: expected positive finite min, max and viewportPercent, with min <= max",
                );
            }
            if range.up_to.is_none() != (index + 1 == ranges.len())
                || range
                    .up_to
                    .is_some_and(|at| !at.is_finite() || at <= previous)
            {
                return Err(
                    "fluidFontSize: upTo widths must increase and the last range must omit upTo",
                );
            }
            previous = range.up_to.unwrap_or(previous);
            maximum = maximum.max(range.max);
        }
        Ok(maximum)
    }

    pub fn at(&self, width: f32) -> f32 {
        let range = self
            .ranges()
            .iter()
            .find(|r| r.up_to.is_none_or(|at| width <= at))
            .expect("validated size ranges");
        (width * (range.viewport_percent / 100.0)).clamp(range.min, range.max)
    }
}

fn default_font_size() -> f32 {
    16.0
}
impl Default for Style {
    fn default() -> Self {
        Self {
            font_size: default_font_size(),
            fluid_font_size: None,
            font_family: None,
            font_weight: None,
            line_height: None,
            letter_spacing: None,
            color: None,
            background: None,
        }
    }
}

impl Style {
    fn validate(&self) -> Result<(), &'static str> {
        if !self.font_size.is_finite() || self.font_size <= 0.0 {
            return Err("fontSize: expected positive finite size");
        }
        if self
            .font_family
            .as_deref()
            .is_some_and(|s| !valid_family(s))
        {
            return Err(
                "fontFamily: expected a nonempty single-line family name of at most 128 bytes",
            );
        }
        if self.font_weight.is_some_and(|w| !(1..=1000).contains(&w)) {
            return Err("fontWeight: expected an integer from 1 to 1000");
        }
        let max_font_size = match &self.fluid_font_size {
            Some(size) => size.validate()?,
            None => self.font_size,
        };
        if self
            .line_height
            .is_some_and(|h| !h.is_finite() || h <= 0.0 || !(h * max_font_size).is_finite())
        {
            return Err("lineHeight: expected a positive finite font-size multiplier");
        }
        if self
            .letter_spacing
            .is_some_and(|s| !s.at(max_font_size).is_finite())
        {
            return Err("letterSpacing: expected finite logical pixels or em spacing");
        }
        Ok(())
    }
}

fn valid_family(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && s.len() <= 128 && !s.chars().any(char::is_control)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(pub [u8; 3]);
impl Color {
    pub fn parse(text: &str) -> Result<Self, Error> {
        if text.len() != 7
            || !text.starts_with('#')
            || !text.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
        {
            return Err(Error("expected color #RRGGBB".into()));
        }
        let rgb = u32::from_str_radix(&text[1..], 16).map_err(|e| Error(e.to_string()))?;
        Ok(Self([(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8]))
    }
}
impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).map_err(D::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    String(String),
    Number(Number),
    Bool(bool),
    State(String),
    Item(String),
    Count {
        collection: String,
        field: Option<String>,
    },
    Any {
        collection: String,
        field: Option<String>,
    },
    Equal(Box<Expr>, Box<Expr>),
    Nonblank(Box<Expr>),
    Has {
        collection: String,
        key: Box<Expr>,
    },
    Concat(Vec<Expr>),
    If {
        condition: Box<Expr>,
        then_value: Box<Expr>,
        else_value: Box<Expr>,
    },
}
impl<'de> Deserialize<'de> for Expr {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        fn convert(value: Value) -> Result<Expr, String> {
            match value {
                Value::String(s) => Ok(Expr::String(s)),
                Value::Number(n) => Ok(Expr::Number(n)),
                Value::Bool(b) => Ok(Expr::Bool(b)),
                Value::Object(mut o) if o.len() == 1 => {
                    if let Some(Value::String(key)) = o.remove("state") && !key.is_empty() { return Ok(Expr::State(key)); }
                    if let Some(Value::String(field)) = o.remove("item") && !field.is_empty() { return Ok(Expr::Item(field)); }
                    Err("expected a nonempty state or item reference".into())
                },
                Value::Array(a) if matches!(a.first().and_then(Value::as_str), Some("any" | "count")) => {
                    let op = a[0].as_str().unwrap();
                    if !(2..=3).contains(&a.len()) { return Err(format!("{op}: expected collection and optional boolean field")); }
                    let collection = a[1].as_str().filter(|s| !s.is_empty()).ok_or_else(|| format!("{op}: expected collection name"))?.into();
                    let field = a.get(2).map(|v| v.as_str().filter(|s| !s.is_empty()).map(str::to_owned).ok_or_else(|| format!("{op}: expected field name"))).transpose()?;
                    Ok(if op == "any" { Expr::Any { collection, field } } else { Expr::Count { collection, field } })
                },
                Value::Array(a) if a.first() == Some(&Value::String("eq".into())) => {
                    if a.len() != 3 { return Err("eq: expected two scalar expressions".into()); }
                    Ok(Expr::Equal(Box::new(convert(a[1].clone())?), Box::new(convert(a[2].clone())?)))
                },
                Value::Array(mut a) if a.first().and_then(Value::as_str) == Some("nonblank") => {
                    if a.len() != 2 { return Err("nonblank: expected one string expression".into()); }
                    Ok(Expr::Nonblank(Box::new(convert(a.pop().unwrap())?)))
                }
                Value::Array(a) if a.first() == Some(&Value::String("has".into())) => {
                    if a.len() != 3 { return Err("has: expected collection and string key expression".into()); }
                    let collection = a[1].as_str().filter(|s| !s.is_empty()).ok_or("has: expected collection name")?.into();
                    Ok(Expr::Has { collection, key: Box::new(convert(a[2].clone())?) })
                },
                Value::Array(mut a) if a.first() == Some(&Value::String("concat".into())) => {
                    a.remove(0);
                    a.into_iter()
                        .enumerate()
                        .map(|(i, v)| convert(v).map_err(|e| format!("concat[{}]: {e}", i + 1)))
                        .collect::<Result<Vec<_>, _>>()
                        .map(Expr::Concat)
                }
                Value::Array(a) if a.first() == Some(&Value::String("if".into())) => {
                    if a.len() != 4 { return Err("if: expected exactly condition, then and else expressions".into()); }
                    let mut args = a.into_iter().skip(1);
                    Ok(Expr::If {
                        condition: Box::new(convert(args.next().unwrap()).map_err(|e| format!("if[1]: {e}"))?),
                        then_value: Box::new(convert(args.next().unwrap()).map_err(|e| format!("if[2]: {e}"))?),
                        else_value: Box::new(convert(args.next().unwrap()).map_err(|e| format!("if[3]: {e}"))?),
                    })
                }
                _ => Err("expected string/number/bool, state read, [\"concat\", ...] or [\"if\", condition, then, else]".into()),
            }
        }
        convert(Value::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

impl Expr {
    fn matches_type(&self, context: &ValidationContext<'_>, expected: &Value) -> bool {
        match self {
            Self::String(_) | Self::Concat(_) => expected.is_string(),
            Self::Number(_) | Self::Count { .. } => expected.is_number(),
            Self::Bool(_)
            | Self::Equal(..)
            | Self::Nonblank(_)
            | Self::Any { .. }
            | Self::Has { .. } => expected.is_boolean(),
            Self::Item(field) => context
                .item_value(field)
                .is_some_and(|value| same_scalar_type(value, expected)),
            Self::State(key) => context
                .state
                .get(key)
                .is_some_and(|value| same_scalar_type(value, expected)),
            Self::If {
                then_value,
                else_value,
                ..
            } => {
                then_value.matches_type(context, expected)
                    && else_value.matches_type(context, expected)
            }
        }
    }
    /// Preflight assignments from both JSON documents and direct engine callers.
    pub fn validate_write(&self, key: &str, state: &Map<String, Value>) -> Result<(), Error> {
        validate_assignment(self, key, "set", &ValidationContext::scalar(state))
    }
    pub fn validate_write_in(
        &self,
        key: &str,
        context: &ValidationContext<'_>,
    ) -> Result<(), Error> {
        validate_assignment(self, key, "set", context)
    }
}
pub fn same_scalar_type(left: &Value, right: &Value) -> bool {
    left.is_string() && right.is_string()
        || left.is_number() && right.is_number()
        || left.is_boolean() && right.is_boolean()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MoveDirection {
    Up,
    Down,
}

impl MoveDirection {
    pub fn destination(&self, index: usize, len: usize) -> Option<usize> {
        match self {
            Self::Up if index < len => index.checked_sub(1),
            Self::Down => index.checked_add(1).filter(|next| *next < len),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    #[default]
    Ascending,
    Descending,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub enum Action {
    #[serde(skip)]
    ToggleDisclosure {
        summary: String,
    },
    #[serde(skip)]
    PilotEmit,
    Ex2Emit {
        event: ComponentEvent,
    },
    ResetPersisted,
    Focus {
        target: String,
    },
    CopyText {
        text: Expr,
    },
    SetMany {
        values: std::collections::BTreeMap<String, Expr>,
    },
    AddItem {
        path: String,
        value: Number,
    },
    ResetItem {
        path: String,
    },
    DuplicateItem {},
    MoveItem {
        direction: MoveDirection,
    },
    SortItems {
        collection: String,
        field: String,
        #[serde(default)]
        order: SortOrder,
    },
    SetAll {
        collection: String,
        field: String,
        value: Expr,
    },
    RemoveBy {
        collection: String,
        field: String,
        value: Expr,
    },
    Confirm {
        message: Expr,
        #[serde(rename = "previewLabel")]
        preview_label: Option<String>,
        then: Box<Action>,
    },
    Alert {
        message: Expr,
    },
    Request(Box<RequestAction>),
    Ex1Calculate {
        module: String,
        inputs: [Expr; 2],
        output: String,
    },
    Navigate {
        path: String,
    },
    Insert {
        collection: String,
        value: std::collections::BTreeMap<String, Expr>,
        #[serde(default, rename = "resetState")]
        reset_state: Vec<String>,
    },
    SetItem {
        path: String,
        value: Expr,
    },
    ToggleItem {
        path: String,
    },
    RemoveItem,
    Add {
        path: String,
        value: Number,
    },
    Set {
        path: String,
        value: Expr,
    },
    Toggle {
        path: String,
    },
    Append {
        parent: String,
        node: Box<Node>,
    },
    Remove {
        target: String,
    },
}

pub fn disclosure_text(summary: &str, open: bool) -> String {
    format!("{}   {summary}", if open { "−" } else { "+" })
}

impl Action {
    /// The action whose existing scope and host authorization rules apply after confirmation.
    pub fn underlying(&self) -> &Action {
        match self {
            Self::Confirm { then, .. } => then.underlying(),
            action => action,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Error(pub String);

/// Navigation syntax only. Source-specific access checks belong to the browser.
pub fn validate_navigation_path(path: &str) -> Result<(), Error> {
    if path.trim().is_empty() || path.chars().any(|character| !is_input_character(character)) {
        return Err(Error(
            "expected a nonempty document path or HTTPS URL without control characters".into(),
        ));
    }
    if path
        .get(..8)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("https://"))
    {
        let url = url::Url::parse(path).map_err(|e| Error(format!("invalid HTTPS URL: {e}")))?;
        if url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
            || path.contains('\\')
            || path.trim() != path
        {
            return Err(Error("HTTPS URLs require a host and cannot contain credentials, fragments, backslashes or surrounding whitespace".into()));
        }
        return Ok(());
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && matches!(bytes[0], b'/' | b'\\') && matches!(bytes[1], b'/' | b'\\') {
        return Err(Error("network-share paths are unsupported".into()));
    }
    if path.contains(':') {
        let drive_absolute = bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && matches!(bytes[2], b'/' | b'\\')
            && !path[2..].contains(':');
        if !drive_absolute {
            return Err(Error(
                "expected a local path or HTTPS URL; other schemes and drive-relative paths are unsupported"
                    .into(),
            ));
        }
    }
    Ok(())
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}

pub fn parse(json: &str, filename: &str) -> Result<Document, Error> {
    let mut de = serde_json::Deserializer::from_str(json);
    let doc: Document =
        serde_path_to_error::deserialize(&mut de).map_err(|e| Error(format!("{filename}: {e}")))?;
    de.end().map_err(|e| Error(format!("{filename}: {e}")))?;
    Ok(doc)
}

impl Document {
    pub fn validate(&self) -> Result<(), Error> {
        if self.version != 1 {
            return Err(Error("version: only version 1 is supported".into()));
        }
        if self.fonts.len() > 8 {
            return Err(Error("fonts: expected at most eight font families".into()));
        }
        if self
            .default_font_family
            .as_deref()
            .is_some_and(|s| !valid_family(s))
        {
            return Err(Error("defaultFontFamily: expected a nonempty single-line family name of at most 128 bytes".into()));
        }
        let mut families = HashSet::new();
        for (family, path) in &self.fonts {
            if !valid_family(family) || !families.insert(family.to_lowercase()) {
                return Err(Error(format!(
                    "fonts[{family:?}]: invalid or duplicate family name"
                )));
            }
            if path.len() > 1024
                || path.contains([':', '\\'])
                || path.chars().any(char::is_control)
                || path.split('/').any(|part| matches!(part, "" | "." | ".."))
                || !path.rsplit_once('.').is_some_and(|(_, ext)| {
                    ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf")
                })
            {
                return Err(Error(format!(
                    "fonts[{family:?}]: expected a relative .ttf or .otf path inside the document directory"
                )));
            }
        }
        let keys: HashSet<_> = self.persist.iter().cloned().collect();
        if self.persist.len() > 64
            || keys.len() != self.persist.len()
            || keys.iter().any(|key| !self.state.contains_key(key))
        {
            return Err(Error(
                "persist: expected at most 64 unique existing state keys".into(),
            ));
        }
        self.root.validate_persistence(&keys)?;
        for (key, value) in &self.state {
            if let Some(collection) = self.collections.get(key) {
                collection.validate(value, &format!("state.{key}"))?;
                continue;
            }
            if key.is_empty()
                || !matches!(value, Value::String(_) | Value::Number(_) | Value::Bool(_))
            {
                return Err(Error(format!(
                    "state.{key}: v0 requires nonempty flat keys with string/number/bool values"
                )));
            }
        }
        for key in self.collections.keys() {
            if key.is_empty() || !self.state.contains_key(key) {
                return Err(Error(format!(
                    "collections.{key}: requires an existing state array"
                )));
            }
        }
        validate_node(
            &self.root,
            "root",
            &ValidationContext::new(&self.state, &self.collections),
            &mut HashSet::new(),
        )
    }
}
fn validate_node(
    node: &Node,
    path: &str,
    context: &ValidationContext<'_>,
    ids: &mut HashSet<String>,
) -> Result<(), Error> {
    if let Some(id) = node.id()
        && (id.is_empty() || !ids.insert(id.into()))
    {
        return Err(Error(format!(
            "{path}.id: empty or duplicate author ID {id:?}"
        )));
    }
    node.style()
        .validate()
        .map_err(|e| Error(format!("{path}.style.{e}")))?;
    if node.style().fluid_font_size.is_some()
        && !matches!(node, Node::Text { .. } | Node::Paragraph { .. })
    {
        return Err(Error(format!(
            "{path}.style.fluidFontSize: supported on text elements"
        )));
    }
    if node
        .heading_level()
        .is_some_and(|level| !(1..=6).contains(&level))
    {
        return Err(Error(format!(
            "{path}.headingLevel: expected an integer from 1 to 6"
        )));
    }
    if let Node::Container {
        destination: None,
        heading_level,
        label,
        ..
    } = node
        && heading_level.is_some() != label.is_some()
    {
        return Err(Error(format!(
            "{path}.label: a heading container requires both headingLevel and label"
        )));
    }
    let bindings = node.bindings();
    let label = match node {
        Node::Image { image, .. } => image.alt.as_deref(),
        _ => node.accessibility_label(),
    };
    if let Some(label) = label
        && (label.trim().is_empty() || label.len() > 256 || !label.chars().all(is_input_character))
    {
        return Err(Error(format!(
            "{path}: accessibility label/alt must be nonempty single-line text, at most 256 bytes"
        )));
    }
    if bindings.enabled.is_some()
        && !matches!(
            node,
            Node::Button { .. }
                | Node::Link { .. }
                | Node::Container {
                    destination: Some(_),
                    ..
                }
                | Node::Input { .. }
                | Node::Textarea { .. }
                | Node::Checkbox { .. }
                | Node::Select { .. }
        )
    {
        return Err(Error(format!(
            "{path}.bindings.enabled: supported only on interactive controls"
        )));
    }
    for (name, expr) in [
        ("visible", &bindings.visible),
        ("enabled", &bindings.enabled),
    ] {
        if let Some(expr) = expr {
            validate_expr(expr, &format!("{path}.bindings.{name}"), context)?;
            if !expr.matches_type(context, &Value::Bool(true)) {
                return Err(Error(format!(
                    "{path}.bindings.{name}: expected a boolean expression"
                )));
            }
        }
    }
    for (name, expr) in [
        ("color", &bindings.color),
        ("background", &bindings.background),
    ] {
        if let Some(expr) = expr {
            validate_color_binding(expr, &format!("{path}.bindings.{name}"), context)?;
        }
    }
    match node {
        Node::Checkbox { label, value, .. } => {
            controls::validate(label, value, None, context, path)?
        }
        Node::Select {
            label,
            value,
            options,
            ..
        } => controls::validate(label, value, Some(options), context, path)?,
        Node::Image { image, .. } => {
            if image.source.len() > 4096 {
                return Err(Error(format!("{path}.source: exceeds 4096 bytes")));
            }
            validate_navigation_path(&image.source)
                .map_err(|error| Error(format!("{path}.source: {error}")))?;
            if image.responsive
                && (!(image.width / image.height).is_finite()
                    || !(image.height / image.width).is_finite())
            {
                return Err(Error(format!(
                    "{path}: responsive image dimensions must produce a finite aspect ratio"
                )));
            }
            for (name, value) in [("width", image.width), ("height", image.height)] {
                if !value.is_finite() || value <= 0.0 || value > 16384.0 {
                    return Err(Error(format!(
                        "{path}.{name}: expected a positive finite size <= 16384"
                    )));
                }
            }
        }
        Node::Repeat {
            layout,
            collection,
            template,
            ..
        } => {
            if context.item.is_some() {
                return Err(Error(format!("{path}: nested repeat is unsupported")));
            }
            layout.validate(&format!("{path}.layout"))?;
            let item = context.collection(collection, &format!("{path}.collection"))?;
            let scoped = ValidationContext {
                item: Some(item),
                ..*context
            };
            template
                .validate_control_items(context.state[collection].as_array().unwrap())
                .map_err(|e| Error(format!("state.{collection}: {e}")))?;
            validate_node(
                template,
                &format!("{path}.template"),
                &scoped,
                &mut HashSet::new(),
            )?;
        }
        Node::Container {
            layout,
            children,
            destination,
            label,
            heading_level,
            ..
        } => {
            if let Some(destination) = destination {
                destination.validate(path)?;
                if label.is_none() || heading_level.is_some() {
                    return Err(Error(format!(
                        "{path}.label: a group link requires an accessible label"
                    )));
                }
                if children.is_empty() {
                    return Err(Error(format!(
                        "{path}.children: expected content for the link"
                    )));
                }
            }
            layout.validate(&format!("{path}.layout"))?;
            for (i, child) in children.iter().enumerate() {
                let path = format!("{path}.children[{i}]");
                if destination.is_some() {
                    child.validate_link_content(&path)?;
                }
                validate_node(child, &path, context, ids)?;
            }
        }
        Node::Link {
            text, destination, ..
        } => {
            destination.validate(path)?;
            validate_expr(text, &format!("{path}.text"), context)?;
        }
        Node::Paragraph { runs, .. } => {
            for (index, run) in runs.iter().enumerate() {
                if let ParagraphRun::Link { text, destination } = run {
                    let path = format!("{path}.runs[{index}]");
                    if text.trim().is_empty() || !text.chars().all(is_input_character) {
                        return Err(Error(format!(
                            "{path}.text: expected a nonempty single-line link label"
                        )));
                    }
                    destination.validate(&path)?;
                }
            }
        }
        Node::Text { text, .. } | Node::Button { text, .. } => {
            validate_expr(text, &format!("{path}.text"), context)?
        }
        Node::Input { value, .. } | Node::Textarea { value, .. } => {
            let (source, current) = match value {
                Expr::Item(field) => (
                    "item",
                    context
                        .item
                        .filter(|item| field != &item.key)
                        .and_then(|item| item.fields.get(field)),
                ),
                Expr::State(key) => ("state", context.state.get(key)),
                _ => {
                    return Err(Error(format!(
                        "{path}.value: expected a direct mutable state or item binding"
                    )));
                }
            };
            let current = current.ok_or_else(|| {
                Error(format!("{path}.value.{source}: unknown or immutable field"))
            })?;
            node.validate_text_value(current)
                .map_err(|e| Error(format!("{path}.value.{source}: {e}")))?;
        }
    }
    if let Node::Button { on_click, .. } = node {
        validate_action(on_click, &format!("{path}.onClick"), context)?;
    }
    Ok(())
}

pub fn validate_confirmation(
    message: &Expr,
    preview_label: Option<&str>,
    then: &Action,
    path: &str,
    context: &ValidationContext<'_>,
) -> Result<(), Error> {
    validate_expr(message, &format!("{path}.message"), context)?;
    validate_action(then, &format!("{path}.then"), context)?;
    if let Some(label) = preview_label {
        let Action::RemoveBy { collection, .. } = then else {
            return Err(Error(format!(
                "{path}.previewLabel: requires a removeby action in then"
            )));
        };
        let schema = context.collection(collection, path)?;
        if label != schema.key && !schema.fields.get(label).is_some_and(Value::is_string) {
            return Err(Error(format!(
                "{path}.previewLabel: expected a string field or the key of {collection:?}"
            )));
        }
    }
    Ok(())
}

pub fn validate_action(
    action: &Action,
    path: &str,
    context: &ValidationContext<'_>,
) -> Result<(), Error> {
    match action {
        Action::Focus { target } if target.trim().is_empty() => {
            return Err(Error(format!(
                "{path}.target: expected a nonempty author ID"
            )));
        }
        Action::CopyText { text } => validate_expr(text, &format!("{path}.text"), context)?,
        Action::SetMany { values } => {
            if values.is_empty() {
                return Err(Error(format!(
                    "{path}.values: expected at least one assignment"
                )));
            }
            for (key, value) in values {
                validate_assignment(value, key, &format!("{path}.values.{key}"), context)?;
            }
        }
        Action::AddItem { path: field, .. } | Action::ResetItem { path: field } => {
            let expected = context
                .item
                .and_then(|schema| schema.fields.get(field))
                .ok_or_else(|| {
                    Error(format!(
                        "{path}.path: expected a writable field of the current repeat item"
                    ))
                })?;
            if matches!(action, Action::AddItem { .. }) && !expected.is_number() {
                return Err(Error(format!(
                    "{path}.path: additem requires a numeric field"
                )));
            }
        }
        Action::DuplicateItem {} | Action::MoveItem { .. } if context.item.is_none() => {
            return Err(Error(format!("{path}: requires a repeat item")));
        }
        Action::SortItems {
            collection, field, ..
        } => {
            let schema = context.collection(collection, path)?;
            if field != &schema.key && !schema.fields.contains_key(field) {
                return Err(Error(format!("{path}.field: unknown sort field {field:?}")));
            }
        }
        Action::SetAll {
            collection,
            field,
            value,
        }
        | Action::RemoveBy {
            collection,
            field,
            value,
        } => {
            let schema = context.collection(collection, path)?;
            let row = ValidationContext {
                item: Some(schema),
                ..*context
            };
            let expected = row
                .item_value(field)
                .filter(|_| field != &schema.key || matches!(action, Action::RemoveBy { .. }))
                .ok_or_else(|| {
                    Error(format!(
                        "{path}.field: unknown field or immutable key {field:?}"
                    ))
                })?;
            validate_expr(value, &format!("{path}.value"), context)?;
            if !value.matches_type(context, expected) {
                return Err(Error(format!(
                    "{path}.value: must match the type of field {field:?}"
                )));
            }
        }
        Action::Confirm {
            message,
            preview_label,
            then,
        } => {
            validate_confirmation(message, preview_label.as_deref(), then, path, context)?;
        }
        Action::Alert { message } => {
            validate_expr(message, &format!("{path}.message"), context)?;
        }
        Action::Request(request) => request.validate(context, path)?,
        Action::Ex1Calculate {
            module,
            inputs,
            output,
        } => {
            validate_calculation(module, inputs, output, context, path)?;
        }
        Action::Navigate { path: destination } => {
            validate_navigation_path(destination)
                .map_err(|error| Error(format!("{path}.path: {error}")))?;
        }
        Action::Insert {
            collection,
            value,
            reset_state,
        } => {
            validate_insert(collection, value, context, path)?;
            let mut seen = HashSet::new();
            for (index, key) in reset_state.iter().enumerate() {
                if !context.state.get(key).is_some_and(|v| !v.is_array()) {
                    return Err(Error(format!(
                        "{path}.resetState[{index}]: expected a declared scalar state key, got {key:?}"
                    )));
                }
                if !seen.insert(key) {
                    return Err(Error(format!(
                        "{path}.resetState[{index}]: duplicate key {key:?}"
                    )));
                }
            }
        }
        Action::SetItem { path: field, value } => {
            validate_item_write(Some(value), field, context, path)?
        }
        Action::ToggleItem { path: field } => validate_item_write(None, field, context, path)?,
        Action::RemoveItem if context.item.is_none() => {
            return Err(Error(format!("{path}: removeitem requires a repeat item")));
        }
        Action::Append { .. } | Action::Remove { .. } if context.item.is_some() => {
            return Err(Error(format!(
                "{path}: use collection actions inside repeat templates"
            )));
        }
        Action::Add { path: key, .. } if !context.state.get(key).is_some_and(Value::is_number) => {
            return Err(Error(format!(
                "{path}.path: {key:?} must name an existing numeric state key"
            )));
        }
        Action::Set { path: key, value } => validate_assignment(value, key, path, context)?,
        Action::Toggle { path: key } if !context.state.get(key).is_some_and(Value::is_boolean) => {
            return Err(Error(format!(
                "{path}.path: {key:?} must name an existing boolean state key"
            )));
        }
        Action::Append { parent, node } => {
            if parent.is_empty() {
                return Err(Error(format!("{path}.parent: expected nonempty author ID")));
            }
            validate_node(node, &format!("{path}.node"), context, &mut HashSet::new())?;
        }
        Action::Remove { target } if target.is_empty() => {
            return Err(Error(format!("{path}.target: expected nonempty author ID")));
        }
        _ => {}
    }
    Ok(())
}
/// Experimental document-scoped calculation syntax; host authorization is separate.
pub fn validate_calculation(
    module: &str,
    inputs: &[Expr; 2],
    output: &str,
    context: &ValidationContext<'_>,
    path: &str,
) -> Result<(), Error> {
    validate_calculation_module_id(module)
        .map_err(|error| Error(format!("{path}.module: {error}")))?;
    if context.item.is_some() {
        return Err(Error(format!(
            "{path}: ex1calculate is document-scoped and cannot appear in repeat templates"
        )));
    }
    if !context.state.get(output).is_some_and(Value::is_string) {
        return Err(Error(format!(
            "{path}.output: expected an existing top-level string key"
        )));
    }
    for (index, input) in inputs.iter().enumerate() {
        validate_expr(input, &format!("{path}.inputs[{index}]"), context)?;
        if !input.matches_type(context, &Value::Number(0.into())) {
            return Err(Error(format!(
                "{path}.inputs[{index}]: every branch must be numeric"
            )));
        }
    }
    Ok(())
}

pub fn validate_calculation_module_id(module: &str) -> Result<(), Error> {
    if module.is_empty()
        || module.len() > 64
        || !module
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
    {
        return Err(Error("expected a logical identifier of 1-64 ASCII letters, digits, dots, underscores or hyphens".into()));
    }
    Ok(())
}

fn validate_color_binding(
    expr: &Expr,
    path: &str,
    context: &ValidationContext<'_>,
) -> Result<(), Error> {
    validate_expr(expr, path, context)?;
    match expr {
        Expr::String(color) => Color::parse(color)
            .map(|_| ())
            .map_err(|e| Error(format!("{path}: {e}"))),
        Expr::If {
            then_value,
            else_value,
            ..
        } => {
            validate_color_binding(then_value, &format!("{path}[2]"), context)?;
            validate_color_binding(else_value, &format!("{path}[3]"), context)
        }
        _ => Err(Error(format!(
            "{path}: expected a literal #RRGGBB color or conditional palette"
        ))),
    }
}
fn validate_assignment(
    value: &Expr,
    key: &str,
    path: &str,
    context: &ValidationContext<'_>,
) -> Result<(), Error> {
    let expected = context
        .state
        .get(key)
        .ok_or_else(|| Error(format!("{path}.path: unknown state key {key:?}")))?;
    validate_expr(value, &format!("{path}.value"), context)?;
    if !same_scalar_type(expected, expected) || !value.matches_type(context, expected) {
        return Err(Error(format!(
            "{path}.value: every result must preserve the scalar type of state key {key:?}"
        )));
    }
    Ok(())
}
pub fn validate_expr(
    expr: &Expr,
    path: &str,
    context: &ValidationContext<'_>,
) -> Result<(), Error> {
    match expr {
        Expr::State(key)
            if !context
                .state
                .get(key)
                .is_some_and(|v| same_scalar_type(v, v)) =>
        {
            Err(Error(format!(
                "{path}.state: unknown key or non-scalar {key:?}"
            )))
        }
        Expr::Item(field) if context.item_value(field).is_none() => Err(Error(format!(
            "{path}.item: unknown field or missing repeat scope {field:?}"
        ))),
        Expr::Count { collection, field } | Expr::Any { collection, field } => {
            let schema = context.collection(collection, path)?;
            if field
                .as_ref()
                .is_some_and(|field| !schema.fields.get(field).is_some_and(Value::is_boolean))
            {
                let op = if matches!(expr, Expr::Any { .. }) {
                    "any"
                } else {
                    "count"
                };
                return Err(Error(format!(
                    "{path}: {op} filter requires a boolean field"
                )));
            }
            Ok(())
        }
        Expr::Equal(left, right) => {
            validate_expr(left, &format!("{path}[1]"), context)?;
            validate_expr(right, &format!("{path}[2]"), context)?;
            if ![
                Value::String(String::new()),
                Value::Bool(true),
                Value::Number(0.into()),
            ]
            .iter()
            .any(|kind| left.matches_type(context, kind) && right.matches_type(context, kind))
            {
                return Err(Error(format!(
                    "{path}: eq operands must have the same scalar type"
                )));
            }
            Ok(())
        }
        Expr::Nonblank(text) => {
            validate_expr(text, &format!("{path}[1]"), context)?;
            if !text.matches_type(context, &Value::String(String::new())) {
                return Err(Error(format!(
                    "{path}[1]: nonblank requires a string expression"
                )));
            }
            Ok(())
        }
        Expr::Has { collection, key } => {
            context.collection(collection, path)?;
            validate_expr(key, &format!("{path}[2]"), context)?;
            if !key.matches_type(context, &Value::String(String::new())) {
                return Err(Error(format!(
                    "{path}: has requires a string key expression"
                )));
            }
            Ok(())
        }
        Expr::Concat(parts) => {
            for (i, part) in parts.iter().enumerate() {
                validate_expr(part, &format!("{path}[{}]", i + 1), context)?;
            }
            Ok(())
        }
        Expr::If {
            condition,
            then_value,
            else_value,
        } => {
            validate_expr(condition, &format!("{path}[1]"), context)?;
            if !condition.matches_type(context, &Value::Bool(true)) {
                return Err(Error(format!(
                    "{path}[1]: if condition must produce a boolean"
                )));
            }
            validate_expr(then_value, &format!("{path}[2]"), context)?;
            validate_expr(else_value, &format!("{path}[3]"), context)
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DEMO: &str = include_str!("../../../examples/hello.json");
    fn fails(json: &str, expected: &str) {
        let error = parse(json, "bad.json").unwrap_err().to_string();
        assert!(error.contains("bad.json"), "{error}");
        assert!(error.contains(expected), "{error}");
    }
    #[test]
    fn row_layout_options_require_a_row_and_known_values() {
        use serde_json::json;
        for (layout, reason) in [
            (json!({"alignItems":"center"}), "require row direction"),
            (
                json!({"direction":"grid","columns":[1],"keepTogether":true}),
                "require row direction",
            ),
            (json!({"direction":"row","alignItems":"left"}), "left"),
            (json!({"direction":"row","keepTogether":"true"}), "boolean"),
        ] {
            let doc = json!({"version":1,"title":"Row","root":{"type":"container","layout":layout,"children":[]}});
            fails(&doc.to_string(), reason);
        }
    }

    #[test]
    fn demo_and_distinct_expressions() {
        let doc = parse(DEMO, "hello.json").unwrap();
        let Node::Container { children, .. } = doc.root else {
            panic!()
        };
        assert!(matches!(
            &children[0],
            Node::Text {
                text: Expr::String(_),
                ..
            }
        ));
        assert!(matches!(
            &children[2],
            Node::Text {
                text: Expr::Concat(_),
                ..
            }
        ));
    }
    #[test]
    fn accessibility_labels_are_optional_strict_and_validated_in_appended_nodes() {
        let base = serde_json::json!({"version":1,"title":"Labels","state":{"name":""},"root":{"type":"input","value":{"state":"name"},"label":"Name"}});
        assert_eq!(
            parse(&base.to_string(), "labels")
                .unwrap()
                .root
                .accessibility_label(),
            Some("Name")
        );
        for label in [
            serde_json::json!(""),
            serde_json::json!("\n"),
            serde_json::json!("x".repeat(257)),
            serde_json::json!(42),
            Value::Null,
        ] {
            let mut doc = base.clone();
            doc["root"]["label"] = label.clone();
            assert!(parse(&doc.to_string(), "invalid label").is_err());
            let appended = serde_json::json!({"version":1,"title":"Append labels","state":{"name":""},"root":{"id":"root","type":"container","children":[{"type":"button","text":"Append","onClick":{"action":"append","parent":"root","node":{"type":"textarea","value":{"state":"name"},"label":label}}}]}});
            assert!(parse(&appended.to_string(), "invalid appended label").is_err());
        }
        let mut doc = base;
        doc["root"].as_object_mut().unwrap().remove("label");
        assert!(parse(&doc.to_string(), "legacy input").is_ok());
        for alt in [None, Some("Task board")] {
            doc["root"] =
                serde_json::json!({"type":"image","source":"board.png","width":32,"height":32});
            if let Some(alt) = alt {
                doc["root"]["alt"] = serde_json::json!(alt);
            }
            assert!(parse(&doc.to_string(), "image alt").is_ok());
        }
        doc["root"]["alt"] = serde_json::json!("\n");
        assert!(parse(&doc.to_string(), "invalid alt").is_err());
    }
    #[test]
    fn rejects_missing_required_fields() {
        fails(&DEMO.replace("\"version\": 1,", ""), "version");
        fails(&DEMO.replace("\"text\": \"Hello World\",", ""), "text");
    }
    #[test]
    fn omitted_state_defaults_to_empty_object() {
        let json = r#"{"version":1,"title":"Static","root":{"type":"text","text":"Hello!"}}"#;
        let doc = parse(json, "static.json").unwrap();
        assert!(doc.state.is_empty());
        assert!(
            matches!(doc.root, Node::Text { text: Expr::String(text), .. } if text == "Hello!")
        );
    }
    #[test]
    fn explicit_state_must_still_be_an_object() {
        for state in ["null", "[]", "0", "true", "\"text\""] {
            fails(&DEMO.replace("{ \"count\": 0 }", state), "state");
        }
    }
    #[test]
    fn omitted_state_still_rejects_undefined_reads_and_actions() {
        let mut doc: Value = serde_json::from_str(DEMO).unwrap();
        doc.as_object_mut().unwrap().remove("state");
        fails(&doc.to_string(), "unknown key");
        doc["root"]["children"][2]["text"] = Value::String("Static".into());
        fails(&doc.to_string(), "onClick.path");
    }
    #[test]
    fn rejects_unknown_types_actions_fields() {
        fails(
            &DEMO.replace("\"type\": \"text\"", "\"type\": \"image\""),
            "image",
        );
        fails(
            &DEMO.replace("\"action\": \"add\"", "\"action\": \"request\""),
            "onClick",
        );
        fails(
            &DEMO.replace("\"fontSize\": 30", "\"fontWidth\": 30"),
            "fontWidth",
        );
        fails(
            &DEMO.replace("\"type\": \"text\"", "\"type\": \"text\", \"children\": []"),
            "children",
        );
    }
    #[test]
    fn rejects_duplicates_and_bad_values() {
        fails(
            &DEMO.replace("\"intro\"", "\"heading\""),
            "root.children[1].id",
        );
        fails(&DEMO.replace("\"gap\": 14", "\"gap\": -1"), "layout.gap");
        fails(&DEMO.replace("#202020", "red"), "unknown named color");
        fails(&DEMO.replace("#202020", "#red"), "#RRGGBB");
        fails(&DEMO.replace("\"version\": 1", "\"version\": 2"), "version");
        fails(
            &DEMO.replace("\"state\": \"count\"", "\"state\": \"missing\""),
            "text",
        );
        fails(
            &DEMO.replace("\"path\": \"count\"", "\"path\": \"missing\""),
            "onClick.path",
        );
    }
    #[test]
    fn rejects_bad_expressions_and_trailing_data() {
        fails(&DEMO.replace("\"concat\"", "\"eval\""), "text");
        fails(&format!("{DEMO} {{}}"), "trailing");
    }
    #[test]
    fn dynamic_actions_validate_payloads_in_separate_id_scopes() {
        let demo = include_str!("../../../examples/dynamic.json");
        parse(demo, "dynamic.json").unwrap();
        // Payload IDs are reusable templates, not instantiated document nodes.
        let mut doc: Value = serde_json::from_str(demo).unwrap();
        let mut second = doc["root"]["children"][4].clone();
        second["id"] = Value::String("second-append".into());
        doc["root"]["children"].as_array_mut().unwrap().push(second);
        parse(&doc.to_string(), "templates.json").unwrap();
        fails(
            &demo.replace("\"parent\": \"cards\"", "\"parent\": \"\""),
            "onClick.parent",
        );
        fails(
            &demo.replace("\"target\": \"dynamic-card\"", "\"target\": \"\""),
            "onClick.target",
        );
        fails(
            &demo.replace("\"dynamic-label\"", "\"dynamic-card\""),
            "duplicate",
        );
        fails(
            &demo.replace("\"state\": \"count\"", "\"state\": \"missing\""),
            "unknown key",
        );
        fails(
            &demo.replace(
                "\"action\": \"append\", \"parent\": \"cards\"",
                "\"action\": \"append\", \"parent\": \"cards\", \"extra\": true",
            ),
            "extra",
        );
    }
    #[test]
    fn inputs_require_direct_existing_single_line_string_state() {
        let demo = include_str!("../../../examples/inputs.json");
        parse(demo, "inputs.json").unwrap();
        for value in [
            json_value("\"literal\""),
            json_value("[\"concat\", {\"state\":\"name\"}]"),
            json_value("{\"state\":\"count\"}"),
            json_value("{\"state\":\"missing\"}"),
        ] {
            let mut doc: Value = serde_json::from_str(demo).unwrap();
            doc["root"]["children"][3]["value"] = value;
            fails(&doc.to_string(), "root.children[3].value");
        }
        let mut doc: Value = serde_json::from_str(demo).unwrap();
        doc["state"]["name"] = Value::String("two\nlines".into());
        fails(&doc.to_string(), "control characters");
        doc["state"]["name"] = Value::String("two\u{2028}lines".into());
        fails(&doc.to_string(), "control characters");
        fails(
            &demo.replace(
                "\"type\": \"input\"",
                "\"type\": \"input\", \"text\": \"bad\"",
            ),
            "unsupported field",
        );
        let mut doc: Value = serde_json::from_str(demo).unwrap();
        doc["root"]["children"][3]
            .as_object_mut()
            .unwrap()
            .remove("value");
        fails(&doc.to_string(), "value");
    }
    fn json_value(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }
    #[test]
    fn conditionals_and_assignments_validate_all_branches_with_useful_paths() {
        parse(
            include_str!("../../../examples/task-manager.json"),
            "task-manager.json",
        )
        .unwrap();
        let base = serde_json::json!({"version":1,"title":"Conditional", "state":{"flag":true,"label":"text","count":0}, "root":{"type":"text","text":"test"}});
        for expression in [
            serde_json::json!(["if", true, "missing else"]),
            serde_json::json!(["if", true, "yes", "no", "extra"]),
            serde_json::json!(["if", "true", "yes", "no"]),
            serde_json::json!(["if", {"state":"count"}, "yes", "no"]),
            serde_json::json!(["if", true, "yes", {"state":"missing"}]),
            serde_json::json!(["if", ["if", true, true, "wrong type"], "yes", "no"]),
        ] {
            let mut document = base.clone();
            document["root"]["text"] = expression;
            fails(&document.to_string(), "text");
        }
        for action in [
            serde_json::json!({"action":"set","path":"label","value":false}),
            serde_json::json!({"action":"set","path":"missing","value":0}),
            serde_json::json!({"action":"set","path":"label","value":["if",true,"valid",123]}),
            serde_json::json!({"action":"set","path":"label","value":["if",true,"valid",{"state":"missing"}]}),
            serde_json::json!({"action":"set","path":"label","value":null}),
            serde_json::json!({"action":"set","path":"label"}),
            serde_json::json!({"action":"toggle","path":"label"}),
            serde_json::json!({"action":"toggle","path":"missing"}),
            serde_json::json!({"action":"toggle","path":"flag","value":true}),
        ] {
            let mut document = base.clone();
            document["root"] = serde_json::json!({"type":"button","text":"test","onClick":action});
            fails(&document.to_string(), "onClick");
        }
        // Invalid inactive expressions inside append templates fail before load.
        let mut document = base;
        document["root"] = serde_json::json!({"type":"button","text":"Append", "onClick":{"action":"append","parent":"future", "node":{"type":"text","text":["if",true,"ok",{"state":"missing"}]}}});
        fails(&document.to_string(), "onClick.node.text[3]");
    }
    #[test]
    fn property_bindings_are_strict_and_validate_inactive_palettes() {
        let base = serde_json::json!({"version":1,"title":"Properties","state":{"flag":true,"color":"#FFFFFF"},"root":{"type":"text","text":"test"}});
        for bindings in [
            serde_json::json!({"visible":"true"}),
            serde_json::json!({"visible":{"state":"missing"}}),
            serde_json::json!({"enabled":true}),
            serde_json::json!({"color":["if",true,"#FFFFFF","red"]}),
            serde_json::json!({"background":{"state":"color"}}),
            serde_json::json!({"color":["concat","#","FFFFFF"]}),
            serde_json::json!({"background":["if",{"state":"color"},"#FFFFFF","#000000"]}),
            serde_json::json!({"fontSize":20}),
        ] {
            let mut doc = base.clone();
            doc["root"]["bindings"] = bindings;
            fails(&doc.to_string(), "bindings");
        }
        let mut doc = base;
        doc["root"]["bindings"] = serde_json::json!({"visible":["if",{"state":"flag"},true,false],"color":["if",{"state":"flag"},"#FFFFFF","#000000"]});
        parse(&doc.to_string(), "valid-properties.json").unwrap();
        // Templates receive exactly the same pre-allocation checks.
        doc["root"] = serde_json::json!({"type":"button","text":"append","onClick":{"action":"append","parent":"future","node":{"type":"input","value":{"state":"color"},"bindings":{"enabled":"invalid"}}}});
        fails(&doc.to_string(), "onClick.node.bindings.enabled");
    }
}
