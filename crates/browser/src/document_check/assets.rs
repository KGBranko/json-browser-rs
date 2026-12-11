//! Inspect only asset-bearing positions in a validated, authored page. Keep
//! caller locations for scalar props, even when a fragment selects a node type.
use crate::{Source, external, resolve_navigation};
use json_browser_protocol::ExternalTarget;
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};

struct Props<'a> {
    values: &'a Value,
    path: String,
}

fn scalar<'a>(value: &'a Value, props: Option<&Props<'a>>) -> Option<&'a str> {
    match (value.get("$prop").and_then(Value::as_str), props) {
        (Some(name), Some(props)) => props.values[name].as_str(),
        _ => value.as_str(),
    }
}

pub(super) fn check(page: &Value, path: &Path) -> Vec<String> {
    let mut check = Check {
        fragments: &page["fragments"],
        source: Source::File(path.to_owned()),
        errors: BTreeSet::new(),
    };
    if let Some(fonts) = page["fonts"].as_object() {
        for (name, value) in fonts {
            check.file("font", value.as_str().unwrap(), format!("fonts[{name:?}]"));
        }
    }
    check.node(&page["root"], "root", None);
    check.errors.into_iter().collect()
}

struct Check<'a> {
    fragments: &'a Value,
    source: Source,
    errors: BTreeSet<String>,
}

impl Check<'_> {
    fn file(&mut self, kind: &str, value: &str, location: String) {
        if kind == "external"
            && !matches!(
                ExternalTarget::parse(value),
                Ok(ExternalTarget::Resource(_))
            )
        {
            return;
        }
        let Source::File(document) = &self.source else {
            unreachable!()
        };
        let base = document.parent().expect("absolute document path");
        let candidate = base.join(value);
        let result = match kind {
            "external" => external::resolve(Some(&self.source), value)
                .map(|_| ())
                .map_err(|e| e.to_string()),
            "font" => crate::fonts::local_font_path(base, value)
                .map(|_| ())
                .map_err(|e| e.to_string()),
            _ => match resolve_navigation(Some(&self.source), value) {
                Ok(Source::File(file)) => {
                    file.metadata().map_err(|e| e.to_string()).and_then(|m| {
                        if m.is_file() {
                            Ok(())
                        } else {
                            Err("expected a regular file".into())
                        }
                    })
                }
                Ok(_) => return,
                Err(e) => Err(e.to_string()),
            },
        };
        if let Err(error) = result {
            self.errors
                .insert(format!("{location}: {}: {error}", candidate.display()));
        }
    }

    fn field(&mut self, node: &Value, key: &str, path: &str, props: Option<&Props>) {
        if let Some(value) = scalar(&node[key], props) {
            let location = match (node[key]["$prop"].as_str(), props) {
                (Some(name), Some(p)) => format!("{}.props[{name:?}]", p.path),
                _ => format!("{path}.{key}"),
            };
            self.file(key, value, location);
        }
    }

    fn node(&mut self, node: &Value, path: &str, props: Option<&Props>) {
        match scalar(&node["type"], props) {
            Some("fragment") => {
                let name = node["use"].as_str().unwrap();
                let input = Props {
                    values: &node["props"],
                    path: path.into(),
                };
                self.node(
                    &self.fragments[name],
                    &format!("fragments[{name:?}]"),
                    Some(&input),
                );
            }
            Some("image") => self.field(node, "source", path, props),
            Some("link") => {
                self.field(node, "external", path, props);
                self.field(node, "href", path, props);
            }
            Some("paragraph") => {
                for (i, run) in node["runs"].as_array().into_iter().flatten().enumerate() {
                    let location = format!("{path}.runs[{i}]");
                    self.field(run, "external", &location, props);
                    self.field(run, "href", &location, props);
                }
            }
            Some("repeat") => self.node(&node["template"], &format!("{path}.template"), props),
            Some("button") => {
                let mut action = &node["onClick"];
                let mut location = format!("{path}.onClick");
                while scalar(&action["action"], props) == Some("confirm") {
                    action = &action["then"];
                    location.push_str(".then");
                }
                match scalar(&action["action"], props) {
                    Some("append") => {
                        self.node(&action["node"], &format!("{location}.node"), props)
                    }
                    Some("navigate") => self.field(action, "path", &location, props),
                    _ => {}
                }
            }
            _ => {}
        }
        for (i, child) in node["children"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            self.node(child, &format!("{path}.children[{i}]"), props);
        }
    }
}
