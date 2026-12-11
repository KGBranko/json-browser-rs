//! Bounded browser presentation for document navigation, separate from app state.
use crate::{App, Source, browser::BrowserBar};
use json_browser_engine::Engine;

const SOURCE_LIMIT: usize = 1024;
const ERROR_LIMIT: usize = 12 * 1024;
pub const COPY_LIMIT: usize = 16 * 1024;

#[derive(Default)]
pub struct Feedback {
    current: Option<Notice>,
    visible: bool,
}

struct Notice {
    title: &'static str,
    attempted: String,
    error: Option<String>,
}

fn bounded(text: &str, bytes: usize) -> String {
    if text.len() <= bytes {
        return text.into();
    }
    let available = bytes.saturating_sub('…'.len_utf8());
    let mut head = available / 2;
    while !text.is_char_boundary(head) {
        head -= 1;
    }
    let mut tail = text.len() - (available - head);
    while !text.is_char_boundary(tail) {
        tail += 1;
    }
    format!("{}…{}", &text[..head], &text[tail..])
}

/// Keep both a diagnostic's property-path start and its reason at the end.
fn preview(text: &str, chars: usize) -> String {
    let text: Vec<_> = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if text.len() <= chars {
        return text.into_iter().collect();
    }
    let head = chars / 2;
    text[..head]
        .iter()
        .chain([&'…'])
        .chain(text[text.len() - (chars - head - 1)..].iter())
        .collect()
}

impl Feedback {
    pub fn loading(&mut self, attempted: &str) {
        self.current = Some(Notice {
            attempted: bounded(attempted, SOURCE_LIMIT),
            title: "Loading document…",
            error: None,
        });
        self.visible = true;
    }

    pub fn failed(&mut self, attempted: &str, error: &str) {
        self.failure("Document load failed", attempted, error);
    }

    pub fn failure(&mut self, title: &'static str, attempted: &str, error: &str) {
        let reason = error
            .strip_prefix(attempted)
            .and_then(|s| s.strip_prefix(": "))
            .unwrap_or(error);
        self.current = Some(Notice {
            attempted: bounded(attempted, SOURCE_LIMIT),
            title,
            error: Some(bounded(reason, ERROR_LIMIT)),
        });
        self.visible = true;
    }

    pub fn clear(&mut self) {
        self.current = None;
        self.visible = false;
    }

    pub fn dismiss(&mut self) {
        self.visible = false;
    }

    pub fn details(&self, live: Option<&Source>) -> Option<String> {
        let notice = self.current.as_ref().filter(|_| self.visible)?;
        let error = notice.error.as_ref()?;
        let live = live.map_or_else(|| "Embedded demo".into(), Source::label);
        Some(bounded(
            &format!(
                "Live source: {}\nAttempted source: {}\n\n{error}",
                bounded(&live, SOURCE_LIMIT),
                notice.attempted
            ),
            COPY_LIMIT,
        ))
    }

    pub fn present(&self, engine: &mut Engine, width: f32) {
        let notice = self.current.as_ref().filter(|_| self.visible);
        let error = notice.and_then(|notice| notice.error.as_ref());
        // Two short diagnostic lines, plus a source line, at ordinary text widths.
        let columns = ((width - 32.0).max(160.0) / 10.0) as usize;
        let title = notice.map_or("", |n| n.title);
        for (key, value) in [
            ("hasFeedback", notice.is_some().into()),
            ("feedbackError", error.is_some().into()),
            ("feedbackTitle", title.into()),
            (
                "feedbackSource",
                notice
                    .map_or_else(String::new, |n| {
                        format!("Attempted: {}", preview(&n.attempted, columns.max(16)))
                    })
                    .into(),
            ),
            (
                "feedbackDetail",
                error
                    .map_or_else(String::new, |e| preview(e, (columns * 2).clamp(32, 320)))
                    .into(),
            ),
        ] {
            engine
                .write_state(key, value)
                .expect("browser feedback state matches its declaration");
        }
    }
}

impl BrowserBar {
    pub fn refresh_feedback(&mut self) {
        self.feedback
            .present(&mut self.engine, self.view.outer_rect().width() as f32);
    }
}

impl App {
    pub(crate) fn document_loading(&mut self, attempted: &str) {
        self.bar.feedback.loading(attempted);
        self.bar.refresh_feedback();
        self.request_redraw();
    }

    pub(crate) fn document_error(&mut self, attempted: &str, error: &dyn std::fmt::Display) {
        self.bar.feedback.failed(attempted, &error.to_string());
        self.bar.refresh_feedback();
        self.request_redraw();
    }

    pub(crate) fn clear_document_feedback(&mut self) {
        self.bar.feedback.clear();
        self.bar.refresh_feedback();
        // A later candidate-commit failure may not otherwise schedule a frame.
        self.request_redraw();
    }

    pub(crate) fn open_argument(
        &mut self,
        argument: &std::ffi::OsStr,
        operation: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        match self.development.argument(argument) {
            Ok(source) => self.open_document(Some(source), operation),
            Err(error) => {
                self.invalidate_load();
                self.document_error(&argument.to_string_lossy(), &error);
                Err(error)
            }
        }
    }

    pub(crate) fn copy_load_details(&mut self) -> bool {
        let Some(details) = self.bar.feedback.details(self.source.as_ref()) else {
            return false;
        };
        let _ = self.write_clipboard_text(&details);
        false // Copy changes neither the feedback nor the application.
    }

    pub(crate) fn dismiss_load_feedback(&mut self) -> bool {
        let return_focus = self.bar_focus
            && self.bar.view.input.focused.is_some_and(|id| {
                Some(id) == self.bar.engine.find("dismiss-load-feedback")
                    || Some(id) == self.bar.engine.find("copy-load-details")
            });
        self.bar.feedback.dismiss();
        self.bar.refresh_feedback();
        if return_focus {
            self.bar
                .view
                .set_focus(&self.bar.engine, self.bar.engine.find("address"), true);
        }
        true
    }
}

#[cfg(test)]
#[path = "load_feedback_tests.rs"]
mod tests;
