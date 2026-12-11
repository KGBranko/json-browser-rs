//! Read-only view of the active document's state and element bindings.
use crate::{App, BrowserBar};
use json_browser_engine::{Dependency, Engine, Kind, NodeId};
use std::collections::BTreeSet;
use winit::event::ElementState;

fn element_details(engine: &Engine, id: NodeId) -> Option<String> {
    let node = engine.node(id)?;
    let mut reads: BTreeSet<_> = node
        .bindings
        .iter()
        .filter_map(|binding| engine.binding(*binding))
        .flat_map(|binding| &binding.dependencies)
        .map(|dep| match dep {
            Dependency::State(key) | Dependency::Collection(key) => key.clone(),
            Dependency::Item {
                collection,
                key,
                field,
            } => format!(
                "{collection}[{}].{field}",
                serde_json::Value::String(key.clone())
            ),
        })
        .collect();
    let kind = match &node.kind {
        Kind::Container(_) => match engine.repeat_collection(id) {
            Some(collection) => {
                reads.insert(collection.to_owned());
                "repeat"
            }
            None => "container",
        },
        Kind::Text => "text",
        Kind::Paragraph(_) => "paragraph",
        Kind::Link(_) | Kind::GroupLink(..) => "link",
        Kind::Button(_) => "button",
        Kind::Input(_) => "input",
        Kind::Number(_) => "number",
        Kind::Textarea(_) => "textarea",
        Kind::Checkbox(_) => "checkbox",
        Kind::Select { .. } => "select",
        Kind::Image(_) => "image",
    };
    let mut details = format!("Type  {kind}");
    if let Some(id) = &node.author_id {
        details.push_str(&format!("\nID  {id}"));
    }
    let keys = if reads.is_empty() {
        "none".into()
    } else {
        reads.into_iter().collect::<Vec<_>>().join(", ")
    };
    Some(format!("{details}\nState reads  {keys}"))
}

#[derive(Default)]
pub(crate) struct Inspector {
    // A replacement document can have the same write count as its predecessor.
    version: Option<(u64, u64)>,
    content: String,
    page_ends: Vec<usize>,
    page: usize,
    warning_index: usize,
    picking: bool,
    pick_press: Option<NodeId>,
    selected: Option<NodeId>,
}

impl Inspector {
    fn present_warning(&self, chrome: &mut Engine, warnings: &[String]) {
        let text = warnings
            .get(self.warning_index)
            .map_or_else(String::new, |warning| {
                format!(
                    "Section link warning {} of {}\n{warning}",
                    self.warning_index + 1,
                    warnings.len()
                )
            });
        for (key, value) in [
            ("inspectWarning", text.into()),
            ("inspectHasWarning", (!warnings.is_empty()).into()),
            ("inspectMoreWarnings", (warnings.len() > 1).into()),
        ] {
            chrome
                .write_state(key, value)
                .expect("inspector warning controls");
        }
    }

    fn update(&mut self, document: &Engine, version: (u64, u64)) {
        if self.version.map(|(generation, _)| generation) != Some(version.0) {
            self.page = 0;
            self.selected = None;
            self.picking = false;
            self.pick_press = None;
        }
        self.version = Some(version);
        self.content = match self.selected.and_then(|id| element_details(document, id)) {
            Some(details) => details,
            None => {
                if self.selected.take().is_some() {
                    self.page = 0;
                }
                serde_json::to_string_pretty(document.state_values()).expect("JSON state")
            }
        };
        self.page_ends.clear();
        let mut lines = 0;
        let mut chars = 0;
        for (start, ch) in self.content.char_indices() {
            chars += 1;
            lines += usize::from(ch == '\n');
            // Bound both pretty-printed records and a single long string.
            if lines == 6 || chars == 240 {
                self.page_ends.push(start + ch.len_utf8());
                chars = 0;
                lines = 0;
            }
        }
        if chars > 0 {
            self.page_ends.push(self.content.len());
        }
        self.page = self.page.min(self.page_ends.len() - 1);
    }

