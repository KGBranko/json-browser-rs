//! Focus and selection are presentation state; editable values live in the engine.
use crate::undo::{Change, Histories, MAX_BYTES, SelectionState};
use crate::view::{BUTTON_PADDING, PointerInput, View};
use json_browser_engine::{Engine, Kind, NodeId};
use json_browser_protocol::Error;
use parley::{Affinity, Selection};
use winit::{
    event::ElementState,
    keyboard::{Key, ModifiersState, NamedKey},
};

#[derive(Default)]
pub struct KeyboardInput {
    pub focused: Option<NodeId>,
    /// Read-only text shares the selection geometry, without taking editor focus.
    pub document_text: Option<NodeId>,
    pub selection: Selection,
    pub offset_x: f64,
    pub focus_visible: bool,
    pub held: Option<(NodeId, NamedKey)>,
    pub modifiers: ModifiersState,
    pending_selection: Option<SelectionState>,
}

impl View {
    /// Only the host's explicit editing-key dispatch calls this operation.
    pub fn clipboard_action(
        &mut self,
        engine: &mut Engine,
        clipboard: &mut crate::clipboard::Clipboard,
        action: crate::clipboard::Action,
    ) -> Result<bool, Error> {
        use crate::clipboard::{Action, pasted_text};
        self.sync_focus(engine);
        let Some(id) = self.input.document_text.or(self.input.focused) else {
            return Ok(false);
        };
        let node = engine.node(id).unwrap();
        if !(node.kind.is_text_editable()
            || self.input.document_text == Some(id) && action == Action::Copy)
        {
            return Ok(false);
        }
        let range = self.input.selection.text_range();
        let value = node.text.as_deref().unwrap();
        match action {
            Action::Copy | Action::Cut => {
                if range.is_empty() {
                    return Ok(false);
                }
                clipboard.write_text(&value[range])?;
                if action == Action::Cut {
                    return self.replace_selection(engine, "");
                }
                Ok(false)
            }
            Action::Paste => {
                let raw = clipboard.read_text()?;
                if matches!(node.kind, Kind::Number(_)) && !raw.bytes().all(|b| b.is_ascii_digit())
                {
                    return Ok(false);
                }
                let text = pasted_text(&raw, matches!(node.kind, Kind::Textarea(_)))?;
                // Empty or control-only clipboard text must not erase a selection.
                if text.is_empty() {
                    return Ok(false);
                }
                if value.len() - range.len() + text.len() > crate::clipboard::MAX_CLIPBOARD_BYTES {
                    return Err(Error("pasted value exceeds 2 MiB".into()));
                }
                self.replace_selection(engine, &text)
            }
        }
    }

    pub fn set_focus(&mut self, engine: &Engine, target: Option<NodeId>, keyboard: bool) -> bool {
        let target = target.filter(|id| engine.is_focus_target(*id));
        if self.input.focused != target {
            self.select_popup = None;
        }
        let visible = keyboard && target.is_some();
        let cleared_text = self.input.document_text.take().is_some();
        let changed = cleared_text
            || self.input.focused != target
            || self.input.focus_visible != visible
            || self.input.held.is_some();
        self.input.held = None;
        if self.input.focused != target {
            self.input.focused = target;
            self.input.offset_x = 0.0;
            self.input.pending_selection = None;
            self.input.selection = target
                .and_then(|id| self.text(id))
                .map_or_else(Selection::default, |text| {
                    Selection::from_byte_index(&text.paragraph, usize::MAX, Affinity::Upstream)
                });
        }
        self.input.focus_visible = visible;
        self.sync_focus(engine);
        changed
    }

