//! Browser-owned search over the text actually laid out in the current document.
use crate::{
    App,
    view::{BUTTON_PADDING, View, display_text},
};
use json_browser_engine::{Engine, NodeId};
use parley::{Affinity, Cursor, Selection};
use std::ops::Range;
use vello_cpu::kurbo::Rect;
use winit::{
    event::ElementState,
    keyboard::{Key, NamedKey},
};

#[derive(Default)]
pub(crate) struct Find {
    query: String,
    needle: String,
    layout_pass: Option<u64>,
    // Keep one count per matching node, even for a very repetitive document.
    groups: Vec<(NodeId, usize)>,
    total: usize,
    current: usize,
    moved: bool,
    return_focus: Option<NodeId>,
    active: Option<Highlight>,
}

pub(crate) struct Highlight {
    node: NodeId,
    pub rects: Vec<Rect>,
    pub offset_x: f64,
}

fn lowercase(s: &str) -> String {
    s.chars().flat_map(char::to_lowercase).collect()
}

// Lowercasing can change UTF-8 length (e.g. ẞ). Parley needs original byte offsets.
fn original_range(text: &str, folded: Range<usize>) -> Range<usize> {
    if text.is_ascii() {
        return folded;
    }
    let mut offset = 0;
    let mut start = 0;
    for (i, c) in text.char_indices() {
        let next = offset + c.to_lowercase().map(char::len_utf8).sum::<usize>();
        if (offset..next).contains(&folded.start) {
            start = i;
        }
        if next >= folded.end {
            return start..i + c.len_utf8();
        }
        offset = next;
    }
    unreachable!("match belongs to this text");
}

impl Find {
    fn refresh(&mut self, view: &View, engine: &Engine, query: &str) -> bool {
        let new_query = query != self.query;
        let changed = self.layout_pass != Some(view.metrics.layout_pass_count);
        if !new_query && !changed && !self.moved {
            return false;
        }
        if new_query {
            self.query = query.to_owned();
            self.needle = lowercase(query);
            self.current = 0;
        }
        if new_query || changed {
            self.layout_pass = Some(view.metrics.layout_pass_count);
            self.groups.clear();
            self.total = 0;
            if !self.needle.is_empty() {
                for &id in &view.order {
                    if !view.rects.contains_key(&id) || view.text(id).is_none() {
                        continue;
                    }
                    let text = display_text(engine.node(id).unwrap());
                    let count = lowercase(&text).matches(&self.needle).count();
                    if count != 0 {
                        self.groups.push((id, count));
                        self.total += count;
                    }
                }
            }
            self.current = self.current.min(self.total.saturating_sub(1));
        }
        self.moved = false;
        self.active = self.highlight(view, engine);
        true
    }

    fn highlight(&self, view: &View, engine: &Engine) -> Option<Highlight> {
        let mut index = self.current;
        for &(node, count) in &self.groups {
            if index >= count {
                index -= count;
                continue;
            }
            let text = display_text(engine.node(node)?);
            let (start, _) = lowercase(&text).match_indices(&self.needle).nth(index)?;
            let range = original_range(&text, start..start + self.needle.len());
            let layout = &view.text(node)?.paragraph;
            let selection = Selection::new(
                Cursor::from_byte_index(layout, range.start, Affinity::Downstream),
                Cursor::from_byte_index(layout, range.end, Affinity::Upstream),
            );
            let rects: Vec<_> = selection
                .geometry(layout)
                .into_iter()
                .map(|(r, _)| Rect::new(r.x0, r.y0, r.x1, r.y1))
                .collect();
            let width = (view.rects[&node].width() - 2. * f64::from(BUTTON_PADDING)).max(0.);
            let offset_x = rects
                .first()
                .map_or(0., |r| (r.x1 - width).min(r.x0).max(0.));
            return Some(Highlight {
                node,
                rects,
                offset_x,
            });
        }
        None
    }