    fn present(&self, chrome: &mut Engine) {
        let start = if self.page == 0 {
            0
        } else {
            self.page_ends[self.page - 1]
        };
        let end = self.page_ends[self.page];
        let pages = self.page_ends.len();
        for (key, value) in [
            ("inspectPicking", self.picking.into()),
            ("inspectElement", self.selected.is_some().into()),
            (
                "inspectJson",
                self.content[start..end].trim_end_matches('\n').into(),
            ),
            ("inspectPaged", (pages > 1).into()),
            ("inspectPage", format!("{} / {pages}", self.page + 1).into()),
            ("inspectPrevious", (self.page > 0).into()),
            ("inspectNext", (self.page + 1 < pages).into()),
        ] {
            chrome.write_state(key, value).expect("inspector controls");
        }
    }
}

impl BrowserBar {
    pub(crate) fn show_inspector(&mut self, open: bool) {
        self.inspector = open.then(Inspector::default);
        self.engine.write_state("inspectOpen", open.into()).unwrap();
        if !open {
            self.engine.write_state("inspectJson", "".into()).unwrap();
        }
    }
}

impl App {
    fn inspector_version(&self) -> (u64, u64) {
        (
            self.document_generation,
            self.engine.metrics().state_write_count,
        )
    }

    pub(crate) fn inspector_needs_refresh(&self) -> bool {
        self.bar.inspector.as_ref().is_some_and(|panel| {
            panel.version != Some(self.inspector_version())
                || panel
                    .selected
                    .is_some_and(|id| self.engine.node(id).is_none())
        })
    }

    pub(crate) fn publish_last_action(&mut self) -> bool {
        let Some(text) = self
            .view
            .last_action
            .as_mut()
            .and_then(|report| report.pending.take())
        else {
            return false;
        };
        self.bar
            .engine
            .write_state("lastAction", text.into())
            .expect("last action text")
            .state_changed
    }

    pub(crate) fn refresh_inspector(&mut self) {
        self.publish_last_action();
        if self.inspector_needs_refresh() {
            let version = self.inspector_version();
            let panel = self.bar.inspector.as_mut().unwrap();
            if panel.version.map(|(generation, _)| generation) != Some(version.0) {
                panel.warning_index = 0;
                panel.present_warning(&mut self.bar.engine, &self.engine.section_link_warnings);
            }
            panel.update(&self.engine, version);
            panel.present(&mut self.bar.engine);
        }
    }

    pub(crate) fn inspector_command(&mut self, command: &str) -> bool {
        if command == "inspect-toggle" {
            self.bar.show_inspector(self.bar.inspector.is_none());
            self.refresh_inspector();
            return true;
        }
        self.refresh_inspector();
        let version = self.inspector_version();
        let Some(panel) = &mut self.bar.inspector else {
            return false;
        };
        match command {
            "inspect-next-warning" if self.engine.section_link_warnings.len() > 1 => {
                panel.warning_index =
                    (panel.warning_index + 1) % self.engine.section_link_warnings.len();
                panel.present_warning(&mut self.bar.engine, &self.engine.section_link_warnings);
            }
            "inspect-pick" => {
                panel.picking = !panel.picking;
                panel.pick_press = None;
                self.view.select_popup = None;
                self.pointer.pressed = None;
            }
            "inspect-state" => {
                panel.picking = false;
                panel.pick_press = None;
                panel.selected = None;
                panel.page = 0;
                panel.update(&self.engine, version);
            }
            "inspect-previous" if panel.page > 0 => panel.page -= 1,
            "inspect-next" if panel.page + 1 < panel.page_ends.len() => panel.page += 1,
            _ => return false,
        }
        panel.present(&mut self.bar.engine);
        true
    }

    pub(crate) fn picking_element(&self) -> bool {
        self.bar.inspector.as_ref().is_some_and(|panel| {
            panel.picking
                && panel
                    .version
                    .is_some_and(|(generation, _)| generation == self.document_generation)
        })
    }

    pub(crate) fn pick_element(&mut self, id: NodeId) {
        let version = self.inspector_version();
        let panel = self.bar.inspector.as_mut().expect("active picker");
        panel.selected = Some(id);
        panel.page = 0;
        panel.picking = false;
        panel.pick_press = None;
        panel.update(&self.engine, version);
        panel.present(&mut self.bar.engine);
    }

    pub(crate) fn pick_pointer(&mut self, state: ElementState, scale: f64) -> bool {
        if !self.picking_element() || self.bar.pointer.pressed.is_some() {
            return false;
        }
        let hit = self
            .pointer
            .position
            .and_then(|pos| self.view.element_at(pos, scale, |_| true));
        let panel = self.bar.inspector.as_mut().unwrap();
        match state {
            ElementState::Pressed => panel.pick_press = hit,
            ElementState::Released => {
                if let Some(pressed) = panel.pick_press.take() {
                    if hit == Some(pressed) {
                        self.pick_element(pressed);
                    }
                    return true;
                }
            }
        }
        hit.is_some()
    }
}