    pub fn sync_focus(&mut self, engine: &Engine) {
        self.sync_select_popup(engine);
        if let Some(id) = self.input.document_text {
            if self.rects.contains_key(&id) {
                self.input.selection = self
                    .input
                    .selection
                    .refresh(&self.text(id).unwrap().paragraph);
            } else {
                self.input.document_text = None;
            }
        }
        let Some(id) = self.input.focused else {
            return;
        };
        if !engine.is_focus_target(id) {
            self.input = KeyboardInput {
                modifiers: self.input.modifiers,
                ..Default::default()
            };
            return;
        }
        if !engine.node(id).unwrap().kind.is_text_editable() {
            return;
        }
        let pending = self.input.pending_selection.take();
        let text = self.text(id).unwrap();
        let selection = pending.map_or_else(
            || self.input.selection.refresh(&text.paragraph),
            |selection| selection.resolve(&text.paragraph),
        );
        let caret = selection.focus().geometry(&text.paragraph, 1.5);
        let width = (self.rects[&id].width() - 2.0 * f64::from(BUTTON_PADDING)).max(0.0);
        let mut offset = self.input.offset_x;
        if caret.x0 < offset {
            offset = caret.x0;
        }
        if caret.x1 > offset + width {
            offset = caret.x1 - width;
        }
        self.input.offset_x = offset.clamp(
            0.0,
            (f64::from(text.paragraph.width()) + 1.5 - width).max(0.0),
        );
        self.input.selection = selection;
        if pending.is_some() {
            // Editing can grow a bound label above this field. Reveal after
            // layout, without forcing focused controls to follow wheel scrolling.
            if matches!(engine.node(id).unwrap().kind, Kind::Textarea(_)) {
                self.reveal_caret(id);
            } else {
                self.reveal_control(id);
            }
        }
    }

    pub fn reveal_caret(&mut self, id: NodeId) -> bool {
        let caret = self
            .input
            .selection
            .focus()
            .geometry(&self.text(id).unwrap().paragraph, 1.5);
        let y0 = self.rects[&id].y0 + f64::from(BUTTON_PADDING) + caret.y0;
        let y1 = y0 + caret.height().max(1.0);
        let height = self.viewport_rect().height();
        let offset = self.scroll_y();
        let target = if y0 < offset {
            y0
        } else if y1 > offset + height {
            y1 - height
        } else {
            offset
        };
        self.scroll_by(target - offset)
    }

    pub fn focus_step(&mut self, engine: &Engine, reverse: bool) -> bool {
        let controls: Vec<_> = self
            .order
            .iter()
            .copied()
            .filter(|id| {
                engine.is_interactive(*id)
                    || self.input.focused == Some(*id) && engine.is_focus_target(*id)
            })
            .collect();
        if controls.is_empty() {
            return self.set_focus(engine, None, true);
        }
        let current = controls
            .iter()
            .position(|id| Some(*id) == self.input.focused);
        let index = match (current, reverse) {
            (None, false) => 0,
            (None, true) => controls.len() - 1,
            (Some(i), false) => (i + 1) % controls.len(),
            (Some(i), true) => (i + controls.len() - 1) % controls.len(),
        };
        let id = controls[index];
        let changed = self.set_focus(engine, Some(id), true);
        changed
            | if matches!(engine.node(id).unwrap().kind, Kind::Textarea(_)) {
                self.reveal_caret(id)
            } else {
                self.reveal_control(id)
            }
    }

    pub fn reveal_control(&mut self, id: NodeId) -> bool {
        let Some(rect) = self.rects.get(&id).copied() else {
            return false;
        };
        let height = self.viewport_rect().height();
        let offset = self.scroll_y();
        let target = if rect.y0 < offset || rect.height() > height {
            rect.y0
        } else if rect.y1 > offset + height {
            rect.y1 - height
        } else {
            offset
        };
        self.scroll_by(target - offset)
    }

    pub fn focus_at_pointer(&mut self, engine: &Engine, physical: (f64, f64), scale: f64) -> bool {
        let target = self.hit_test(engine, physical, scale);
        let already_focused = target == self.input.focused;
        let offset = target.map_or(0., |id| self.editor_offset(id));
        let before = (self.input.selection.anchor(), self.input.selection.focus());
        let mut changed = self.set_focus(engine, target, false);
        if let Some(id) = target.filter(|id| engine.node(*id).unwrap().kind.is_text_editable()) {
            let (x, y) = self.text_point(id, physical, scale, offset);
            let paragraph = &self.text(id).unwrap().paragraph;
            self.input.selection = if already_focused && self.input.modifiers.shift_key() {
                self.input.selection.shift_click_extension(paragraph, x, y)
            } else {
                Selection::from_point(paragraph, x, y)
            };
            self.sync_focus(engine);
            changed |= before != (self.input.selection.anchor(), self.input.selection.focus());
        }
        changed
    }

