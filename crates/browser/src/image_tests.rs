use super::*;
use crate::{
    reload_tests,
    render::{CpuBackend, image_rect},
    view::View,
};
use image::{ImageEncoder, RgbImage, RgbaImage};
use json_browser_engine::Engine;
use json_browser_protocol::ImageFit;
use serde_json::json;
use vello_cpu::kurbo::Rect;

fn encoded(format: ImageFormat) -> Vec<u8> {
    let mut bytes = Vec::new();
    match format {
        ImageFormat::Jpeg => image::codecs::jpeg::JpegEncoder::new(&mut bytes)
            .encode_image(&RgbImage::from_pixel(4, 2, image::Rgb([220, 40, 20])))
            .unwrap(),
        _ => {
            let rgba = RgbaImage::from_pixel(4, 2, image::Rgba([220, 40, 20, 128]));
            if format == ImageFormat::Png {
                image::codecs::png::PngEncoder::new(&mut bytes)
                    .write_image(&rgba, 4, 2, image::ExtendedColorType::Rgba8)
                    .unwrap();
            } else {
                image::codecs::webp::WebPEncoder::new_lossless(&mut bytes)
                    .write_image(&rgba, 4, 2, image::ExtendedColorType::Rgba8)
                    .unwrap();
            }
        }
    }
    bytes
}

fn document() -> json_browser_protocol::Document {
    json_browser_protocol::parse(&json!({"version":1,"title":"Images","state":{"count":0},"root":{
        "type":"container","layout":{"padding":10,"gap":10},"children":[
            {"type":"image","id":"contain","source":"same.png","width":80,"height":80},
            {"type":"image","id":"cover","source":"same.png","width":80,"height":80,"fit":"cover"},
            {"type":"image","id":"broken","source":"missing.png","width":80,"height":20},
            {"type":"text","text":{"state":"count"}},
            {"type":"button","id":"remove","text":"Remove","onClick":{"action":"remove","target":"contain"}}
        ]}}).to_string(), "images.json").unwrap()
}

#[test]
fn protocol_rejects_invalid_images_before_allocation_including_append_templates() {
    let base = json!({"type":"image","source":"image.png","width":32,"height":24});
    for (key, value) in [
        ("source", json!({"state":"path"})),
        ("source", json!("")),
        ("source", json!("file:///secret")),
        ("source", json!("x".repeat(4097))),
        ("width", json!(0)),
        ("height", json!(-1)),
        ("width", json!(16385)),
        ("fit", json!("stretch")),
        ("children", json!([])),
    ] {
        let mut node = base.clone();
        node[key] = value;
        for root in [
            node.clone(),
            json!({"type":"container","id":"root","children":[{
                "type":"button","text":"Append","onClick":{"action":"append","target":"root","node":node}
            }]}),
        ] {
            assert!(
                json_browser_protocol::parse(
                    &json!({"version":1,"title":"Invalid","root":root}).to_string(),
                    "invalid"
                )
                .is_err(),
                "{key}"
            );
        }
    }
}

#[test]
fn codecs_decode_static_formats_premultiply_alpha_and_reject_bad_or_oversized_data() {
    for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
        let bytes = encoded(format);
        let pixmap = decode_raster(&bytes, MAX_CACHE_BYTES).unwrap();
        assert_eq!((pixmap.width(), pixmap.height()), (4, 2));
        let pixel = pixmap.data()[0];
        if format != ImageFormat::Jpeg {
            assert_eq!((pixel.r, pixel.g, pixel.b, pixel.a), (110, 20, 10, 128));
        } else {
            assert_eq!(pixel.a, 255);
        }
        assert!(decode_raster(&bytes, 31).is_err());
        assert!(decode_raster(&bytes[..bytes.len() / 2], MAX_CACHE_BYTES).is_err());
    }
    assert!(decode_raster(b"<svg/>", MAX_CACHE_BYTES).is_err());
    assert!(decode_raster(&vec![0; MAX_IMAGE_BYTES + 1], MAX_CACHE_BYTES).is_err());
    assert!(
        decode_raster(
            include_bytes!("../../../examples/assets/oversized.png"),
            MAX_CACHE_BYTES
        )
        .is_err()
    );
    assert!(
        decode_raster(
            include_bytes!("../../../examples/assets/animated.png"),
            MAX_CACHE_BYTES
        )
        .unwrap_err()
        .contains("animated")
    );
}

#[test]
fn source_policy_allows_local_and_same_origin_only() {
    let remote = Source::https("https://example.com/app/tasks.json").unwrap();
    assert_eq!(
        resolve_image(Some(&remote), "../icon.png").unwrap(),
        Source::https("https://example.com/icon.png").unwrap()
    );
    for value in [
        "https://other.example/a.png",
        "https://example.com:444/a.png",
        "http://example.com/a.png",
        "https://127.0.0.1/a",
        "C:/secret.png",
        "file:///secret",
        "//other.example/a",
        "https://user:secret@example.com/a",
        "a\\b.png",
    ] {
        assert!(resolve_image(Some(&remote), value).is_err(), "{value}");
    }
    let local = Source::File(std::path::absolute("examples/task-manager.json").unwrap());
    assert_eq!(
        resolve_image(Some(&local), "assets/task-icon.png").unwrap(),
        Source::File(std::path::absolute("examples/assets/task-icon.png").unwrap())
    );
    assert!(resolve_image(Some(&local), "https://example.com/a.png").is_err());
    assert!(resolve_image(None, "a.png").is_err());
}

