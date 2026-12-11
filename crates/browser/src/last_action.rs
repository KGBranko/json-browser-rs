//! One in-memory report per tab, captured at document button dispatch.
use json_browser_engine::{Dependency, Engine, Kind, NodeId, RuntimeNode};
use json_browser_protocol::{Action, Error};
use serde_json::Value;

#[derive(Default)]
pub(crate) struct LastAction {
    prefix: String,
    pub(crate) pending: Option<String>,
}

fn short(text: &str, limit: usize) -> String {
    let mut chars = text.chars();
    let mut preview: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() {
        preview.push('…');
    }
    preview
}

fn value_preview(engine: &Engine, target: &Dependency) -> String {
    let value = match target {
        Dependency::State(key) | Dependency::Collection(key) => engine.state(key),
        Dependency::Item {
            collection,
            key,
            field,
        } => engine.item_value(collection, key, field),
    };
    match value {
        Some(Value::Array(rows)) if rows.len() == 1 => "1 row".into(),
        Some(Value::Array(rows)) => format!("{} rows", rows.len()),
        Some(Value::String(text)) => Value::String(short(text, 40)).to_string(),
        Some(value) => value.to_string(),
        None => "absent".into(),
    }
}

enum Effect {
    StateChange,
    Write(Dependency),
    Structure(String),
    Request(String),
    Dispatch,
}

impl Effect {
    fn for_button(action: &Action, node: &RuntimeNode) -> (&'static str, Self) {
        let field = |path: &str| {
            Self::Write(
                node.item
                    .as_ref()
                    .expect("validated item action")
                    .field(path),
            )
        };
        match action {
            Action::Focus { .. } => ("focus", Self::Dispatch),
            Action::ToggleDisclosure { .. } => ("disclosure", Self::Dispatch),
            Action::CopyText { .. } => ("copytext", Self::Dispatch),
            Action::SetMany { .. } => ("setmany", Self::StateChange),
            Action::AddItem { path, .. } => ("additem", field(path)),
            Action::ResetItem { path } => ("resetitem", field(path)),
            Action::DuplicateItem {} => ("duplicateitem", Self::StateChange),
            Action::MoveItem { .. } => ("moveitem", Self::StateChange),
            Action::SortItems { .. } => ("sortitems", Self::StateChange),
            Action::SetAll { .. } => ("setall", Self::StateChange),
            Action::RemoveBy { .. } => ("removeby", Self::StateChange),
            Action::Add { path, .. } => ("add", Self::Write(path.as_str().into())),
            Action::Set { path, .. } => ("set", Self::Write(path.as_str().into())),
            Action::Toggle { path } => ("toggle", Self::Write(path.as_str().into())),
            Action::SetItem { path, .. } => ("setitem", field(path)),
            Action::ToggleItem { path } => ("toggleitem", field(path)),
            Action::Insert { collection, .. } => (
                "insert",
                Self::Write(Dependency::Collection(collection.clone())),
            ),
            Action::RemoveItem => (
                "removeitem",
                Self::Write(Dependency::Collection(
                    node.item
                        .as_ref()
                        .expect("validated item action")
                        .collection
                        .clone(),
                )),
            ),
            Action::Append { parent, .. } => (
                "append",
                Self::Structure(format!("Appended to {}", short(parent, 48))),
            ),
            Action::Remove { target } => (
                "remove",
                Self::Structure(format!("Removed {}", short(target, 48))),
            ),
            Action::Request(request) => ("request", Self::Request(request.error.clone())),
            Action::Navigate { .. } => ("navigate", Self::Dispatch),
            Action::Alert { .. } => ("alert", Self::Dispatch),
            Action::Confirm { .. } => ("confirm", Self::Dispatch),
            Action::ResetPersisted => ("resetpersisted", Self::Dispatch),
            Action::Ex1Calculate { .. } => ("ex1calculate", Self::Dispatch),
            Action::Ex2Emit { .. } => ("ex2emit", Self::Dispatch),
            Action::PilotEmit => ("pilot emit", Self::Dispatch),
        }
    }
}

impl LastAction {
    pub(crate) fn click(&mut self, engine: &mut Engine, id: NodeId) -> Result<bool, Error> {
        let node = engine.node(id).expect("live control");
        let Kind::Button(action) = &node.kind else {
            return Ok(engine.click(id)?.view_changed);
        };
        let source = node
            .author_id
            .as_deref()
            .or(node.text.as_deref())
            .unwrap_or("Button");
        let (name, effect) = Effect::for_button(action, node);
        self.prefix = format!("{} · {name}", short(source, 48));
        let before = match &effect {
            Effect::Write(target) => value_preview(engine, target),
            _ => String::new(),
        };
        let result = engine.click(id);
        let outcome = match (&result, effect) {
            (Err(error), _) => format!("Error: {}", short(&error.0, 144)),
            (Ok(change), Effect::StateChange) => if change.state_changed {
                "Updated"
            } else {
                "No change"
            }
            .into(),
            (Ok(change), Effect::Write(_)) if !change.state_changed => "No change".into(),
            (Ok(_), Effect::Write(target)) => {
                let after = value_preview(engine, &target);
                let path = match target {
                    Dependency::State(key) | Dependency::Collection(key) => short(&key, 48),
                    Dependency::Item {
                        collection,
                        key,
                        field,
                    } => format!(
                        "{}[{}].{}",
                        short(&collection, 40),
                        Value::String(short(&key, 32)),
                        short(&field, 40)
                    ),
                };
                format!("{path}: {before} → {after}")
            }
            (Ok(_), Effect::Structure(description)) => description,
            (Ok(_), Effect::Request(key)) => match engine.state(&key).and_then(Value::as_str) {
                Some(error) if !error.is_empty() => format!("Error: {}", short(error, 144)),
                _ => "Requested".into(),
            },
            (Ok(_), Effect::Dispatch) => "Requested".into(),
        };
        self.finish(&outcome);
        result.map(|change| change.view_changed)
    }

    pub(crate) fn finish(&mut self, outcome: &str) {
        if !self.prefix.is_empty() {
            self.pending = Some(format!(
                "Last action · {} · {}",
                self.prefix,
                short(outcome, 240)
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::reload_tests::{DocumentFile, app};
    use serde_json::json;

    #[test]
    fn reports_repeated_field_and_row_removal_after_the_button_disappears() {
        let file = DocumentFile::new(&json!({
            "version": 1, "title": "Rows",
            "collections": {"rows": {"key": "id", "fields": {"done": false}}},
            "state": {"rows": [{"id": "first", "done": false}]},
            "root": {"type": "repeat", "id": "list", "collection": "rows", "template": {
                "type": "container", "children": [
                    {"type": "button", "id": "toggle", "text": "Toggle", "onClick": {"action": "toggleitem", "path": "done"}},
                    {"type": "button", "id": "delete", "text": "Delete", "onClick": {"action": "removeitem"}}
                ]
            }}
        }));
        let mut window = app(Some(file.0.clone()));
        let list = window.engine.find("list").unwrap();
        for (id, description) in [
            (
                "toggle",
                "Last action · toggle · toggleitem · rows[\"first\"].done: false → true",
            ),
            (
                "delete",
                "Last action · delete · removeitem · rows: 1 row → 0 rows",
            ),
        ] {
            let button = window.engine.find_repeated(list, "first", id).unwrap();
            window
                .view
                .activate_control(&mut window.engine, button)
                .unwrap();
            window.refresh_inspector();
            assert_eq!(
                window.bar.engine.state("lastAction"),
                Some(&json!(description))
            );
        }
    }
}
