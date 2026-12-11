use super::{Collection, Color, Document, Error, Layout, Node, Style};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::HashMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct AuthoredDocument {
    version: u32,
    title: String,
    #[serde(default)]
    state: Map<String, Value>,
    #[serde(default)]
    persist: Vec<String>,
    #[serde(default)]
    collections: HashMap<String, Collection>,
    #[serde(default)]
    styles: Map<String, Value>,
    #[serde(default)]
    colors: HashMap<String, String>,
    #[serde(default)]
    layouts: Map<String, Value>,
    #[serde(default)]
    fragments: Map<String, Value>,
    #[serde(default)]
    fonts: std::collections::BTreeMap<String, String>,
    #[serde(
        default,
        rename = "defaultFontFamily",
        deserialize_with = "present_family"
    )]
    default_font_family: Option<String>,
    root: Value,
}

fn present_family<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Option<String>, D::Error> {
    String::deserialize(de).map(Some)
}

impl TryFrom<AuthoredDocument> for Document {
    type Error = Error;

    fn try_from(mut doc: AuthoredDocument) -> Result<Self, Error> {
        for (name, literal) in &doc.colors {
            if name.trim().is_empty() || name.starts_with('#') {
                return Err(Error(format!(
                    "colors[{name:?}]: expected a nonempty name that does not start with #"
                )));
            }
            Color::parse(literal).map_err(|e| Error(format!("colors[{name:?}]: {e}")))?;
        }
        for (name, definition) in &mut doc.styles {
            if name.trim().is_empty() || !definition.is_object() {
                return Err(Error(format!(
                    "styles[{name:?}]: expected a nonempty name and a style object"
                )));
            }
            resolve_colors(definition, &doc.colors)
                .map_err(|e| Error(format!("styles[{name:?}].{e}")))?;
            let style: Style = serde_path_to_error::deserialize(&*definition)
                .map_err(|e| Error(format!("styles[{name:?}]: {e}")))?;
            style
                .validate()
                .map_err(|e| Error(format!("styles[{name:?}].{e}")))?;
        }
        for (name, definition) in &doc.layouts {
            let path = format!("layouts[{name:?}]");
            if name.trim().is_empty() || !definition.is_object() {
                return Err(Error(format!(
                    "{path}: expected a nonempty name and a layout object"
                )));
            }
            let layout: Layout = serde_path_to_error::deserialize(definition)
                .map_err(|e| Error(format!("{path}: {e}")))?;
            layout.validate(&path)?;
        }
        let origins = super::fragments::expand(&mut doc.fragments, &mut doc.root)?;
        let grammar_error = |e| origins.explain(Error(format!("root.{e}")), false);
        resolve_node(&mut doc.root, &doc.styles, &doc.layouts, &doc.colors)
            .map_err(grammar_error)?;
        let section_link_warnings = super::section_links::warnings(&mut doc.root);
        let root = Node::from_value(doc.root).map_err(grammar_error)?;
        let document = Self {
            version: doc.version,
            title: doc.title,
            section_link_warnings,
            state: doc.state,
            persist: doc.persist,
            collections: doc.collections,
            fonts: doc.fonts,
            default_font_family: doc.default_font_family,
            root,
        };
        document.validate().map_err(|e| origins.explain(e, true))?;
        Ok(document)
    }
}

fn resolve_colors(style: &mut Value, colors: &HashMap<String, String>) -> Result<(), String> {
    for property in ["color", "background"] {
        if let Some(Value::String(name)) = style.get_mut(property)
            && !name.starts_with('#')
        {
            let literal = colors
                .get(name)
                .ok_or_else(|| format!("{property}: unknown named color {name:?}"))?;
            name.clone_from(literal);
        }
    }
    Ok(())
}

fn merge_reference(
    fields: &mut Map<String, Value>,
    reference_key: &str,
    property: &str,
    definitions: &Map<String, Value>,
) -> Result<(), String> {
    if let Some(reference) = fields.remove(reference_key) {
        let name = reference
            .as_str()
            .ok_or_else(|| format!("{reference_key}: expected a {property} name"))?;
        let definition = definitions
            .get(name)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("{reference_key}: unknown named {property} {name:?}"))?;
        let inline = fields
            .entry(property)
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .ok_or_else(|| format!("{property}: expected an object"))?;
        for (key, value) in definition {
            inline.entry(key).or_insert_with(|| value.clone());
        }
    }
    Ok(())
}

// Visit only authored nodes. State, expressions and action values are application data.
fn resolve_node(
    node: &mut Value,
    styles: &Map<String, Value>,
    layouts: &Map<String, Value>,
    colors: &HashMap<String, String>,
) -> Result<(), String> {
    let Some(fields) = node.as_object_mut() else {
        return Ok(());
    };
    if let Some(inline) = fields.get_mut("style") {
        resolve_colors(inline, colors).map_err(|e| format!("style.{e}"))?;
    }
    merge_reference(fields, "styleRef", "style", styles)?;
    if matches!(
        fields.get("type").and_then(Value::as_str),
        Some("container" | "repeat" | "disclosure")
    ) || (fields.get("type").and_then(Value::as_str) == Some("link")
        && fields.contains_key("children"))
    {
        merge_reference(fields, "layoutRef", "layout", layouts)?;
    }
    visit_children(node, |child, suffix, _| {
        resolve_node(child, styles, layouts, colors).map_err(|e| format!("{suffix}.{e}"))
    })
}

// Only these fields contain authored nodes. State, expressions and action values are data.
// The extra validation prefix accounts for the private body created for disclosure children.
pub(super) fn visit_children<E>(
    node: &mut Value,
    mut visit: impl FnMut(&mut Value, &str, &str) -> Result<(), E>,
) -> Result<(), E> {
    match node.get("type").and_then(Value::as_str) {
        Some(kind @ ("container" | "disclosure" | "link")) => {
            let body = if kind == "disclosure" {
                ".children[1]"
            } else {
                ""
            };
            if let Some(children) = node.get_mut("children").and_then(Value::as_array_mut) {
                for (i, child) in children.iter_mut().enumerate() {
                    visit(child, &format!("children[{i}]"), body)?;
                }
            }
        }
        Some("repeat") => {
            if let Some(template) = node.get_mut("template") {
                visit(template, "template", "")?;
            }
        }
        Some("button") => {
            let mut action = node.get_mut("onClick");
            let mut suffix = String::from("onClick");
            while let Some(a) = action {
                match a.get("action").and_then(Value::as_str) {
                    Some("confirm") => {
                        suffix.push_str(".then");
                        action = a.get_mut("then");
                    }
                    Some("append") => {
                        if let Some(child) = a.get_mut("node") {
                            suffix.push_str(".node");
                            visit(child, &suffix, "")?;
                        }
                        break;
                    }
                    _ => break,
                }
            }
        }
        _ => {}
    }
    Ok(())
}