#[test]
fn static_svg_renders_geometry_at_both_scales_and_reuses_the_cache() {
    let bytes = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="5 5 10 10"><g transform="translate(5 5)" fill="#0077ee"><circle cx="5" cy="5" r="4"/><path d="M1 5h8" stroke="#ff0000" stroke-width="1"/></g></svg>"##;
    let doc = json!({"version":1,"title":"Badge","root":{"type":"image","source":"badge.svg","width":40,"height":40,"alt":"Badge"}});
    let mut engine =
        Engine::new(json_browser_protocol::parse(&doc.to_string(), "badge").unwrap()).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 80., 80.).unwrap();
    let src = view.next_image(&engine).unwrap();
    view.images
        .finish(&src, decode_image(bytes, MAX_CACHE_BYTES));
    let mut renderer = CpuBackend::new();
    for (zoom, scale) in [(100, 1usize), (200, 2)] {
        view.zoom_percent = zoom;
        let frame = renderer
            .render(&view, &engine, (80, 80), 1.0, None, None)
            .unwrap();
        let pixel = |x: usize, y: usize| {
            let p = frame.data()[80 * y + x];
            [p.r, p.g, p.b]
        };
        assert_eq!(pixel(20 * scale, 20 * scale), [255, 0, 0]);
        assert_eq!(pixel(20 * scale, 12 * scale), [0, 119, 238]);
        assert_ne!(pixel(scale, scale), [0, 119, 238]);
    }
    assert_eq!(view.images.decoded, 1);
    assert!(decode_image(bytes, 1).is_err());
}

#[test]
fn svg_profile_rejects_resource_references_and_unsupported_content() {
    for body in [
        r#"<image href="photo.png"/>"#,
        "<script/>",
        "<animate/>",
        "<foreignObject/>",
        "<text>Title</text>",
        r#"<path style="fill:red"/>"#,
        "<defs><linearGradient/></defs>",
        r#"<circle r="1" fill="url(#paint)"/>"#,
        r#"<path onload="unused"/>"#,
    ] {
        let svg =
            format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">{body}</svg>"#);
        assert!(
            decode_image(svg.as_bytes(), MAX_CACHE_BYTES).is_err(),
            "{body}"
        );
    }
}

