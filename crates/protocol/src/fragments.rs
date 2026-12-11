use super::Error;
use serde_json::{Map, Value};
use std::{collections::BTreeMap, rc::Rc};

// Bound the extra tree built from references, including repeated long strings.
const EXPANSION_BUDGET: usize = 8 * 1024 * 1024;
const VALUE_COST: usize = 64;

struct Template<'a> {
    body: &'a Value,
    cost: usize,
    slots: BTreeMap<&'a str, usize>,
    content: Option<ChildSlot>,
}

impl<'a> Template<'a> {
    fn scan(&mut self, value: &'a Value) -> Result<(), &'static str> {
        self.cost += VALUE_COST;
        match value {
            Value::Object(fields) if fields.contains_key("$prop") => {
                let name = fields["$prop"].as_str().filter(|s| !s.trim().is_empty());
                let Some(name) = name.filter(|_| fields.len() == 1) else {
                    return Err("a placeholder must contain only $prop with a nonempty name");
                };
                *self.slots.entry(name).or_default() += 1;
            }
            Value::Object(fields) => {
                for (key, child) in fields {
                    self.cost += key.len();
                    self.scan(child)?;
                }
            }
            Value::Array(values) => {
                for child in values {
                    self.scan(child)?;
                }
            }
            Value::String(s) => self.cost += s.len(),
            _ => {}
        }
        Ok(())
    }

    fn instantiate(&self, props: &Map<String, Value>, budget: &mut usize) -> Result<Value, String> {
        let mut cost = self.cost;
        for (&name, &count) in &self.slots {
            let value = props
                .get(name)
                .ok_or_else(|| format!("missing prop {name:?}"))?;
            if value.is_array() || value.is_object() || value.is_null() {
                return Err(format!(
                    "prop {name:?}: expected a string, number or boolean"
                ));
            }
            cost = cost.saturating_add(count.saturating_mul(value.as_str().map_or(0, str::len)));
        }
        if let Some(extra) = props.keys().find(|k| !self.slots.contains_key(k.as_str())) {
            return Err(format!("unknown prop {extra:?}"));
        }
        *budget = budget
            .checked_sub(cost)
            .ok_or("fragment expansion exceeds the document budget")?;
        fn render(value: &Value, props: &Map<String, Value>) -> Value {
            match value {
                Value::Object(fields) => match fields.get("$prop").and_then(Value::as_str) {
                    Some(name) => props[name].clone(),
                    None => Value::Object(
                        fields
                            .iter()
                            .map(|(k, v)| (k.clone(), render(v, props)))
                            .collect(),
                    ),
                },
                Value::Array(values) => {
                    Value::Array(values.iter().map(|v| render(v, props)).collect())
                }
                literal => literal.clone(),
            }
        }
        Ok(render(self.body, props))
    }
}

// Paths here contain only grammar-owned fields and array indices from visit_children.
struct ChildSlot {
    array_pointer: String,
    array_path: String,
    validated_path: String,
    index: usize,
}

impl ChildSlot {
    fn locate(
        node: &mut Value,
        path: &str,
        validated: &str,
        found: &mut Option<Self>,
    ) -> Result<(), Error> {
        let kind = node.get("type").and_then(Value::as_str);
        if matches!(kind, Some("container" | "disclosure" | "link"))
            && let Some(children) = node.get("children").and_then(Value::as_array)
        {
            for (index, child) in children.iter().enumerate() {
                if let Some(marker) = child.get("$children") {
                    if marker != true || child.as_object().unwrap().len() != 1 {
                        return Err(Error(format!(
                            "{path}.children[{index}]: expected {{\"$children\": true}}"
                        )));
                    }
                    if found.is_some() {
                        return Err(Error("only one child slot is allowed per fragment".into()));
                    }
                    let body = if kind == Some("disclosure") {
                        ".children[1]"
                    } else {
                        ""
                    };
                    let array_path = format!("{path}.children");
                    *found = Some(Self {
                        array_pointer: array_path.replace(['.', '['], "/").replace(']', ""),
                        array_path,
                        validated_path: format!("{validated}{body}.children"),
                        index,
                    });
                }
            }
        }
        super::styles::visit_children(node, |child, suffix, body| {
            Self::locate(
                child,
                &format!("{path}.{suffix}"),
                &format!("{validated}{body}.{suffix}"),
                found,
            )
        })
    }
}

struct Origin {
    authored: String,
    expanded: String,
    validated: String,
    name: Rc<str>,
}

#[derive(Default)]
pub(super) struct Origins(Vec<Origin>);

impl Origins {
    pub fn explain(&self, error: Error, lowered: bool) -> Error {
        for origin in &self.0 {
            let path = if lowered {
                &origin.validated
            } else {
                &origin.expanded
            };
            if let Some(suffix) = error.0.strip_prefix(path)
                && suffix.starts_with(['.', ':'])
            {
                return Error(format!(
                    "{} (fragment {:?}){suffix}",
                    origin.authored, origin.name
                ));
            }
        }
        error
    }
}

pub(super) fn expand(
    definitions: &mut Map<String, Value>,
    root: &mut Value,
) -> Result<Origins, Error> {
    let mut expander = Expander {
        templates: BTreeMap::new(),
        remaining: EXPANSION_BUDGET,
        origins: Origins::default(),
    };
    for (name, body) in definitions.iter_mut() {
        let path = format!("fragments[{name:?}]");
        if name.trim().is_empty() || body.get("type").and_then(Value::as_str).is_none() {
            return Err(Error(format!(
                "{path}: expected a nonempty name and a node with a literal type"
            )));
        }
        let mut content = None;
        ChildSlot::locate(body, "", "", &mut content).map_err(|e| Error(format!("{path}: {e}")))?;
        let mut template = Template {
            content,
            body,
            cost: 0,
            slots: BTreeMap::new(),
        };
        template
            .scan(body)
            .map_err(|e| Error(format!("{path}: {e}")))?;
        expander.templates.insert(name.as_str(), template);
    }
    if !expander.templates.is_empty() {
        expander.visit(root, "root", "root", "root")?;
    }
    Ok(expander.origins)
}

struct Expander<'a> {
    templates: BTreeMap<&'a str, Template<'a>>,
    remaining: usize,
    origins: Origins,
}