    fn count_label(&self) -> String {
        if self.query.is_empty() {
            String::new()
        } else if self.total == 0 {
            "No matches".into()
        } else {
            format!("{} of {}", self.current + 1, self.total)
        }
    }
}

impl View {
    pub(crate) fn find_highlight(&self, node: NodeId) -> Option<&Highlight> {
        self.find
            .as_ref()?
            .active
            .as_ref()
            .filter(|h| h.node == node)
    }

    pub(crate) fn editor_offset(&self, node: NodeId) -> f64 {
        if self.input.focused == Some(node) {
            self.input.offset_x
        } else {
            self.find_highlight(node).map_or(0., |h| h.offset_x)
        }
    }
}

impl App {
    pub(super) fn find_key(
        &mut self,
        key: &Key,
        state: ElementState,
        repeat: bool,
    ) -> Option<bool> {
        let mods = self.view.input.modifiers;
        let primary = mods.control_key() || mods.super_key();
        let pressed = state == ElementState::Pressed && !repeat;
        if primary
            && !mods.shift_key()
            && !mods.alt_key()
            && matches!(key, Key::Character(c) if c.eq_ignore_ascii_case("f"))
        {
            if pressed {
                self.open_find();
            }
            return Some(pressed);
        }
        self.view.find.as_ref()?;
        if primary || mods.alt_key() {
            return None;
        }
        if *key == Key::Named(NamedKey::Escape) {
            return Some(pressed && self.close_find());
        }
        if self.bar_focus
            && self.bar.view.input.focused == self.bar.engine.find("find-query")
            && *key == Key::Named(NamedKey::Enter)
        {
            return Some(pressed && self.step_find(mods.shift_key()));
        }
        None
    }

    fn open_find(&mut self) {
        let find = self.view.find.get_or_insert_with(Default::default);
        find.moved = true;
        if !self.bar_focus {
            find.return_focus = self.view.input.focused;
        }
        self.view.set_focus(&self.engine, None, false);
        self.pointer.pressed = None;
        self.bar.pointer.pressed = None;
        self.bar_focus = true;
        self.bar
            .engine
            .write_state("findOpen", true.into())
            .expect("browser flag");
        let viewport = self.bar.view.viewport_rect();
        self.bar
            .view
            .sync(
                &mut self.bar.engine,
                viewport.width() as f32,
                viewport.height() as f32,
            )
            .expect("layout of built-in find field");
        let id = self.bar.engine.find("find-query").unwrap();
        self.bar.view.set_focus(&self.bar.engine, Some(id), true);
        self.bar
            .view
            .accessibility_selection(&self.bar.engine, 0, usize::MAX);
    }

    pub(super) fn close_find(&mut self) -> bool {
        let Some(find) = self.view.find.take() else {
            return false;
        };
        if self.bar_focus {
            self.bar.view.set_focus(&self.bar.engine, None, false);
            self.bar_focus = false;
            self.view.set_focus(&self.engine, find.return_focus, true);
        }
        for (key, value) in [
            ("findOpen", false.into()),
            ("findQuery", "".into()),
            ("findCount", "".into()),
        ] {
            self.bar
                .engine
                .write_state(key, value)
                .expect("browser find state");
        }
        true
    }

    pub(super) fn step_find(&mut self, reverse: bool) -> bool {
        let Some(find) = self.view.find.as_mut().filter(|f| f.total > 0) else {
            return false;
        };
        find.current = if reverse {
            (find.current + find.total - 1) % find.total
        } else {
            (find.current + 1) % find.total
        };
        find.moved = true;
        true
    }

