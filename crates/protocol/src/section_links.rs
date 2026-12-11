//! Advisory checks on expanded author nodes, before disclosures are lowered.
use serde_json::Value;
use std::{collections::BTreeMap, convert::Infallible};

struct Link {
    scope: usize,
    target: String,
    location: String,
}

#[derive(Default)]
struct Index {
    // Scope zero holds page IDs. Each repeat template has its own row IDs.
    scopes: Vec<BTreeMap<String, bool>>,
    links: Vec<Link>,
}

impl Index {
    fn link(&mut self, value: &Value, scope: usize, path: &str, question: Option<&str>) {
        let Some(target) = value["target"].as_str() else {
            return;
        };
        let mut location = format!("{path}.target");
        for label in [question, value["label"].as_str().or(value["text"].as_str())]
            .into_iter()
            .flatten()
        {
            // A long disclosure summary can be shared by many links.
            if let Some((end, _)) = label.char_indices().nth(80) {
                location.push_str(&format!(" · {:?}…", &label[..end]));
            } else {
                location.push_str(&format!(" · {label:?}"));
            }
        }
        self.links.push(Link {
            scope,
            target: target.to_owned(),
            location,
        });
    }

    fn visit(&mut self, node: &mut Value, scope: usize, path: &str, question: Option<&str>) {
        if let Some(id) = node["id"].as_str() {
            *self.scopes[scope].entry(id.to_owned()).or_default() |=
                node.get("headingLevel").is_some();
        }
        let kind = node["type"].as_str();
        if kind == Some("link") {
            self.link(node, scope, path, question);
        } else if kind == Some("paragraph")
            && let Some(runs) = node["runs"].as_array()
        {
            for (i, run) in runs.iter().enumerate() {
                self.link(run, scope, &format!("{path}.runs[{i}]"), question);
            }
        }
        let summary = node["summary"].as_str().map(str::to_owned);
        let child_scope = match kind {
            Some("repeat") => {
                self.scopes.push(BTreeMap::new());
                self.scopes.len() - 1
            }
            // An append action mounts its node under a page-level parent.
            Some("button") => 0,
            _ => scope,
        };
        super::styles::visit_children(node, |child, suffix, _| {
            self.visit(
                child,
                child_scope,
                &format!("{path}.{suffix}"),
                summary.as_deref().or(question),
            );
            Ok::<_, Infallible>(())
        })
        .expect("infallible visit");
    }
}

pub(super) fn warnings(root: &mut Value) -> Vec<String> {
    let mut index = Index::default();
    index.scopes.push(BTreeMap::new());
    index.visit(root, 0, "root", None);
    let page = &index.scopes[0];
    let mut warnings = Vec::new();
    let mut hint_budget: usize = 20_000;
    for Link {
        scope,
        target,
        location,
    } in index.links
    {
        let local = &index.scopes[scope];
        let message = match local.get(&target).or_else(|| page.get(&target)) {
            Some(true) => continue,
            Some(false) => format!("ID {target:?} belongs to an element without a heading level."),
            None => {
                let mut message = format!("No heading named {target:?}.");
                // Hints are optional. Bound work for pages with many broken links.
                let cost = local.len() + if scope == 0 { 0 } else { page.len() };
                if cost <= hint_budget && target.len() <= 128 {
                    hint_budget -= cost;
                    let fallback = page
                        .iter()
                        .filter(|(id, _)| scope != 0 && !local.contains_key(*id));
                    let mut close = local.iter().chain(fallback).filter(|(id, heading)| {
                        **heading && id.len() <= 128 && one_edit_apart(&target, id)
                    });
                    if let Some((id, _)) = close.next()
                        && close.next().is_none()
                    {
                        message.push_str(&format!(" Did you mean {id:?}?"));
                    }
                }
                message
            }
        };
        warnings.push(format!("{location}: {message}"));
    }
    warnings
}

// Compare the suffix after the first differing character. Handle a missing,
// extra, substituted or transposed character without allocating a distance table.
fn one_edit_apart(a: &str, b: &str) -> bool {
    let (mut a, mut b) = (a.chars(), b.chars());
    loop {
        match (a.next(), b.next()) {
            (Some(x), Some(y)) if x == y => continue,
            (Some(x), Some(y)) => {
                let (left, right) = (a.as_str(), b.as_str());
                return left == right
                    || left.strip_prefix(y) == Some(right)
                    || right.strip_prefix(x) == Some(left)
                    || (left.starts_with(y) && right.starts_with(x) && a.skip(1).eq(b.skip(1)));
            }
            (Some(_), None) => return a.next().is_none(),
            (None, Some(_)) => return b.next().is_none(),
            (None, None) => return false,
        }
    }
}
