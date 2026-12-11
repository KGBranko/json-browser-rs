//! One backend, following the official Vello CPU + softbuffer example.
#[cfg(test)]
#[path = "render_tests.rs"]
mod tests;
use crate::view::{BUTTON_PADDING, View};
use json_browser_engine::{Engine, Kind, NodeId};
use json_browser_protocol::{Color, ImageFit};
use vello_cpu::{
    Glyph, Pixmap, RenderContext, Resources,
    color::{AlphaColor, Srgb},
    kurbo::{Affine, BezPath, Circle, Rect, RoundedRect, Shape, Stroke, Vec2},
};

pub struct CpuBackend {
    context: RenderContext,
    resources: Resources,
    pixmap: Pixmap,
    pub metrics: RenderMetrics,
    #[cfg(test)]
    pub(super) disable_culling: bool,
}
pub struct Layer<'a> {
    pub view: &'a View,
    pub engine: &'a Engine,
    pub hover: Option<NodeId>,
    pub pressed: Option<NodeId>,
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RenderMetrics {
    pub frames_rendered: u64,
    pub nodes_visited_for_last_frame: usize,
    pub nodes_painted_for_last_frame: usize,
}
impl CpuBackend {
    pub fn new() -> Self {
        Self {
            context: RenderContext::new(1, 1),
            resources: Resources::new(),
            pixmap: Pixmap::new(1, 1),
            metrics: RenderMetrics::default(),
            #[cfg(test)]
            disable_culling: false,
        }
    }
    #[cfg(test)]
    pub fn render(
        &mut self,
        view: &View,
        engine: &Engine,
        dimensions: (u32, u32),
        scale: f64,
        hover: Option<NodeId>,
        pressed: Option<NodeId>,
    ) -> Result<&Pixmap, Box<dyn std::error::Error>> {
        self.render_layers(
            &[Layer {
                view,
                engine,
                hover,
                pressed,
            }],
            dimensions,
            scale,
        )
    }
    fn paint_select_popup(
        &mut self,
        view: &View,
        engine: &Engine,
        transform: Affine,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some((rect, row, count)) = view.select_popup_geometry(engine) else {
            return Ok(());
        };
        let popup = view.select_popup.as_ref().unwrap();
        self.context.set_transform(transform);
        self.context.set_paint(rgb(Color([255, 255, 255])));
        self.context.fill_rect(&rect);
        self.context.push_clip_rect(&rect);
        for (offset, index) in (popup.first..popup.first + count).enumerate() {
            let y = rect.y0 + offset as f64 * row;
            if index == popup.active {
                self.context.set_paint(rgb(Color([203, 220, 250])));
                self.context
                    .fill_rect(&Rect::new(rect.x0, y, rect.x1, y + row));
            }
            self.context.set_paint(rgb(Color([32, 32, 32])));
            self.context
                .set_transform(transform * Affine::translate((rect.x0 + 10.0, y + 10.0)));
            for line in popup.texts[index].paragraph.lines() {
                for item in line.items() {
                    if let parley::PositionedLayoutItem::GlyphRun(run) = item {
                        let coords: Vec<i16> = run
                            .run()
                            .normalized_coords()
                            .iter()
                            .map(|c| c.to_bits())
                            .collect();
                        self.context
                            .glyph_run(&mut self.resources, run.run().font())
                            .font_size(run.run().font_size())
                            .normalized_coords(&coords)
                            .fill_glyphs(run.positioned_glyphs().map(|g| Glyph {
                                id: g.id,
                                x: g.x,
                                y: g.y,
                            }))?;
                    }
                }
            }
            self.context.set_transform(transform);
        }
        self.context.pop_clip();
        self.context.set_paint(rgb(Color([47, 94, 210])));
        self.context.set_stroke(Stroke::new(1.0));
        self.context.stroke_path(&rect.to_path(0.1));
        Ok(())
    }
    pub fn render_layers(
        &mut self,
        layers: &[Layer<'_>],
        dimensions: (u32, u32),
        scale: f64,
    ) -> Result<&Pixmap, Box<dyn std::error::Error>> {
        let width = u16::try_from(dimensions.0)
            .map_err(|_| "window exceeds Vello CPU's 65535-pixel width limit")?;
        let height = u16::try_from(dimensions.1)
            .map_err(|_| "window exceeds Vello CPU's 65535-pixel height limit")?;
        self.context.reset_and_resize(width, height);
        self.pixmap.resize(width, height);
        self.context.set_paint(rgb(Color([248, 249, 252])));
        self.context
            .fill_rect(&Rect::new(0.0, 0.0, width as f64, height as f64));
        let mut painted = 0;
        for Layer {
            view,
            engine,
            hover,
            pressed,
        } in layers
        {
            let scale = scale * view.zoom();
            self.context.set_transform(Affine::scale(scale));
            // Clip in viewport space, then translate only the document's painting.
            self.context.push_clip_rect(&view.viewport_rect());
            let document_transform =
                Affine::scale(scale) * Affine::translate((0.0, view.origin_y - view.scroll_y()));
            self.context.set_transform(document_transform);
            // Same clip in document coordinates, with room for control adornments
            // (including the 28-unit checkbox), focus strokes and raster rounding.
            let margin = 32.0 + 2.0 / scale;
            let visible = view.document_viewport().inflate(margin, margin);
            #[cfg(test)]
            let visible = if self.disable_culling {
                Rect::new(
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                    f64::INFINITY,
                    f64::INFINITY,
                )
            } else {
                visible
            };
            for id in &view.order {
                let node = engine.node(*id).expect("engine-owned node");
                let Some(rect) = view.rects.get(id).copied() else {
                    continue;
                };
                if let Some(parts) = view.inline_link_rects.get(id) {
                    if view.input.focused == Some(*id) && view.input.focus_visible {
                        self.context.set_transform(document_transform);
                        self.context.set_paint(rgb(Color([47, 94, 210])));
                        self.context.set_stroke(Stroke::new(1.5));
                        for part in parts.iter().filter(|r| visible.overlaps(**r)) {
                            self.context.stroke_path(&part.to_path(0.1));
                        }
                    }
                    continue;
                }
                let button = matches!(node.kind, Kind::Button(_));
                let link = matches!(node.kind, Kind::Link(_));
                let checkbox = matches!(node.kind, Kind::Checkbox(_));
                let select = matches!(node.kind, Kind::Select { .. });
                let input = node.kind.is_text_editable();
                let inset = if node.kind.is_focusable() {
                    f64::from(BUTTON_PADDING)
                } else {
                    0.0
                };
                let text_origin = Vec2::new(
                    rect.x0 + inset + if checkbox { 28.0 } else { 0.0 },
                    rect.y0 + inset,
                );
                if !visible.overlaps(rect) && view.input.document_text != Some(*id) {
                    // Editors clip their text, selection and caret to their own box.
                    // Other text is unclipped and can reach into the viewport.
                    if input {
                        continue;
                    }
                    let Some(text) = view.text(*id) else { continue };
                    if text
                        .ink_bounds()
                        .is_some_and(|ink| !visible.overlaps(ink + text_origin))
                    {
                        continue;
                    }
                }
                let enabled = node.enabled && engine.pilot_available(*id);
                let focused = enabled && view.input.focused == Some(*id);
                #[cfg(feature = "component-pilot")]
                if let Some((_, drawing)) = view.pilot_drawings.get(id) {
                    drawing.paint(
                        &mut self.context,
                        rect,
                        document_transform,
                        "current",
                        json_browser_component_pilot_host::Appearance {
                            enabled: engine.pilot_surface(*id).is_some_and(|s| s.available),
                            ..Default::default()
                        },
                    );
                    painted += 1;
                    continue;
                }
                #[cfg(feature = "ex4")]
                if let Some((target, drawing)) = &view.drawing
                    && target == id
                    && drawing.paint(
                        &mut self.context,
                        rect,
                        document_transform,
                        node.text.as_deref().unwrap_or(""),
                        json_browser_ex4_host::Appearance {
                            enabled,
                            hovered: *hover == Some(*id),
                            pressed: (*pressed == Some(*id) && *hover == Some(*id))
                                || view.input.held.is_some_and(|(held, _)| held == *id),
                            focused: focused && view.input.focus_visible,
                        },
                    )
                {
                    painted += 1;
                    continue;
                }
                let background = node.style.background.or(if button {
                    Some(Color([47, 94, 210]))
                } else if input || select {
                    Some(Color([255, 255, 255]))
                } else {
                    None
                });
                if background.is_some()
                    || view.text(*id).is_some()
                    || matches!(node.kind, Kind::Image(_))
                {
                    painted += 1;
                }
                if let Some(mut color) = background {
                    if !enabled {
                        color = muted(color);
                    }
                    if (button || checkbox || select)
                        && enabled
                        && (*pressed == Some(*id) && *hover == Some(*id)
                            || view.input.held.is_some_and(|(held, _)| held == *id))
                    {
                        color.0 = color.0.map(|c| c.saturating_sub(35));
                    } else if (button || checkbox || select) && enabled && *hover == Some(*id) {
                        color.0 = color.0.map(|c| c.saturating_sub(15));
                    }
                    self.context.set_paint(rgb(color));
                    if button || input || checkbox || select {
                        self.context
                            .fill_path(&RoundedRect::from_rect(rect, 6.0).to_path(0.1));
                    } else {
                        self.context.fill_rect(&rect);
                    }
                }
                if let Kind::Image(image) = &node.kind {
                    if let Some(asset) = view.images.get(&image.source) {
                        use crate::images::DecodedImage;
                        let (width, height) = match asset {
                            DecodedImage::Raster(p) => {
                                (f64::from(p.width()), f64::from(p.height()))
                            }
                            DecodedImage::Vector(svg) => svg.size,
                        };
                        let destination = image_rect(rect, width, height, image.fit);
                        let placement = Affine::translate((destination.x0, destination.y0))
                            * Affine::scale(destination.width() / width);
                        self.context.push_clip_rect(&rect.intersect(destination));
                        match asset {
                            DecodedImage::Raster(pixmap) => {
                                self.context.set_paint(vello_cpu::Image {
                                    image: vello_cpu::ImageSource::Pixmap(pixmap.clone()),
                                    sampler: Default::default(),
                                });
                                self.context.set_paint_transform(placement);
                                self.context.fill_rect(&destination);
                                self.context.reset_paint_transform();
                            }
                            DecodedImage::Vector(svg) => {
                                svg.paint(&mut self.context, document_transform * placement);
                                self.context.set_transform(document_transform);
                            }
                        }
                        self.context.pop_clip();
                    } else {
                        // One stable box for loading, rejection and decoding failure.
                        self.context.set_paint(rgb(Color([222, 227, 237])));
                        self.context.fill_rect(&rect);
                        self.context.set_paint(rgb(Color([130, 142, 165])));
                        self.context.set_stroke(Stroke::new(1.0));
                        self.context.stroke_path(&rect.to_path(0.1));
                    }
                }
                if checkbox {
                    let box_rect = Rect::new(
                        rect.x0 + 10.0,
                        rect.y0 + 10.0,
                        rect.x0 + 28.0,
                        rect.y0 + 28.0,
                    );
                    let checked = node.value.as_deref() == Some("true");
                    let accent = if enabled {
                        Color([47, 94, 210])
                    } else {
                        Color([150, 158, 175])
                    };
                    self.context.set_paint(rgb(if checked {
                        accent
                    } else {
                        Color([255, 255, 255])
                    }));
                    self.context.fill_rect(&box_rect);
                    self.context.set_paint(rgb(accent));
                    self.context.set_stroke(Stroke::new(1.5));
                    self.context.stroke_path(&box_rect.to_path(0.1));
                    if checked {
                        let mut check = BezPath::new();
                        check.move_to((box_rect.x0 + 3.0, box_rect.y0 + 9.0));
                        check.line_to((box_rect.x0 + 7.0, box_rect.y0 + 13.0));
                        check.line_to((box_rect.x0 + 15.0, box_rect.y0 + 4.0));
                        self.context.set_paint(rgb(Color([255, 255, 255])));
                        self.context.set_stroke(Stroke::new(2.0));
                        self.context.stroke_path(&check);
                    }
                }
                if select {
                    let mut arrow = BezPath::new();
                    arrow.move_to((rect.x1 - 22.0, rect.y0 + 16.0));
                    arrow.line_to((rect.x1 - 16.0, rect.y0 + 22.0));
                    arrow.line_to((rect.x1 - 10.0, rect.y0 + 16.0));
                    self.context.set_paint(rgb(if enabled {
                        Color([47, 94, 210])
                    } else {
                        Color([150, 158, 175])
                    }));
                    self.context.set_stroke(Stroke::new(2.0));
                    self.context.stroke_path(&arrow);
                }
                if input
                    || select
                    || focused
                        && view.input.focus_visible
                        && !matches!(node.kind, Kind::GroupLink(..))
                {
                    self.context.set_paint(rgb(if focused {
                        if input || select || checkbox || link || node.heading_level.is_some() {
                            Color([47, 94, 210])
                        } else {
                            Color([255, 255, 255])
                        }
                    } else {
                        Color([150, 158, 175])
                    }));
                    self.context
                        .set_stroke(Stroke::new(if focused { 2.0 } else { 1.0 }));
                    let outline = if input {
                        rect.inset(-1.0)
                    } else {
                        rect.inset(2.0)
                    };
                    self.context.stroke_path(
                        &RoundedRect::from_rect(outline, if input { 5.0 } else { 8.0 })
                            .to_path(0.1),
                    );
                }
                let Some(text) = view.text(*id) else {
                    continue;
                };
                if input {
                    self.context.push_clip_rect(&rect.inset(-inset));
                }
                let mut color = node.style.color.unwrap_or(if button {
                    Color([255, 255, 255])
                } else if link {
                    Color([32, 76, 174])
                } else {
                    Color([32, 32, 32])
                });
                if !enabled {
                    color = muted(color);
                }
                self.context.set_paint(rgb(color));
                self.context.set_transform(
                    document_transform
                        * Affine::translate((
                            text_origin.x - if input { view.editor_offset(*id) } else { 0.0 },
                            text_origin.y,
                        )),
                );
                if input && focused || view.input.document_text == Some(*id) {
                    self.context.set_paint(rgb(Color([203, 220, 250])));
                    for (bounds, _) in view.input.selection.geometry(&text.paragraph) {
                        self.context
                            .fill_rect(&Rect::new(bounds.x0, bounds.y0, bounds.x1, bounds.y1));
                    }
                    self.context.set_paint(rgb(color));
                }
                if let Some(hit) = view.find_highlight(*id) {
                    let light_ink = color.0.iter().map(|&c| u16::from(c)).sum::<u16>() > 420;
                    let highlight = if light_ink {
                        Color([132, 72, 0])
                    } else {
                        Color([255, 215, 72])
                    };
                    self.context.set_paint(rgb(highlight));
                    for bounds in &hit.rects {
                        self.context.fill_rect(bounds);
                    }
                    self.context.set_paint(rgb(color));
                }
                for line in text.paragraph.lines() {
                    for item in line.items() {
                        if let parley::PositionedLayoutItem::GlyphRun(run) = item {
                            if matches!(node.kind, Kind::Paragraph(_)) {
                                if run.style().underline.is_some() {
                                    self.context.set_paint(rgb(Color([32, 76, 174])));
                                    let x = f64::from(run.offset());
                                    let y = f64::from(run.baseline() + 1.);
                                    self.context.fill_rect(&Rect::new(
                                        x,
                                        y,
                                        x + f64::from(run.advance()),
                                        y + 1.,
                                    ));
                                } else {
                                    self.context.set_paint(rgb(color));
                                }
                            }
                            let coords: Vec<i16> = run
                                .run()
                                .normalized_coords()
                                .iter()
                                .map(|c| c.to_bits())
                                .collect();
                            self.context
                                .glyph_run(&mut self.resources, run.run().font())
                                .font_size(run.run().font_size())
                                .normalized_coords(&coords)
                                .fill_glyphs(run.positioned_glyphs().map(|g| Glyph {
                                    id: g.id,
                                    x: g.x,
                                    y: g.y,
                                }))?;
                        }
                    }
                }
                if input {
                    if focused {
                        let caret = view.input.selection.focus().geometry(&text.paragraph, 1.5);
                        self.context.set_paint(rgb(Color([32, 32, 32])));
                        let height = if caret.height() > 0.0 {
                            caret.height()
                        } else {
                            f64::from(node.style.font_size) * 1.3
                        };
                        self.context.fill_rect(&Rect::new(
                            caret.x0,
                            caret.y0,
                            caret.x0 + 1.5,
                            caret.y0 + height,
                        ));
                    }
                    self.context.pop_clip();
                }
                self.context.set_transform(document_transform);
            }
            // Children may paint right to the edge of a group link. Draw its focus ring last.
            if view.input.focus_visible
                && let Some(id) = view.input.focused
                && engine
                    .node(id)
                    .is_some_and(|node| matches!(node.kind, Kind::GroupLink(..)))
                && let Some(rect) = view.rects.get(&id)
            {
                self.context.set_transform(document_transform);
                self.context.set_paint(rgb(Color([47, 94, 210])));
                self.context.set_stroke(Stroke::new(2.0));
                self.context
                    .stroke_path(&RoundedRect::from_rect(rect.inset(-1.0), 4.0).to_path(0.1));
            }
            self.paint_select_popup(view, engine, document_transform)?;
            if let Some(mode) = &view.autoscroll {
                self.context.set_transform(
                    Affine::scale(scale)
                        * Affine::translate(mode.anchor.to_vec2())
                        * Affine::scale(1.0 / view.zoom()),
                );
                let ring = Circle::new((0.0, 0.0), 12.0).to_path(0.1);
                self.context.set_paint(rgb(Color([255, 255, 255])));
                self.context.fill_path(&ring);
                self.context.set_paint(rgb(Color([45, 54, 68])));
                self.context.set_stroke(Stroke::new(1.5));
                self.context.stroke_path(&ring);
                let mut arrows = BezPath::new();
                for sign in [-1.0, 1.0] {
                    arrows.move_to((-4.0, sign * 3.0));
                    arrows.line_to((0.0, sign * 8.0));
                    arrows.line_to((4.0, sign * 3.0));
                    arrows.close_path();
                }
                self.context.fill_path(&arrows);
            }
            self.context.pop_clip();
            if let Some((track, thumb)) = view.scrollbar_geometry() {
                self.context.set_transform(Affine::scale(scale));
                self.context.set_paint(rgb(Color([228, 232, 239])));
                self.context.fill_rect(&track);
                self.context.set_paint(rgb(Color([91, 104, 125])));
                let inset = 3.0_f64.min(thumb.width() / 4.0).min(thumb.height() / 4.0);
                self.context.fill_rect(&thumb.inset(-inset));
            }
        }
        self.context.flush();
        self.context.render(&mut self.pixmap, &mut self.resources);
        self.metrics.frames_rendered += 1;
        self.metrics.nodes_visited_for_last_frame =
            layers.iter().map(|layer| layer.view.order.len()).sum();
        self.metrics.nodes_painted_for_last_frame = painted;
        Ok(&self.pixmap)
    }
}
pub(crate) fn image_rect(rect: Rect, width: f64, height: f64, fit: ImageFit) -> Rect {
    let sx = rect.width() / width;
    let sy = rect.height() / height;
    let scale = match fit {
        ImageFit::Contain => sx.min(sy),
        ImageFit::Cover => sx.max(sy),
    };
    let width = width * scale;
    let height = height * scale;
    Rect::from_center_size(rect.center(), (width, height))
}
fn rgb(color: Color) -> AlphaColor<Srgb> {
    AlphaColor::from_rgb8(color.0[0], color.0[1], color.0[2])
}
fn muted(color: Color) -> Color {
    Color(
        color
            .0
            .map(|channel| ((u16::from(channel) + 248) / 2) as u8),
    )
}
