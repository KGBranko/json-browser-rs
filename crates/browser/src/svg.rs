//! Static SVG geometry decoded on the image worker and painted by the normal Vello backend.
use std::mem::size_of;
use usvg::{roxmltree, tiny_skia_path::PathSegment};
use vello_cpu::{
    RenderContext,
    color::{AlphaColor, Srgb},
    kurbo::{Affine, BezPath, Cap, Join, PathEl, Stroke},
    peniko::Fill,
};

const MAX_SOURCE: usize = 512 * 1024;
const MAX_SEGMENTS: usize = 32_768;
type Color = AlphaColor<Srgb>;

pub struct Svg {
    pub size: (f64, f64),
    pub bytes: usize,
    paths: Box<[PaintedPath]>,
}

struct PaintedPath {
    geometry: BezPath,
    transform: Affine,
    fill: Option<(Color, Fill)>,
    stroke: Option<(Color, Stroke)>,
}

impl Svg {
    pub fn decode(bytes: &[u8], budget: usize) -> Result<Self, String> {
        if bytes.len() > MAX_SOURCE {
            return Err("SVG exceeds 512 KiB".into());
        }
        let xml = std::str::from_utf8(bytes).map_err(|_| "expected UTF-8 SVG")?;
        let doc = roxmltree::Document::parse_with_options(
            xml,
            roxmltree::ParsingOptions {
                nodes_limit: 4096,
                ..Default::default()
            },
        )
        .map_err(|e| e.to_string())?;
        let root = doc.root_element();
        if !root.has_tag_name(("http://www.w3.org/2000/svg", "svg")) {
            return Err("expected an SVG root with the SVG namespace".into());
        }
        for node in root.descendants().filter(|n| n.is_element()) {
            let tag = node.tag_name();
            if node.ancestors().take(34).count() > 33
                || tag.namespace() != root.tag_name().namespace()
                || !(node == root
                    || matches!(
                        tag.name(),
                        "g" | "path"
                            | "rect"
                            | "circle"
                            | "ellipse"
                            | "line"
                            | "polygon"
                            | "polyline"
                            | "title"
                            | "desc"
                    ))
            {
                return Err(format!(
                    "unsupported SVG element or nesting: {}",
                    tag.name()
                ));
            }
            for a in node.attributes() {
                if a.namespace().is_some()
                    || !matches!(
                        a.name(),
                        "id" | "version"
                            | "viewBox"
                            | "preserveAspectRatio"
                            | "width"
                            | "height"
                            | "x"
                            | "y"
                            | "x1"
                            | "x2"
                            | "y1"
                            | "y2"
                            | "cx"
                            | "cy"
                            | "r"
                            | "rx"
                            | "ry"
                            | "d"
                            | "points"
                            | "transform"
                            | "fill"
                            | "color"
                            | "fill-rule"
                            | "fill-opacity"
                            | "stroke"
                            | "stroke-width"
                            | "stroke-opacity"
                            | "stroke-linecap"
                            | "stroke-linejoin"
                            | "stroke-miterlimit"
                    )
                    || a.value().to_ascii_lowercase().contains("url(")
                {
                    return Err(format!("unsupported SVG attribute or paint: {}", a.name()));
                }
            }
        }
        let options = usvg::Options {
            image_href_resolver: usvg::ImageHrefResolver {
                resolve_data: Box::new(|_, _, _| None),
                resolve_string: Box::new(|_, _| None),
            },
            ..Default::default()
        };
        let tree = usvg::Tree::from_xmltree(&doc, &options).map_err(|e| e.to_string())?;
        let size = (
            f64::from(tree.size().width()),
            f64::from(tree.size().height()),
        );
        if size.0 > 8192.0 || size.1 > 8192.0 {
            return Err("SVG viewport exceeds 8192 units".into());
        }
        let mut paths = Vec::new();
        let mut bytes = size_of::<Svg>();
        if bytes > budget {
            return Err("SVG exceeds remaining cache limit".into());
        }
        // Bound off-canvas geometry before it reaches the curve tessellator.
        if let Some(bounds) = tree.root().abs_stroke_bounding_box()
            && ([bounds.left(), bounds.right()]
                .iter()
                .any(|x| f64::from(x.abs()) > size.0 * 64.0)
                || [bounds.top(), bounds.bottom()]
                    .iter()
                    .any(|y| f64::from(y.abs()) > size.1 * 64.0))
        {
            return Err("SVG geometry extends too far outside its viewport".into());
        }
        let mut segments = 0;
        collect(tree.root(), &mut paths, &mut bytes, budget, &mut segments)?;
        Ok(Self {
            size,
            bytes,
            paths: paths.into_boxed_slice(),
        })
    }

