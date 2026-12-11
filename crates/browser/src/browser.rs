//! Native browser chrome and history are separate from application state.
use crate::{
    source::Source,
    view::{PointerInput, View},
};
use json_browser_engine::{Engine, NodeId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationKind {
    Initial,
    Push,
    Bookmark,
    Reload,
    History(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct HistoryEntry {
    pub source: Option<Source>,
    scroll_y: f64,
    anchor: Option<SectionAnchor>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct SectionAnchor {
    generation: u64,
    node: NodeId,
    top: f64,
}

impl SectionAnchor {
    fn capture(generation: u64, node: NodeId, view: &View) -> Option<Self> {
        Some(Self {
            generation,
            node,
            top: view.rects.get(&node)?.y0,
        })
    }
}

pub struct History {
    pub entries: Vec<HistoryEntry>,
    pub position: usize,
    pending_scroll: Option<f64>,
}
impl History {
    pub fn new(source: Option<Source>) -> Self {
        Self {
            entries: vec![HistoryEntry {
                source,
                scroll_y: 0.0,
                anchor: None,
            }],
            position: 0,
            pending_scroll: None,
        }
    }
    pub fn commit(&mut self, source: Option<Source>, kind: NavigationKind, outgoing_scroll: f64) {
        // A background tab can navigate again before its first display layout.
        self.entries[self.position].scroll_y =
            self.pending_scroll.take().unwrap_or(outgoing_scroll);
        match kind {
            NavigationKind::Initial => *self = Self::new(source),
            NavigationKind::Push | NavigationKind::Bookmark => {
                self.entries.truncate(self.position + 1);
                if self.entries[self.position].source != source {
                    self.entries.push(HistoryEntry {
                        source,
                        scroll_y: 0.0,
                        anchor: None,
                    });
                    self.position += 1;
                }
            }
            NavigationKind::Reload => {}
            NavigationKind::History(position) => {
                self.position = position;
                self.pending_scroll = Some(self.entries[position].scroll_y);
            }
        }
    }

    pub fn push_section(
        &mut self,
        generation: u64,
        link: NodeId,
        heading: NodeId,
        from_y: f64,
        view: &View,
    ) {
        self.entries.truncate(self.position + 1);
        let from = &mut self.entries[self.position];
        from.scroll_y = self.pending_scroll.take().unwrap_or(from_y);
        from.anchor = SectionAnchor::capture(generation, link, view);
        let source = from.source.clone();
        self.entries.push(HistoryEntry {
            source,
            scroll_y: view.scroll_y(),
            anchor: SectionAnchor::capture(generation, heading, view),
        });
        self.position += 1;
    }

    pub fn traverse_section(
        &mut self,
        position: usize,
        generation: u64,
        engine: &Engine,
        view: &mut View,
    ) -> bool {
        // Only a section jump creates adjacent entries for the same source.
        if self.entries[position].source != self.entries[self.position].source {
            return false;
        }
        let from = &mut self.entries[self.position];
        from.scroll_y = self.pending_scroll.take().unwrap_or(view.scroll_y());
        if let Some(anchor) = &mut from.anchor
            && anchor.generation == generation
            && let Some(rect) = view.rects.get(&anchor.node)
        {
            anchor.top = rect.y0;
        }
        self.position = position;
        let entry = &self.entries[position];
        let mut y = entry.scroll_y;
        let focus = entry.anchor.and_then(|anchor| {
            if anchor.generation != generation || !engine.is_focus_target(anchor.node) {
                return None;
            }
            // Keep the link/heading at its previous viewport position after reflow.
            y += view.rects.get(&anchor.node)?.y0 - anchor.top;
            Some(anchor.node)
        });
        view.set_focus(engine, focus, true);
        view.scroll_by(y - view.scroll_y());
        true
    }

    pub fn restore_scroll(&mut self, view: &mut View) {
        // The committed document and its chrome can have a different viewport
        // from the candidate layout. Clamp against the actual content area.
        let viewport = view.viewport_rect();
        if viewport.width() > 0.0
            && viewport.height() > 0.0
            && let Some(y) = self.pending_scroll.take()
        {
            view.scroll_by(y - view.scroll_y());
        }
    }
}

pub struct BrowserBar {
    pub(crate) inspector: Option<crate::inspector::Inspector>,
    pub bookmarks: crate::bookmarks::Panel,
    pub(crate) recent: Vec<std::ffi::OsString>,
    pub feedback: crate::load_feedback::Feedback,
    pub picker: crate::file_picker::Picker,
    pub engine: Engine,
    pub view: View,
    pub pointer: PointerInput,
}
impl BrowserBar {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut engine = Engine::new(json_browser_protocol::parse(
            include_str!("browser_bar.json"),
            "browser controls",
        )?)?;
        let mut view = View::new(&mut engine)?;
        view.last_action = None;
        Ok(Self {
            inspector: None,
            bookmarks: Default::default(),
            recent: Vec::new(),
            feedback: crate::load_feedback::Feedback::default(),
            picker: crate::file_picker::Picker::default(),
            engine,
            view,
            pointer: PointerInput::default(),
        })
    }
    pub fn update(&mut self, source: Option<&Source>, history: &History) -> bool {
        let address = self
            .engine
            .write_state(
                "address",
                source.map_or_else(String::new, Source::label).into(),
            )
            .expect("browser address is a string");
        let back = self
            .engine
            .write_state("canBack", (history.position > 0).into())
            .expect("browser flag is boolean");
        let forward = self
            .engine
            .write_state(
                "canForward",
                (history.position + 1 < history.entries.len()).into(),
            )
            .expect("browser flag is boolean");
        address.view_changed || back.view_changed || forward.view_changed
    }
    pub fn sync(&mut self, width: f32, height: f32) -> Result<f32, taffy::TaffyError> {
        self.feedback.present(&mut self.engine, width);
        self.view.sync(&mut self.engine, width, height)?;
        let bar_height = (self.view.rects[&self.engine.root()].height() as f32).min(height);
        self.view.sync(&mut self.engine, width, bar_height)?;
        Ok(bar_height)
    }
    pub fn take_command(&mut self) -> String {
        let command = self
            .engine
            .state("command")
            .and_then(|value| value.as_str())
            .unwrap()
            .to_owned();
        if !command.is_empty() {
            self.engine
                .write_state("command", "".into())
                .expect("browser command is a string");
        }
        command
    }
}

pub struct PendingLoad {
    pub id: u64,
    pub source: Source,
    pub kind: NavigationKind,
}