    pub fn select_document_text(&mut self, id: NodeId, physical: (f64, f64), scale: f64) {
        self.input.document_text = Some(id);
        let (x, y) = self.text_point(id, physical, scale, 0.0);
        self.input.selection = Selection::from_point(&self.text(id).unwrap().paragraph, x, y);
    }

    fn text_point(&self, id: NodeId, physical: (f64, f64), scale: f64, offset: f64) -> (f32, f32) {
        let rect = self.rects[&id];
        let point = self.logical_point(physical, scale);
        let inset = if self.input.document_text == Some(id) {
            0.0
        } else {
            f64::from(BUTTON_PADDING)
        };
        let x = point.x - rect.x0 - inset + offset;
        let y = point.y - self.origin_y + self.scroll_y() - rect.y0 - inset;
        (x as f32, y as f32)
    }

    pub fn drag_selection(&mut self, engine: &Engine, pointer: &PointerInput, scale: f64) -> bool {
        let (Some(id), Some(position)) = (pointer.pressed, pointer.position) else {
            return false;
        };
        let id = self.input.document_text.unwrap_or(id);
        let editable = self.input.focused == Some(id)
            && engine
                .node(id)
                .is_some_and(|node| node.kind.is_text_editable());
        if self.input.document_text != Some(id) && !editable {
            return false;
        }
        let (x, y) = self.text_point(id, position, scale, self.input.offset_x);
        let before = self.input.selection;
        let next = before.extend_to_point(&self.text(id).unwrap().paragraph, x, y);
        if next.focus() == before.focus() {
            return false;
        }
        self.input.selection = next;
        self.sync_focus(engine);
        true
    }

    pub fn reveal_focused_control(&mut self, engine: &Engine, id: NodeId) -> bool {
        let node = engine.node(id).unwrap();
        if node.heading_level.is_some() {
            return self
                .rects
                .get(&id)
                .copied()
                .is_some_and(|rect| self.scroll_by(rect.y0 - self.scroll_y()));
        }
        if matches!(node.kind, Kind::Textarea(_)) {
            self.reveal_caret(id)
        } else {
            self.reveal_control(id)
        }
    }

    pub fn accessibility_edit(
        &mut self,
        engine: &mut Engine,
        text: &str,
        all: bool,
    ) -> Result<bool, Error> {
        self.sync_focus(engine);
        let Some(id) = self.input.focused else {
            return Ok(false);
        };
        let node = engine.node(id).unwrap();
        let value = node.text.as_deref().unwrap();
        if matches!(node.kind, Kind::Number(_)) && !text.bytes().all(|b| b.is_ascii_digit()) {
            return Ok(false);
        }
        let text = crate::clipboard::pasted_text(text, matches!(node.kind, Kind::Textarea(_)))?;
        let range = if all {
            0..value.len()
        } else {
            self.input.selection.text_range()
        };
        if value.len() - range.len() + text.len() > crate::clipboard::MAX_CLIPBOARD_BYTES {
            return Err(Error("accessible edit exceeds 2 MiB".into()));
        }
        self.replace_range(engine, range, &text)
    }

    pub fn accessibility_selection(&mut self, engine: &Engine, anchor: usize, focus: usize) {
        let id = self.input.focused.unwrap();
        let paragraph = &self.text(id).unwrap().paragraph;
        self.input.selection = Selection::new(
            parley::Cursor::from_byte_index(paragraph, anchor, Affinity::Downstream),
            parley::Cursor::from_byte_index(paragraph, focus, Affinity::Downstream),
        );
        self.sync_focus(engine);
        self.reveal_focused_control(engine, id);
    }

    fn replace_selection(&mut self, engine: &mut Engine, text: &str) -> Result<bool, Error> {
        self.replace_range(engine, self.input.selection.text_range(), text)
    }

