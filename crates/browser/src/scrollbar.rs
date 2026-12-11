//! Browser-owned document scrolling. Coordinates are logical viewport coordinates.
use super::*;
use crate::App;
use std::time::{Duration, Instant};
use winit::{
    event::ElementState,
    keyboard::{Key, NamedKey},
};

pub(super) const WIDTH: f32 = 16.0;
const MIN_THUMB: f64 = 28.0;
const FRAME_INTERVAL: Duration = Duration::from_millis(16);

pub(crate) struct Autoscroll {
    pub(crate) anchor: Point,
    last_tick: Option<Instant>,
}

pub(super) struct Capture {
    pub grab: Option<f64>,
}

impl View {
    /// Includes the reserved strip; document painting/hits use viewport_rect instead.
    pub fn outer_rect(&self) -> Rect {
        let mut rect = self.viewport_rect();
        rect.x1 += self.gutter_width;
        rect
    }

    pub fn scrollbar_geometry(&self) -> Option<(Rect, Rect)> {
        let viewport = self.viewport_rect();
        if self.gutter_width <= 0.0 || viewport.height() <= 0.0 || self.max_scroll_y() <= 0.0 {
            return None;
        }
        let track = Rect::new(viewport.x1, viewport.y0, self.outer_rect().x1, viewport.y1);
        let height = (track.height() * track.height() / self.content_height)
            .max(MIN_THUMB)
            .min(track.height());
        let top = track.y0 + (track.height() - height) * self.scroll_y / self.max_scroll_y();
        let thumb = Rect::new(track.x0, top, track.x1, top + height);
        Some((track, thumb))
    }

    pub fn cancel_scrollbar(&mut self) -> bool {
        self.scrollbar_capture.take().is_some()
    }

    /// Consume the complete gesture, including release outside the gutter.
    pub fn scrollbar_input(
        &mut self,
        physical: Option<(f64, f64)>,
        scale: f64,
        state: ElementState,
    ) -> bool {
        if state == ElementState::Released && self.cancel_scrollbar() {
            return true;
        }
        let Some(position) = physical else {
            return false;
        };
        let point = self.logical_point(position, scale);
        let viewport = self.viewport_rect();
        if self.gutter_width <= 0.0 || !self.outer_rect().contains(point) || point.x < viewport.x1 {
            return false;
        }
        if state == ElementState::Pressed {
            self.select_popup = None;
            self.input.held = None;
            let grab = if let Some((_, thumb)) = self.scrollbar_geometry() {
                if thumb.contains(point) {
                    Some((point.y - thumb.y0) / thumb.height())
                } else {
                    self.scroll_by(self.page_step() * if point.y < thumb.y0 { -1.0 } else { 1.0 });
                    None
                }
            } else {
                None
            };
            self.scrollbar_capture = Some(Capture { grab });
        }
        true
    }

    pub fn scrollbar_move(&mut self, physical: Option<(f64, f64)>, scale: f64) -> bool {
        let Some(grab) = self
            .scrollbar_capture
            .as_ref()
            .and_then(|capture| capture.grab)
        else {
            return false;
        };
        let Some(position) = physical else {
            return false;
        };
        let Some((track, thumb)) = self.scrollbar_geometry() else {
            return false;
        };
        let travel = track.height() - thumb.height();
        if travel <= 0.0 {
            return false;
        }
        let y = self.logical_point(position, scale).y;
        let fraction = ((y - track.y0 - grab * thumb.height()) / travel).clamp(0.0, 1.0);
        self.scroll_by(fraction * self.max_scroll_y() - self.scroll_y)
    }

    pub fn page_step(&self) -> f64 {
        f64::from(self.viewport.1) * 0.9
    }
}

impl App {
    pub(crate) fn start_autoscroll(&mut self, scale: f64) -> bool {
        let Some(position) = self.pointer.position else {
            return false;
        };
        let anchor = self.view.logical_point(position, scale);
        if self.view.max_scroll_y() <= 0.0
            || !self.view.viewport_rect().contains(anchor)
            || self.view.select_popup.is_some()
            || self.view.scrollbar_capture.is_some()
            || self.picking_element()
            || self.pointer.pressed.is_some()
            || self.bar.pointer.pressed.is_some()
        {
            return false;
        }
        self.cancel_scroll_activation(scale);
        self.view.autoscroll = Some(Autoscroll {
            anchor,
            last_tick: None,
        });
        self.update_cursor();
        true
    }