impl Expander<'_> {
    // Visit only node positions. A similarly shaped object in application data is literal.
    fn visit(
        &mut self,
        node: &mut Value,
        path: &str,
        expanded_path: &str,
        validated: &str,
    ) -> Result<(), Error> {
        if node.get("type").and_then(Value::as_str) != Some("fragment") {
            return super::styles::visit_children(node, |child, suffix, body| {
                self.visit(
                    child,
                    &format!("{path}.{suffix}"),
                    &format!("{expanded_path}.{suffix}"),
                    &format!("{validated}{body}.{suffix}"),
                )
            });
        }
        let name = node["use"]
            .as_str()
            .map(Rc::<str>::from)
            .ok_or_else(|| Error(format!("{path}.use: expected a fragment name")))?;
        let template = self
            .templates
            .get(name.as_ref())
            .ok_or_else(|| Error(format!("{path}.use: unknown fragment {name:?}")))?;
        if let Some(key) = node
            .as_object()
            .unwrap()
            .keys()
            .find(|k| !matches!(k.as_str(), "type" | "use" | "props" | "children"))
        {
            return Err(Error(format!(
                "{path}.{key}: unsupported field for fragment {name:?}"
            )));
        }
        let empty = Map::new();
        let props = match node.get("props") {
            None => &empty,
            Some(Value::Object(o)) => o,
            _ => return Err(Error(format!("{path}.props: expected an object"))),
        };
        let mut expanded = template
            .instantiate(props, &mut self.remaining)
            .map_err(|e| Error(format!("{path} (fragment {name:?}).props: {e}")))?;
        let content = node.as_object_mut().unwrap().remove("children");
        match (&template.content, content) {
            (None, None) => {}
            (None, Some(_)) => {
                return Err(Error(format!(
                    "{path}.children: fragment {name:?} has no child slot"
                )));
            }
            (Some(_), None) => {
                return Err(Error(format!(
                    "{path} (fragment {name:?}): missing children array"
                )));
            }
            (Some(slot), Some(Value::Array(mut children))) => {
                let siblings = expanded
                    .pointer_mut(&slot.array_pointer)
                    .unwrap()
                    .as_array_mut()
                    .unwrap();
                let index = slot.index;
                let array_path = format!("{expanded_path}{}", slot.array_path);
                let validated_array = format!("{validated}{}", slot.validated_path);
                for (i, child) in children.iter_mut().enumerate() {
                    let authored = format!("{path}.children[{i}]");
                    let expanded = format!("{array_path}[{}]", index + i);
                    let validated = format!("{validated_array}[{}]", index + i);
                    // A long slot path can be repeated for many short caller nodes.
                    let origin_cost =
                        size_of::<Origin>() + authored.len() + expanded.len() + validated.len();
                    self.remaining = self.remaining.checked_sub(origin_cost).ok_or_else(|| {
                        Error(format!(
                            "{path}: fragment expansion exceeds the document budget"
                        ))
                    })?;
                    self.visit(child, &authored, &expanded, &validated)?;
                    self.origins.0.push(Origin {
                        authored,
                        expanded,
                        validated,
                        name: name.clone(),
                    });
                }
                siblings.splice(index..=index, children);
                if !within_depth(&expanded, 128) {
                    return Err(Error(format!(
                        "{path} (fragment {name:?}): expanded child content is too deeply nested"
                    )));
                }
            }
            (Some(_), Some(_)) => {
                return Err(Error(format!(
                    "{path}.children: expected an array of nodes"
                )));
            }
        }
        self.origins.0.push(Origin {
            authored: path.into(),
            expanded: expanded_path.into(),
            validated: validated.into(),
            name,
        });
        *node = expanded;
        Ok(())
    }
}

// Individually shallow templates and callers can compose into a deeply nested tree.
fn within_depth(value: &Value, remaining: usize) -> bool {
    match value {
        Value::Array(values) => {
            remaining > 0 && values.iter().all(|v| within_depth(v, remaining - 1))
        }
        Value::Object(fields) => {
            remaining > 0 && fields.values().all(|v| within_depth(v, remaining - 1))
        }
        _ => true,
    }
}
