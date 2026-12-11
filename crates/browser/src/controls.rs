//! Select popup is presentation-owned; committing uses the engine's checked write path.
use super::*;
use json_browser_protocol::Error;
use winit::{event::ElementState, keyboard::NamedKey};

pub struct SelectPopup {
    pub id: NodeId,
    pub active: usize,
    pub first: usize,
    pub texts: Vec<TextBox>,
    text_height: f32,
    original: String,
    pressed: Option<usize>,
}

impl View {
    pub fn sync_select_popup(&mut self, engine: &Engine) {
        if self.select_popup.as_ref().is_some_and(|p| {
            self.input.focused != Some(p.id)
                || !engine.is_interactive(p.id)
                || engine.node(p.id).and_then(|n| n.value.as_deref()) != Some(&p.original)
        }) {
            self.select_popup = None;
            self.input.held = None;
        }
    }
    pub fn activate_control(&mut self, engine: &mut Engine, id: NodeId) -> Result<bool, Error> {
        let Some(node) = engine.node(id) else {
            return Ok(false);
        };
        if !engine.is_interactive(id) {
            return Ok(false);
        }
        if let Kind::Select { options, .. } = &node.kind {
            if let Some(popup) = self.select_popup.take()
                && popup.id == id
            {
                let value = options[popup.active].value.clone();
                engine.select_value(id, &value)?;
                return Ok(true);
            }
            let original = node.value.clone().unwrap();
            let active = options.iter().position(|o| o.value == original).unwrap();
            let texts: Vec<_> = options
                .iter()
                .map(|o| self.shape(&o.label, &node.style, 1, true, &[]))
                .collect();
            let text_height = texts
                .iter()
                .map(|t| t.paragraph.height())
                .fold(0.0, f32::max);
            self.select_popup = Some(SelectPopup {
                id,
                active,
                first: active,
                texts,
                text_height,
                original,
                pressed: None,
            });
            self.keep_select_visible(engine);
            return Ok(true);
        }
        if let Some(report) = &mut self.last_action {
            report.click(engine, id)
        } else {
            Ok(engine.click(id)?.view_changed)
        }
    }
    /// Rectangles are in document coordinates, clipped by the ordinary viewport.
    pub fn select_popup_geometry(&self, engine: &Engine) -> Option<(Rect, f64, usize)> {
        let popup = self.select_popup.as_ref()?;
        let node = engine.node(popup.id)?;
        let control = self.rects.get(&popup.id)?;
        let row = f64::from(popup.text_height.max(node.style.font_size * 1.3)) + 20.0;
        let count = popup
            .texts
            .len()
            .min(8)
            .min((self.viewport.1 as f64 / row).floor().max(1.0) as usize);
        let height = row * count as f64;
        let width = control.width().max(180.0).min(self.viewport.0 as f64);
        let x = control.x0.min((self.viewport.0 as f64 - width).max(0.0));
        let bottom = self.scroll_y + self.viewport.1 as f64;
        let y = if control.y1 + height <= bottom {
            control.y1
        } else if control.y0 - height >= self.scroll_y {
            control.y0 - height
        } else {
            self.scroll_y
        };
        Some((Rect::new(x, y, x + width, y + height), row, count))
    }
    fn keep_select_visible(&mut self, engine: &Engine) {
        let Some((_, _, count)) = self.select_popup_geometry(engine) else {
            return;
        };
        let popup = self.select_popup.as_mut().unwrap();
        if popup.active < popup.first {
            popup.first = popup.active;
        }
        if popup.active >= popup.first + count {
            popup.first = popup.active + 1 - count;
        }
        popup.first = popup.first.min(popup.texts.len().saturating_sub(count));
    }
    pub fn accessibility_option(&mut self, engine: &Engine, index: usize) {
        if let Some(popup) = &mut self.select_popup {
            popup.active = index;
        }
        self.keep_select_visible(engine);
    }
    pub fn select_key(
        &mut self,
        engine: &mut Engine,
        id: NodeId,
        key: NamedKey,
    ) -> Result<bool, Error> {
        let Some(node) = engine.node(id) else {
            return Ok(false);
        };
        let Kind::Select { options, .. } = &node.kind else {
            return Ok(false);
        };
        let current = self.select_popup.as_ref().map_or_else(
            || {
                options
                    .iter()
                    .position(|o| Some(o.value.as_str()) == node.value.as_deref())
                    .unwrap()
            },
            |p| p.active,
        );
        let next = match key {
            NamedKey::ArrowDown => (current + 1).min(options.len() - 1),
            NamedKey::ArrowUp => current.saturating_sub(1),
            NamedKey::Home => 0,
            NamedKey::End => options.len() - 1,
            _ => return Ok(false),
        };
        if let Some(popup) = &mut self.select_popup {
            popup.active = next;
            self.keep_select_visible(engine);
            Ok(current != next)
        } else {
            let value = options[next].value.clone();
            Ok(engine.select_value(id, &value)?.view_changed)
        }
    }
    /// Consume both press/release while open, including outside clicks (no click-through).
    pub fn select_popup_mouse(
        &mut self,
        engine: &mut Engine,
        position: Option<(f64, f64)>,
        scale: f64,
        state: ElementState,
    ) -> Option<Result<bool, Error>> {
        let (rect, row, count) = self.select_popup_geometry(engine)?;
        let viewport = self.viewport_rect();
        let hit = position.and_then(|physical| {
            let local = self.logical_point(physical, scale);
            let point = Point::new(local.x, local.y - self.origin_y + self.scroll_y);
            (viewport.contains(local) && rect.contains(point))
                .then_some(((point.y - rect.y0) / row) as usize)
        });
        let popup = self.select_popup.as_mut().unwrap();
        // Use the viewport clip even when less than one option row fits.
        let index = hit.filter(|i| *i < count).map(|i| popup.first + i);
        if state == ElementState::Pressed {
            if let Some(index) = index {
                popup.active = index;
                popup.pressed = Some(index);
            } else {
                self.select_popup = None;
                self.input.held = None;
            }
            return Some(Ok(true));
        }
        let selected = index.filter(|i| popup.pressed == Some(*i));
        if let Some(index) = selected {
            let id = popup.id;
            let value = match &engine.node(id).unwrap().kind {
                Kind::Select { options, .. } => options[index].value.clone(),
                _ => unreachable!(),
            };
            self.select_popup = None;
            self.input.held = None;
            return Some(engine.select_value(id, &value).map(|_| true));
        }
        popup.pressed = None;
        Some(Ok(true))
    }
}