    fn replace_range(
        &mut self,
        engine: &mut Engine,
        range: std::ops::Range<usize>,
        text: &str,
    ) -> Result<bool, Error> {
        let Some(id) = self.input.focused else {
            return Ok(false);
        };
        let node = engine.node(id).unwrap();
        if !node.kind.is_text_editable() {
            return Ok(false);
        }
        self.edit_history.reconcile(engine);
        let current = node.text.as_deref().unwrap();
        let numeric = matches!(node.kind, Kind::Number(_));
        let range = if numeric && current == "0" && range.is_empty() && !text.is_empty() {
            0..1
        } else {
            range
        };
        let mut value = current.to_owned();
        value.replace_range(range.clone(), text);
        let mut caret = range.start + text.len();
        // A numeric edit can change the displayed digits outside the selected range.
        // Record its canonical before/after strings so undo uses displayed offsets.
        if numeric {
            if !value.bytes().all(|b| b.is_ascii_digit()) {
                return Ok(false);
            }
            let digits = value.trim_start_matches('0');
            caret = caret.saturating_sub(value.len() - digits.len());
            value = if digits.is_empty() {
                "0".into()
            } else {
                digits.into()
            };
            if value.parse::<u64>().is_err() {
                return Ok(false);
            }
        }
        let after = SelectionState::caret(caret);
        let (start, removed, inserted) = if numeric {
            (0, current, value.as_str())
        } else {
            (range.start, &current[range.clone()], text)
        };
        let change = (removed.len() + inserted.len() <= MAX_BYTES).then(|| Change {
            start,
            removed: removed.into(),
            inserted: inserted.into(),
            before: SelectionState::capture(self.input.selection),
            after,
        });
        let result = engine.edit_text(id, value)?;
        if result.state_changed {
            self.edit_history
                .record(id, Histories::revision(engine, id).unwrap(), change);
        }
        self.input.pending_selection = Some(after);
        Ok(result.view_changed || !range.is_empty())
    }

    fn replay_edit(&mut self, engine: &mut Engine, redo: bool) -> Result<bool, Error> {
        let Some(id) = self.input.focused else {
            return Ok(false);
        };
        self.edit_history.reconcile(engine);
        let Some(mut history) = self.edit_history.take(id) else {
            return Ok(false);
        };
        let change = if redo {
            history.redo.last()
        } else {
            history.undo.back()
        };
        let Some(change) = change else {
            self.edit_history.put(history);
            return Ok(false);
        };
        let (remove, insert, selection) = if redo {
            (&change.removed, &change.inserted, change.after)
        } else {
            (&change.inserted, &change.removed, change.before)
        };
        let mut value = engine.node(id).unwrap().text.clone().unwrap();
        value.replace_range(change.start..change.start + remove.len(), insert);
        let result = engine.edit_text(id, value);
        if let Ok(result) = &result
            && result.state_changed
        {
            if redo {
                history.undo.push_back(history.redo.pop().unwrap());
            } else {
                history.redo.push(history.undo.pop_back().unwrap());
            }
            history.revision = Histories::revision(engine, id).unwrap();
            self.input.pending_selection = Some(selection);
        }
        self.edit_history.put(history);
        result.map(|result| result.view_changed)
    }

