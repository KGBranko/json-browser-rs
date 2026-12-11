//! Host-owned plain-text clipboard. Open lazily and retain ownership for X11.
use json_browser_protocol::Error;
use winit::keyboard::{Key, ModifiersState, NamedKey};

pub const MAX_CLIPBOARD_BYTES: usize = 2 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Copy,
    Cut,
    Paste,
}
impl Action {
    pub fn from_key(key: &Key, modifiers: ModifiersState) -> Option<Self> {
        if modifiers.alt_key() {
            return None;
        }
        let shortcut = modifiers.control_key() || modifiers.super_key();
        if shortcut
            && !modifiers.shift_key()
            && let Key::Character(c) = key
        {
            if c.eq_ignore_ascii_case("c") {
                return Some(Self::Copy);
            }
            if c.eq_ignore_ascii_case("x") {
                return Some(Self::Cut);
            }
            if c.eq_ignore_ascii_case("v") {
                return Some(Self::Paste);
            }
        }
        if !modifiers.super_key() {
            return match key {
                Key::Named(NamedKey::Insert) if modifiers == ModifiersState::CONTROL => {
                    Some(Self::Copy)
                }
                Key::Named(NamedKey::Insert) if modifiers == ModifiersState::SHIFT => {
                    Some(Self::Paste)
                }
                Key::Named(NamedKey::Delete) if modifiers == ModifiersState::SHIFT => {
                    Some(Self::Cut)
                }
                _ => None,
            };
        }
        None
    }
}

pub enum Clipboard {
    Native(Option<arboard::Clipboard>),
    #[cfg(test)]
    Test(TestClipboard),
}
impl Default for Clipboard {
    fn default() -> Self {
        Self::Native(None)
    }
}
impl Clipboard {
    fn native(&mut self) -> Result<&mut arboard::Clipboard, Error> {
        let inner = match self {
            Self::Native(inner) => inner,
            #[cfg(test)]
            Self::Test(_) => unreachable!(),
        };
        if inner.is_none() {
            *inner = Some(
                arboard::Clipboard::new()
                    .map_err(|_| Error("system clipboard is unavailable".into()))?,
            );
        }
        Ok(inner.as_mut().unwrap())
    }
    pub fn read_text(&mut self) -> Result<String, Error> {
        #[cfg(test)]
        if let Self::Test(test) = self {
            test.reads += 1;
            return if test.fail_read {
                Err(Error("clipboard text is unavailable".into()))
            } else {
                Ok(test.text.clone())
            };
        }
        self.native()?.get_text().map_err(|_| {
            Error("clipboard text is unavailable (empty, busy or unsupported format)".into())
        })
    }
    pub fn write_text(&mut self, text: &str) -> Result<(), Error> {
        if text.len() > MAX_CLIPBOARD_BYTES {
            return Err(Error("clipboard text exceeds 2 MiB".into()));
        }
        #[cfg(test)]
        if let Self::Test(test) = self {
            test.writes += 1;
            if test.fail_write {
                return Err(Error("could not write clipboard text".into()));
            }
            test.text = text.into();
            return Ok(());
        }
        self.native()?
            .set_text(text)
            .map_err(|_| Error("could not write clipboard text (clipboard may be busy)".into()))
    }
}

impl crate::App {
    pub(crate) fn write_clipboard_text(&mut self, text: &str) -> Result<(), Error> {
        let result = self.clipboard.write_text(text);
        self.clipboard_status = result.as_ref().err().map(|error| {
            eprintln!("clipboard: {error}");
            format!("Clipboard: {error}")
        });
        self.update_title();
        result
    }
}

/// Normalize external text without relaxing the document's character contract.
pub fn pasted_text(text: &str, multiline: bool) -> Result<String, Error> {
    if text.len() > MAX_CLIPBOARD_BYTES {
        return Err(Error("clipboard text exceeds 2 MiB".into()));
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push(if multiline { '\n' } else { ' ' });
            }
            '\n' | '\u{2028}' | '\u{2029}' => out.push(if multiline { '\n' } else { ' ' }),
            '\t' => out.push(' '),
            c if json_browser_protocol::is_input_character(c) => out.push(c),
            _ => {}
        }
    }
    Ok(out)
}

#[cfg(test)]
#[derive(Default)]
pub struct TestClipboard {
    pub text: String,
    pub reads: usize,
    pub writes: usize,
    pub fail_read: bool,
    pub fail_write: bool,
}