#[test]
fn completion_reuses_pixels_preserves_engine_and_layout_and_removal_releases_cache() {
    let mut engine = Engine::new(document()).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.sync(&mut engine, 180.0, 320.0).unwrap();
    let ids: Vec<_> = engine.nodes().map(|(id, _)| id).collect();
    let metrics = format!("{:?}", engine.metrics());
    let rects = view.rects.clone();
    let layout_passes = view.metrics.layout_pass_count;
    let mut renderer = CpuBackend::new();
    let placeholder = renderer
        .render(&view, &engine, (180, 320), 1.0, None, None)
        .unwrap()
        .data()
        .to_vec();
    while let Some(source) = view.next_image(&engine) {
        let result = if source == "same.png" {
            decode_image(&encoded(ImageFormat::Png), MAX_CACHE_BYTES)
        } else {
            Err("missing".into())
        };
        view.images.finish(&source, result);
    }
    assert_eq!(view.images.attempts, 2);
    assert_eq!(view.images.decoded, 1);
    assert_eq!(view.images.bytes(), 32);
    view.sync(&mut engine, 180.0, 320.0).unwrap();
    assert_eq!(view.metrics.layout_pass_count, layout_passes);
    assert_eq!(view.rects, rects);
    assert_eq!(engine.nodes().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    assert_eq!(format!("{:?}", engine.metrics()), metrics);
    let rendered = renderer
        .render(&view, &engine, (180, 320), 1.0, None, None)
        .unwrap();
    assert_ne!(rendered.data(), placeholder);
    // Contain letterboxes; cover fills the entire authored box. Both blend alpha.
    let pixel = |x: usize, y: usize| rendered.data()[y * 180 + x];
    assert_eq!(
        (pixel(30, 20).r, pixel(30, 20).g, pixel(30, 20).b),
        (248, 249, 252)
    );
    assert!(pixel(30, 50).r > pixel(30, 50).g);
    assert!(pixel(30, 110).r > pixel(30, 110).g);
    // The failed source keeps the same placeholder pixels.
    assert_eq!(pixel(30, 200), placeholder[200 * 180 + 30]);
    assert!(view.next_image(&engine).is_none());
    engine.click(engine.find("remove").unwrap()).unwrap();
    engine
        .remove_subtree(engine.find("cover").unwrap())
        .unwrap();
    view.sync(&mut engine, 180.0, 320.0).unwrap();
    assert_eq!(view.images.bytes(), 0);
}

#[test]
fn scroll_prioritizes_partial_images_then_offscreen_then_hidden_sources() {
    let image = |source: &str| json!({"type":"image","source":source,"width":40,"height":40});
    let root = json!({"type":"container","children":[
        {"type":"container","bindings":{"visible":false},"children":[image("hidden.png")]},
        image("top.png"), image("offscreen.png"), image("shared.png"), image("middle.png"),
        image("shared.png"), image("last.png")
    ]});
    let doc = json!({"version":1,"title":"Scroll priority","root":root});
    let mut engine =
        Engine::new(json_browser_protocol::parse(&doc.to_string(), "scroll").unwrap()).unwrap();
    let mut view = View::new(&mut engine).unwrap();
    view.origin_y = 32.;
    view.sync(&mut engine, 100., 40.).unwrap();
    let top = view.next_image(&engine).unwrap();
    assert_eq!(top, "top.png");
    // Keep one pixel of the repeated image above the last image in view.
    assert!(view.scroll_by(199.));
    view.images.finish(&top, Err("fixture".into()));
    for expected in [
        "shared.png",
        "last.png",
        "offscreen.png",
        "middle.png",
        "hidden.png",
    ] {
        let source = view.next_image(&engine).unwrap();
        assert_eq!(source, expected);
        view.images.finish(&source, Err("fixture".into()));
    }
    assert!(view.next_image(&engine).is_none());
}

#[test]
fn contain_and_cover_center_without_distorting_and_cache_admission_is_bounded() {
    let rect = Rect::new(10.0, 20.0, 110.0, 120.0);
    assert_eq!(
        image_rect(rect, 200.0, 100.0, ImageFit::Contain),
        Rect::new(10.0, 45.0, 110.0, 95.0)
    );
    assert_eq!(
        image_rect(rect, 200.0, 100.0, ImageFit::Cover),
        Rect::new(-40.0, 20.0, 160.0, 120.0)
    );
    let root = json!({"type":"container","children":(0..140).map(|i| json!({"type":"image","source":format!("{i}.png"),"width":1,"height":1})).collect::<Vec<_>>()});
    let mut engine = Engine::new(
        json_browser_protocol::parse(
            &json!({"version":1,"title":"Bound","root":root}).to_string(),
            "bound",
        )
        .unwrap(),
    )
    .unwrap();
    let mut view = View::new(&mut engine).unwrap();
    assert!(view.images.entries.is_empty());
    view.sync(&mut engine, 50., 1.).unwrap();
    assert!(view.scroll_by(view.max_scroll_y()));
    // Three distinct 16 MiB pixmaps: only two can be retained.
    for index in 0..3 {
        let source = view.next_image(&engine).unwrap();
        if index == 0 {
            assert_eq!(source, "139.png");
        }
        let pixmap = Arc::new(Pixmap::new(2048, 2048));
        view.images
            .finish(&source, Ok(DecodedImage::Raster(pixmap)));
        assert_eq!(view.images.bytes(), (index + 1).min(2) * 16 * 1024 * 1024);
    }
    assert_eq!(view.images.decoded, 2);
    while let Some(source) = view.next_image(&engine) {
        view.images.finish(&source, Err("fixture".into()));
    }
    assert_eq!(view.images.attempts, MAX_CACHE_ENTRIES as u64);
    assert_eq!(view.images.entries.len(), MAX_CACHE_ENTRIES);
}

#[test]
fn background_file_load_completes_off_caller_thread_and_late_document_results_are_ignored() {
    let fixture = reload_tests::DocumentFile::new(
        &json!({"version":1,"title":"Fixture","root":{"type":"text","text":"x"}}),
    );
    std::fs::write(&fixture.0, encoded(ImageFormat::WebP)).unwrap();
    let (send, receive) = mpsc::channel();
    let loader =
        ImageLoader::spawn(move |event| send.send((std::thread::current().id(), event)).is_ok())
            .unwrap();
    loader
        .request(
            1,
            "same.png".into(),
            Source::File(fixture.0.clone()),
            MAX_CACHE_BYTES,
            crate::development::Policy::Public,
        )
        .unwrap();
    let (thread, event) = receive
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    assert_ne!(thread, std::thread::current().id());
    assert!(event.result.is_ok());
    let mut app = reload_tests::app(None);
    app.image_busy = Some((1, "same.png".into()));
    let metrics = format!("{:?}", app.engine.metrics());
    app.document_generation = 2;
    assert!(app.finish_image(event));
    assert_eq!(app.view.images.bytes(), 0);
    assert_eq!(format!("{:?}", app.engine.metrics()), metrics);
    assert!(app.image_busy.is_none());
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(&fixture.0)
        .unwrap();
    file.set_len(MAX_IMAGE_BYTES as u64 + 1).unwrap();
    assert!(read_file(&fixture.0).unwrap_err().contains("8 MiB"));
}