    pub fn paint(&self, context: &mut RenderContext, transform: Affine) {
        for path in &self.paths {
            context.set_transform(transform * path.transform);
            if let Some((color, rule)) = path.fill {
                context.set_fill_rule(rule);
                context.set_paint(color);
                context.fill_path(&path.geometry);
            }
            if let Some((color, stroke)) = &path.stroke {
                context.set_paint(*color);
                context.set_stroke(stroke.clone());
                context.stroke_path(&path.geometry);
            }
        }
        context.set_fill_rule(Fill::NonZero);
    }
}

fn collect(
    group: &usvg::Group,
    paths: &mut Vec<PaintedPath>,
    bytes: &mut usize,
    budget: usize,
    segments: &mut usize,
) -> Result<(), String> {
    for node in group.children() {
        let path = match node {
            usvg::Node::Group(g) => {
                collect(g, paths, bytes, budget, segments)?;
                continue;
            }
            usvg::Node::Path(p) => p,
            _ => return Err("expected static SVG geometry".into()),
        };
        let count = path.data().len();
        *segments += count;
        *bytes += size_of::<PaintedPath>() + count * size_of::<PathEl>();
        if *segments > MAX_SEGMENTS || *bytes > budget {
            return Err("SVG exceeds geometry or remaining cache limit".into());
        }
        let t = path.abs_transform();
        let transform = Affine::new([t.sx, t.ky, t.kx, t.sy, t.tx, t.ty].map(f64::from));
        let mut geometry = BezPath::from_vec(Vec::with_capacity(count));
        let point = |p: usvg::tiny_skia_path::Point| (f64::from(p.x), f64::from(p.y));
        for segment in path.data().segments() {
            match segment {
                PathSegment::MoveTo(p) => geometry.move_to(point(p)),
                PathSegment::LineTo(p) => geometry.line_to(point(p)),
                PathSegment::QuadTo(a, b) => geometry.quad_to(point(a), point(b)),
                PathSegment::CubicTo(a, b, c) => geometry.curve_to(point(a), point(b), point(c)),
                PathSegment::Close => geometry.close_path(),
            }
        }
        let fill = if let Some(f) = path.fill() {
            let rule = match f.rule() {
                usvg::FillRule::EvenOdd => Fill::EvenOdd,
                usvg::FillRule::NonZero => Fill::NonZero,
            };
            Some((color(f.paint(), f.opacity())?, rule))
        } else {
            None
        };
        let stroke = if let Some(s) = path.stroke() {
            let cap = match s.linecap() {
                usvg::LineCap::Butt => Cap::Butt,
                usvg::LineCap::Round => Cap::Round,
                usvg::LineCap::Square => Cap::Square,
            };
            let join = match s.linejoin() {
                usvg::LineJoin::Miter => Join::Miter,
                usvg::LineJoin::Round => Join::Round,
                usvg::LineJoin::Bevel => Join::Bevel,
                usvg::LineJoin::MiterClip => return Err("unsupported SVG miter-clip join".into()),
            };
            let stroke = Stroke::new(f64::from(s.width().get()))
                .with_caps(cap)
                .with_join(join)
                .with_miter_limit(f64::from(s.miterlimit().get()));
            Some((color(s.paint(), s.opacity())?, stroke))
        } else {
            None
        };
        paths.push(PaintedPath {
            geometry,
            transform,
            fill,
            stroke,
        });
    }
    Ok(())
}

fn color(paint: &usvg::Paint, opacity: usvg::Opacity) -> Result<Color, String> {
    let usvg::Paint::Color(c) = paint else {
        return Err("expected a solid SVG color".into());
    };
    Ok(Color::from_rgba8(c.red, c.green, c.blue, opacity.to_u8()))
}