#[cfg(test)]
mod tests {
    use crate::reload_tests::{DocumentFile, app};
    use serde_json::json;

    #[test]
    fn warnings_cycle_and_refresh_with_the_document() {
        let mut document = json!({"version":1,"title":"Links","root":{"type":"container","children":[
            {"type":"link","label":"First","target":"missing","children":[{"type":"text","text":"Go"}]},
            {"type":"link","text":"Second","target":"other"}]}});
        let file = DocumentFile::new(&document);
        let mut app = app(Some(file.0.clone()));
        app.inspector_command("inspect-toggle");
        let warning = |app: &crate::App| {
            app.bar
                .engine
                .state("inspectWarning")
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        };
        assert!(warning(&app).contains("First"));
        assert!(app.inspector_command("inspect-next-warning") && warning(&app).contains("Second"));
        assert!(app.inspector_command("inspect-next-warning") && warning(&app).contains("First"));
        document["root"]["children"] = json!([]);
        file.write(&document.to_string());
        app.reload().unwrap();
        app.refresh_inspector();
        assert!(warning(&app).is_empty());
        assert_eq!(
            app.bar.engine.state("inspectHasWarning"),
            Some(&json!(false))
        );
        assert!(!app.inspector_command("inspect-next-warning"));
    }

    #[test]
    fn picked_repeat_row_tracks_conditional_reads_and_removal() {
        let journal =
            serde_json::from_str(include_str!("../../../examples/reading-journal.json")).unwrap();
        let file = DocumentFile::new(&journal);
        let mut app = app(Some(file.0.clone()));
        app.inspector_command("inspect-toggle");
        let repeat = app.engine.find("books").unwrap();
        app.pick_element(repeat);
        assert_eq!(
            app.bar.engine.state("inspectJson"),
            Some(&json!("Type  repeat\nID  books\nState reads  books"))
        );
        let row = app.engine.find_repeated(repeat, "starter", "book").unwrap();
        app.pick_element(row);
        assert_eq!(
            app.bar.engine.state("inspectJson"),
            Some(&json!(
                "Type  container\nID  book\nState reads  hideFinished"
            ))
        );
        app.engine.write_state("hideFinished", true.into()).unwrap();
        app.refresh_inspector();
        assert_eq!(
            app.bar.engine.state("inspectJson"),
            Some(&json!(
                "Type  container\nID  book\nState reads  books[\"starter\"].finished, hideFinished"
            ))
        );
        app.engine.remove_item("books", "starter").unwrap();
        app.refresh_inspector();
        assert_eq!(app.bar.engine.state("inspectElement"), Some(&json!(false)));
    }

    #[test]
    fn pages_cover_unicode_state_and_follow_unbound_writes() {
        let file = DocumentFile::new(
            &json!({"version":1,"title":"Inspect","state":{"note":"🐈".repeat(730)},"root":{"type":"text","text":"Document"}}),
        );
        let mut app = app(Some(file.0.clone()));
        app.inspector_command("inspect-toggle");
        let mut displayed = String::new();
        loop {
            displayed.push_str(
                app.bar
                    .engine
                    .state("inspectJson")
                    .unwrap()
                    .as_str()
                    .unwrap(),
            );
            if !app.inspector_command("inspect-next") {
                break;
            }
        }
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&displayed).unwrap(),
            json!(app.engine.state_values())
        );
        assert!(!app.inspector_needs_refresh());
        let write = app.engine.write_state("note", "edited".into()).unwrap();
        assert!(!write.view_changed && app.inspector_needs_refresh());
        app.refresh_inspector();
        assert_eq!(app.bar.engine.state("inspectPage"), Some(&json!("1 / 1")));
        assert!(
            app.bar
                .engine
                .state("inspectJson")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("edited")
        );
        app.engine.write_state("note", "edited".into()).unwrap();
        assert!(!app.inspector_needs_refresh());
        app.inspector_command("inspect-toggle");
        assert_eq!(app.bar.engine.state("inspectJson"), Some(&json!("")));
    }
}
