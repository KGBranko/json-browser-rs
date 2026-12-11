//! Bounded, presentation-owned text deltas; application actions are never history.
use json_browser_engine::{Engine, NodeId};
use parley::{Affinity, Cursor, Layout, Selection};
use std::collections::VecDeque;

pub const MAX_CHANGES: usize = 128;
pub const MAX_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Copy)]
pub struct SelectionState {
    anchor: (usize, Affinity),
    focus: (usize, Affinity),
}
impl SelectionState {
    pub fn capture(selection: Selection) -> Self {
        Self {
            anchor: (selection.anchor().index(), selection.anchor().affinity()),
            focus: (selection.focus().index(), selection.focus().affinity()),
        }
    }
    pub fn caret(index: usize) -> Self {
        Self {
            anchor: (index, Affinity::Upstream),
            focus: (index, Affinity::Upstream),
        }
    }
    pub fn resolve(self, paragraph: &Layout<()>) -> Selection {
        Selection::new(
            Cursor::from_byte_index(paragraph, self.anchor.0, self.anchor.1),
            Cursor::from_byte_index(paragraph, self.focus.0, self.focus.1),
        )
    }
}

pub struct Change {
    pub start: usize,
    pub removed: String,
    pub inserted: String,
    pub before: SelectionState,
    pub after: SelectionState,
}
impl Change {
    fn bytes(&self) -> usize {
        self.removed.len() + self.inserted.len()
    }
}
pub struct FieldHistory {
    pub node: NodeId,
    pub revision: u64,
    pub undo: VecDeque<Change>,
    pub redo: Vec<Change>,
}
impl FieldHistory {
    fn bytes(&self) -> usize {
        self.undo.iter().chain(&self.redo).map(Change::bytes).sum()
    }
    fn changes(&self) -> usize {
        self.undo.len() + self.redo.len()
    }
}

#[derive(Default)]
pub struct Histories {
    // At most MAX_CHANGES fields; oldest touched field is first.
    fields: VecDeque<FieldHistory>,
}
impl Histories {
    pub fn revision(engine: &Engine, node: NodeId) -> Option<u64> {
        engine
            .node(node)
            .filter(|n| n.kind.is_text_editable())
            .and_then(|n| n.text_binding)
            .and_then(|id| engine.binding(id))
            .map(|b| b.evaluation_count)
    }
    pub fn reconcile(&mut self, engine: &Engine) {
        self.fields
            .retain(|h| Self::revision(engine, h.node) == Some(h.revision));
    }
    pub fn clear(&mut self) {
        self.fields.clear();
    }
    pub fn take(&mut self, node: NodeId) -> Option<FieldHistory> {
        let index = self.fields.iter().position(|h| h.node == node)?;
        self.fields.remove(index)
    }
    pub fn put(&mut self, history: FieldHistory) {
        if history.changes() == 0 {
            return;
        }
        while self.fields.iter().map(FieldHistory::changes).sum::<usize>() + history.changes()
            > MAX_CHANGES
            || self.fields.iter().map(FieldHistory::bytes).sum::<usize>() + history.bytes()
                > MAX_BYTES
        {
            self.fields.pop_front();
        }
        self.fields.push_back(history);
    }
    pub fn record(&mut self, node: NodeId, revision: u64, change: Option<Change>) {
        let mut history = self.take(node).unwrap_or(FieldHistory {
            node,
            revision,
            undo: VecDeque::new(),
            redo: vec![],
        });
        // An unrecordable large edit still breaks this field's old history.
        let Some(change) = change else {
            return;
        };
        history.revision = revision;
        history.redo.clear();
        history.undo.push_back(change);
        while history.changes() > MAX_CHANGES || history.bytes() > MAX_BYTES {
            history.undo.pop_front();
        }
        self.put(history);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use json_browser_protocol::parse;

    #[test]
    fn undo_history_bounds_evict_old_steps_or_other_fields_and_drop_oversized_edits() {
        let engine =
            Engine::new(parse(include_str!("../../../examples/textarea.json"), "history").unwrap())
                .unwrap();
        let notes = engine.find("notes").unwrap();
        let title = engine.find("title").unwrap();
        let mut histories = Histories::default();
        let change = |bytes| {
            Some(Change {
                start: 0,
                removed: String::new(),
                inserted: "x".repeat(bytes),
                before: SelectionState::caret(0),
                after: SelectionState::caret(bytes),
            })
        };
        for _ in 0..MAX_CHANGES + 3 {
            histories.record(notes, 1, change(1));
        }
        assert_eq!(histories.fields[0].changes(), MAX_CHANGES);
        histories.record(title, 1, change(1));
        assert!(
            histories.take(notes).is_none(),
            "Global cap evicts the older field as a unit"
        );
        assert_eq!(histories.fields.len(), 1);
        histories.clear();
        for _ in 0..5 {
            histories.record(notes, 1, change(MAX_BYTES / 4));
        }
        assert_eq!(histories.fields[0].bytes(), MAX_BYTES);
        assert_eq!(histories.fields[0].changes(), 4);
        // Both redo and undo retain the same bounded deltas, without cloning.
        let history = histories.fields.front_mut().unwrap();
        history.redo.push(history.undo.pop_back().unwrap());
        assert_eq!(history.bytes(), MAX_BYTES);
        histories.record(title, 1, change(1));
        assert!(histories.take(notes).is_none());
        histories.record(title, 1, None);
        assert!(
            histories.take(title).is_none(),
            "An oversized changed edit clears old history for that field"
        );
    }
}