    pub(super) fn sync_find(&mut self) -> bool {
        let Some(mut find) = self.view.find.take() else {
            return false;
        };
        let query = self
            .bar
            .engine
            .state("findQuery")
            .unwrap()
            .as_str()
            .unwrap();
        let changed = find.refresh(&self.view, &self.engine, query);
        if changed
            && self.bar_focus
            && let Some(h) = &find.active
            && let Some(r) = h.rects.first()
        {
            let inset = if self.engine.node(h.node).unwrap().kind.is_focusable() {
                f64::from(BUTTON_PADDING)
            } else {
                0.
            };
            let top = self.view.rects[&h.node].y0 + inset + r.y0;
            let offset = self.view.scroll_y();
            let height = self.view.viewport_rect().height();
            if top < offset || r.height() >= height {
                self.view.scroll_by(top - offset);
            } else if top + r.height() > offset + height {
                self.view.scroll_by(top + r.height() - height - offset);
            }
        }
        let count_changed = changed
            && self
                .bar
                .engine
                .write_state("findCount", find.count_label().into())
                .expect("browser count")
                .view_changed;
        self.view.find = Some(find);
        count_changed
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{browser::NavigationKind, reload_tests};
    use serde_json::json;
    use winit::keyboard::ModifiersState;

    #[test]
    fn find_tracks_rendered_text_visibility_navigation_and_document_changes() {
        let doc = json!({"version":1,"title":"Search","state":{"show":false,"title":"Äpfel ÄPFEL"},
        "root":{"type":"container","children":[
            {"type":"input","id":"title","value":{"state":"title"}},
            {"type":"container","bindings":{"visible":{"state":"show"}},"children":[
                {"type":"button","text":"Äpfel","onClick":{"action":"toggle","path":"show"}}
            ]}
        ]}});
        let file = reload_tests::DocumentFile::new(&doc);
        let mut app = reload_tests::app(Some(file.0.clone()));
        app.sync_views(650., 400.).unwrap();
        let id = app.engine.find("title").unwrap();
        app.view.set_focus(&app.engine, Some(id), true);
        app.view.input.modifiers = ModifiersState::CONTROL;
        assert!(app.keyboard_input(
            &Key::Character("f".into()),
            None,
            ElementState::Pressed,
            false
        ));
        app.view.input.modifiers = ModifiersState::empty();
        let type_key = |app: &mut App, s: &str| {
            app.keyboard_input(
                &Key::Character(s.into()),
                Some(s),
                ElementState::Pressed,
                false,
            )
        };
        assert!(type_key(&mut app, "äpfel"));
        let count = |app: &mut App| {
            app.sync_views(650., 400.).unwrap();
            app.bar
                .engine
                .state("findCount")
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        };
        assert_eq!(count(&mut app), "1 of 2");
        let first = app.view.find_highlight(id).unwrap().rects[0];
        app.view.input.modifiers = ModifiersState::SHIFT;
        assert!(app.keyboard_input(
            &Key::Named(NamedKey::Enter),
            None,
            ElementState::Pressed,
            false
        ));
        assert_eq!(count(&mut app), "2 of 2");
        assert!(app.view.find_highlight(id).unwrap().rects[0].x0 > first.x0);
        app.engine.write_state("show", true.into()).unwrap();
        assert_eq!(count(&mut app), "2 of 3");
        app.engine.write_state("title", "Renamed".into()).unwrap();
        assert_eq!(count(&mut app), "1 of 1");
        app.engine.write_state("show", false.into()).unwrap();
        assert_eq!(count(&mut app), "No matches");
        app.view.input.modifiers = ModifiersState::empty();
        assert!(app.keyboard_input(
            &Key::Named(NamedKey::Escape),
            None,
            ElementState::Pressed,
            false
        ));
        assert_eq!(app.view.input.focused, Some(id));
        assert!(app.view.find.is_none());
        app.open_find();
        let engine = crate::load(Some(&file.0)).unwrap();
        app.commit_document(engine, None, "test", NavigationKind::Push)
            .unwrap();
        assert!(app.view.find.is_none());
        assert_eq!(app.bar.engine.state("findOpen"), Some(&false.into()));
    }

    #[test]
    fn unicode_matches_use_original_byte_offsets() {
        let text = "ẞ İ Gebühren";
        let folded = lowercase(text);
        let start = folded.find("gebühren").unwrap();
        assert_eq!(&text[original_range(text, start..folded.len())], "Gebühren");
    }
}