    pub(crate) fn stop_autoscroll(&mut self) -> bool {
        if self.view.autoscroll.take().is_none() {
            return false;
        }
        self.update_cursor();
        self.request_redraw();
        true
    }

    pub(crate) fn autoscroll_wake(&mut self, now: Instant) -> Option<Instant> {
        let (_, pointer_y) = self.pointer.position?;
        let zoom = self.view.zoom();
        let scroll = self.view.scroll_y();
        let limit = self.view.max_scroll_y();
        let mode = self.view.autoscroll.as_mut()?;
        let dpi = self
            .native
            .as_ref()
            .map_or(1.0, |n| n.window.scale_factor());
        // Measure the gesture in screen logical pixels, independently of page zoom.
        let distance = pointer_y / dpi - mode.anchor.y * zoom;
        let speed = distance.signum() * ((distance.abs() - 8.0).max(0.0) * 9.0).min(2400.0);
        if speed == 0.0 || (speed < 0.0 && scroll <= 0.0) || (speed > 0.0 && scroll >= limit) {
            mode.last_tick = None;
            return None;
        }
        let last = *mode.last_tick.get_or_insert(now);
        if now < last + FRAME_INTERVAL {
            return Some(last + FRAME_INTERVAL);
        }
        mode.last_tick = Some(now);
        let seconds = (now - last).as_secs_f64().min(0.05);
        if self.scroll_document(speed * seconds / zoom) {
            self.request_redraw();
        }
        Some(now + FRAME_INTERVAL)
    }

    pub(crate) fn cancel_scroll_activation(&mut self, scale: f64) {
        self.pointer.pressed = None;
        self.bar.pointer.pressed = None;
        self.view.input.held = None;
        self.bar.view.input.held = None;
        self.pointer.update_hit(&self.view, &self.engine, scale);
    }

    pub(crate) fn scroll_document(&mut self, delta: f64) -> bool {
        if !self.view.scroll_by(delta) {
            return false;
        }
        let scale = self
            .native
            .as_ref()
            .map_or(1.0, |n| n.window.scale_factor());
        self.cancel_scroll_activation(scale);
        true
    }

    pub(crate) fn drag_scrollbar(&mut self, scale: f64) -> bool {
        if !self.view.scrollbar_move(self.pointer.position, scale) {
            return false;
        }
        self.cancel_scroll_activation(scale);
        true
    }

    /// None means the active control retains the key, even if it makes no change.
    pub(crate) fn page_navigation(&mut self, key: &Key, state: ElementState) -> Option<bool> {
        let Key::Named(
            named @ (NamedKey::PageUp | NamedKey::PageDown | NamedKey::Home | NamedKey::End),
        ) = key
        else {
            return None;
        };
        if !self.view.input.modifiers.is_empty() || state != ElementState::Pressed {
            return None;
        }
        let (engine, view) = if self.bar_focus {
            (&self.bar.engine, &self.bar.view)
        } else {
            (&self.engine, &self.view)
        };
        let boundary_key = matches!(named, NamedKey::Home | NamedKey::End);
        if view.select_popup.is_some()
            || (boundary_key
                && view
                    .input
                    .focused
                    .and_then(|id| engine.node(id))
                    .is_some_and(|node| {
                        node.kind.is_text_editable() || matches!(node.kind, Kind::Select { .. })
                    }))
        {
            return None;
        }
        let delta = match named {
            NamedKey::PageUp => -self.view.page_step(),
            NamedKey::PageDown => self.view.page_step(),
            NamedKey::Home => -self.view.scroll_y(),
            NamedKey::End => self.view.max_scroll_y() - self.view.scroll_y(),
            _ => unreachable!(),
        };
        Some(self.scroll_document(delta))
    }
}