    /// Caller synchronizes layout first, including text changed by prior events.
    pub fn keyboard_input(
        &mut self,
        engine: &mut Engine,
        key: &Key,
        text: Option<&str>,
        state: ElementState,
        repeat: bool,
    ) -> Result<bool, Error> {
        self.sync_focus(engine);
        if state == ElementState::Released {
            if self
                .input
                .held
                .is_some_and(|(_, held)| key == &Key::Named(held))
            {
                let (id, _) = self.input.held.take().unwrap();
                if self.input.focused == Some(id) && engine.node(id).is_some() {
                    self.activate_control(engine, id)?;
                }
                return Ok(true); // Clear keyboard pressed feedback even for a no-op.
            }
            return Ok(false);
        }
        let modifiers = self.input.modifiers;
        let shortcut = modifiers.control_key() || modifiers.super_key();
        if key == &Key::Named(NamedKey::Tab) && !shortcut && !modifiers.alt_key() {
            if !repeat {
                self.select_popup = None;
            }
            return Ok(!repeat && self.focus_step(engine, modifiers.shift_key()));
        }
        if key == &Key::Named(NamedKey::Escape) {
            if self.select_popup.take().is_some() {
                self.input.held = None;
                return Ok(true);
            }
            return Ok(self.set_focus(engine, None, false));
        }
        let Some(id) = self.input.focused else {
            return Ok(false);
        };
        if matches!(engine.node(id).unwrap().kind, Kind::Select { .. })
            && !shortcut
            && !modifiers.alt_key()
            && let Key::Named(
                named @ (NamedKey::ArrowDown | NamedKey::ArrowUp | NamedKey::Home | NamedKey::End),
            ) = key
        {
            return self.select_key(engine, id, *named);
        }
        if !engine.is_interactive(id) {
            return Ok(false);
        }
        if !engine.node(id).unwrap().kind.is_text_editable() {
            if matches!(key, Key::Named(NamedKey::Enter | NamedKey::Space))
                && !(key == &Key::Named(NamedKey::Space)
                    && engine.node(id).unwrap().kind.link_destination().is_some())
                && !shortcut
                && !modifiers.alt_key()
                && !repeat
                && self.input.held.is_none()
            {
                let Key::Named(named) = key else {
                    unreachable!()
                };
                self.input.held = Some((id, *named));
                return Ok(true);
            }
            return Ok(false);
        }
        if modifiers.alt_key() {
            return Ok(false);
        }
        if shortcut && let Key::Character(c) = key {
            if c.eq_ignore_ascii_case("z") {
                return if repeat {
                    Ok(false)
                } else {
                    self.replay_edit(engine, modifiers.shift_key())
                };
            }
            if c.eq_ignore_ascii_case("y") && !modifiers.shift_key() {
                return if repeat {
                    Ok(false)
                } else {
                    self.replay_edit(engine, true)
                };
            }
        }
        let multiline = matches!(engine.node(id).unwrap().kind, Kind::Textarea(_));
        let paragraph = &self.text(id).unwrap().paragraph;
        let selection = self.input.selection;
        let next = match key {
            Key::Named(NamedKey::ArrowLeft) if !shortcut => {
                Some(selection.previous_visual(paragraph, modifiers.shift_key()))
            }
            Key::Named(NamedKey::ArrowRight) if !shortcut => {
                Some(selection.next_visual(paragraph, modifiers.shift_key()))
            }
            Key::Named(NamedKey::ArrowUp) if multiline && !shortcut => {
                Some(selection.previous_line(paragraph, modifiers.shift_key()))
            }
            Key::Named(NamedKey::ArrowDown) if multiline && !shortcut => {
                Some(selection.next_line(paragraph, modifiers.shift_key()))
            }
            Key::Named(NamedKey::Home | NamedKey::End) if shortcut => {
                let index = if key == &Key::Named(NamedKey::Home) {
                    0
                } else {
                    usize::MAX
                };
                let focus = parley::Cursor::from_byte_index(paragraph, index, Affinity::Upstream);
                Some(if modifiers.shift_key() {
                    selection.extend(focus)
                } else {
                    Selection::new(focus, focus)
                })
            }
            Key::Named(NamedKey::Home) => {
                Some(selection.line_start(paragraph, modifiers.shift_key()))
            }
            Key::Named(NamedKey::End) => Some(selection.line_end(paragraph, modifiers.shift_key())),
            Key::Character(character) if shortcut && character.eq_ignore_ascii_case("a") => {
                Some(Selection::new(
                    parley::Cursor::from_byte_index(paragraph, 0, Affinity::Downstream),
                    parley::Cursor::from_byte_index(paragraph, usize::MAX, Affinity::Upstream),
                ))
            }
            _ => None,
        };
        if let Some(next) = next {
            let changed = (selection.anchor(), selection.focus()) != (next.anchor(), next.focus());
            self.input.selection = next;
            self.sync_focus(engine);
            return Ok(self.reveal_caret(id) || changed);
        }
        if shortcut {
            return Ok(false);
        }
        if multiline && key == &Key::Named(NamedKey::Enter) {
            return self.replace_selection(engine, "\n");
        }
        if matches!(key, Key::Named(NamedKey::Backspace | NamedKey::Delete)) {
            if selection.is_collapsed() {
                let cursor = selection.focus();
                let cluster = if key == &Key::Named(NamedKey::Backspace) {
                    cursor.upstream_cluster(paragraph)
                } else {
                    cursor.downstream_cluster(paragraph)
                };
                let Some(cluster) = cluster else {
                    return Ok(false);
                };
                return self.replace_range(engine, cluster.text_range(), "");
            }
            return self.replace_selection(engine, "");
        }
        if let Some(text) = text {
            let text: String = text
                .chars()
                .filter(|c| json_browser_protocol::is_input_character(*c))
                .collect();
            if !text.is_empty() {
                return self.replace_selection(engine, &text);
            }
        }
        Ok(false)
    }
}
