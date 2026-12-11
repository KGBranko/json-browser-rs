//! Validated display data painted into the caller's existing Vello CPU context.
use anyhow::{Context, Result, bail, ensure};
use json_browser_ex2_host::Prepared;
use serde::Deserialize;
use vello_cpu::{
    RenderContext,
    color::{AlphaColor, Srgb},
    kurbo::{Affine, BezPath, Circle, Rect, RoundedRect, Shape, Stroke},
};
use wasmtime::{
    Store, StoreLimitsBuilder,
    component::{
        Component, Linker, TypedFunc,
        types::{ComponentItem, Type},
    },
};

pub const INTERFACE: &str = "json-browser:ex4/drawing@0.1.0";
pub const MAX_DRAWING_BYTES: usize = 16 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawing {
    target: String,
    width: f64,
    height: f64,
    frames: Vec<Frame>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Frame {
    name: String,
    commands: Vec<Command>,
}
#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
enum Command {
    Rect {
        bounds: [f64; 4],
        color: [u8; 3],
    },
    Circle {
        center: [f64; 2],
        radius: f64,
        color: [u8; 3],
    },
    Polygon {
        points: Vec<[f64; 2]>,
        color: [u8; 3],
    },
}
#[derive(Default, Clone, Copy)]
pub struct Appearance {
    pub enabled: bool,
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
}

impl Drawing {
    pub fn parse(text: &str) -> Result<Self> {
        ensure!(
            text.len() <= MAX_DRAWING_BYTES,
            "drawing exceeds byte limit"
        );
        let drawing: Self = serde_json::from_str(text).context("drawing JSON")?;
        ensure!(
            !drawing.target.is_empty()
                && drawing.target.len() <= 64
                && drawing
                    .target
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'),
            "invalid drawing target"
        );
        ensure!(
            (32.0..=512.0).contains(&drawing.width) && (32.0..=512.0).contains(&drawing.height),
            "drawing dimensions must be 32..512"
        );
        ensure!(
            !drawing.frames.is_empty() && drawing.frames.len() <= 4,
            "drawing must have 1..4 frames"
        );
        let mut commands = 0;
        let mut vertices = 0;
        let mut names = std::collections::HashSet::new();
        let coordinate = |v: &f64| v.is_finite() && v.abs() <= 2048.0;
        for frame in &drawing.frames {
            ensure!(
                !frame.name.is_empty()
                    && frame.name.len() <= 128
                    && !frame.name.chars().any(char::is_control)
                    && names.insert(&frame.name),
                "invalid or duplicate frame name"
            );
            ensure!(!frame.commands.is_empty(), "empty drawing frame");
            commands += frame.commands.len();
            for command in &frame.commands {
                match command {
                    Command::Rect { bounds, .. } => ensure!(
                        bounds.iter().all(coordinate)
                            && bounds[2] > bounds[0]
                            && bounds[3] > bounds[1],
                        "invalid rectangle"
                    ),
                    Command::Circle { center, radius, .. } => ensure!(
                        center.iter().all(coordinate)
                            && radius.is_finite()
                            && (0.0..=2048.0).contains(radius),
                        "invalid circle"
                    ),
                    Command::Polygon { points, .. } => {
                        ensure!(
                            points.len() >= 3 && points.iter().flatten().all(coordinate),
                            "invalid polygon"
                        );
                        vertices += points.len();
                    }
                }
            }
        }
        ensure!(
            commands <= 64 && vertices <= 256,
            "drawing complexity limit exceeded"
        );
        Ok(drawing)
    }
    pub fn target(&self) -> &str {
        &self.target
    }
    pub fn size(&self) -> (f32, f32) {
        (self.width as f32, self.height as f32)
    }
    pub fn has_frame(&self, name: &str) -> bool {
        self.frames.iter().any(|f| f.name == name)
    }

    /// The caller's viewport clip remains active. Guests never own transforms,
    /// clip stacks, renderer handles, or a callback from the paint loop.
    pub fn paint(
        &self,
        context: &mut RenderContext,
        bounds: Rect,
        transform: Affine,
        name: &str,
        appearance: Appearance,
    ) -> bool {
        let Some(frame) = self.frames.iter().find(|f| f.name == name) else {
            return false;
        };
        context.set_transform(transform);
        context.push_clip_rect(&bounds);
        let scale = (bounds.width() / self.width).min(bounds.height() / self.height);
        let origin = (
            bounds.x0 + (bounds.width() - self.width * scale) / 2.0,
            bounds.y0 + (bounds.height() - self.height * scale) / 2.0,
        );
        context.set_transform(transform * Affine::translate(origin) * Affine::scale(scale));
        for command in &frame.commands {
            let color = match command {
                Command::Rect { color, .. }
                | Command::Circle { color, .. }
                | Command::Polygon { color, .. } => *color,
            };
            let color = color.map(|c| {
                if !appearance.enabled {
                    ((u16::from(c) + 248) / 2) as u8
                } else {
                    c.saturating_sub(if appearance.pressed {
                        35
                    } else if appearance.hovered {
                        15
                    } else {
                        0
                    })
                }
            });
            context.set_paint(AlphaColor::<Srgb>::from_rgb8(color[0], color[1], color[2]));
            match command {
                Command::Rect { bounds, .. } => {
                    context.fill_rect(&Rect::new(bounds[0], bounds[1], bounds[2], bounds[3]))
                }
                Command::Circle { center, radius, .. } => {
                    context.fill_path(&Circle::new((center[0], center[1]), *radius).to_path(0.1))
                }
                Command::Polygon { points, .. } => {
                    let mut path = BezPath::new();
                    path.move_to((points[0][0], points[0][1]));
                    for p in &points[1..] {
                        path.line_to((p[0], p[1]));
                    }
                    path.close_path();
                    context.fill_path(&path);
                }
            }
        }
        context.set_transform(transform);
        if appearance.focused {
            context.set_paint(AlphaColor::<Srgb>::from_rgb8(255, 255, 255));
            context.set_stroke(Stroke::new(2.0));
            context.stroke_path(&RoundedRect::from_rect(bounds.inset(-3.0), 6.0).to_path(0.1));
        }
        context.pop_clip();
        true
    }
}

/// Validate both experimental interfaces before invoking either initialization.
pub fn prepare(runtime: &wasmtime::Engine, bytes: &[u8]) -> Result<(Prepared, Drawing)> {
    ensure!(
        bytes.len() <= json_browser_ex2_host::MAX_COMPONENT_BYTES
            && bytes.starts_with(b"\0asm\x0d\0\x01\0"),
        "expected bounded ordinary component bytes"
    );
    let component = Component::new(runtime, bytes)?;
    let prepared = Prepared::from_component(runtime, &component)?;
    let Some(ComponentItem::ComponentInstance(interface)) = component
        .component_type()
        .get_export(runtime, INTERFACE)
        .map(|e| e.ty)
    else {
        bail!("missing drawing@0.1.0 interface")
    };
    let Some(ComponentItem::ComponentFunc(function)) =
        interface.get_export(runtime, "describe").map(|e| e.ty)
    else {
        bail!("missing drawing describe")
    };
    ensure!(
        !function.async_()
            && function.params().len() == 0
            && function.results().collect::<Vec<_>>() == [Type::String],
        "drawing describe must be synchronous () -> string"
    );
    let export = component
        .get_export_index(None, INTERFACE)
        .context("drawing interface index")?;
    let export = component
        .get_export_index(Some(&export), "describe")
        .context("drawing function index")?;
    let limits = StoreLimitsBuilder::new()
        .memory_size(16 * 1024 * 1024)
        .memories(2)
        .tables(2)
        .table_elements(4096)
        .instances(8)
        .trap_on_grow_failure(true)
        .build();
    let mut store = Store::new(runtime, limits);
    store.limiter(|l| l);
    store.set_fuel(100_000)?;
    store.set_epoch_deadline(u64::MAX / 2);
    let instance = Linker::new(runtime).instantiate(&mut store, &component)?;
    let describe: TypedFunc<(), (String,)> = instance.get_typed_func(&mut store, export)?;
    let (text,) = describe.call(&mut store, ())?;
    Ok((prepared, Drawing::parse(&text)?))
}

#[cfg(test)]
mod tests;
