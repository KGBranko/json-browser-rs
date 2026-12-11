use super::*;
use serde_json::{Value, json};

fn assert_same_frame(
    view: &View,
    engine: &Engine,
    optimized: &mut CpuBackend,
    reference: &mut CpuBackend,
    dpi: f64,
) {
    let pixels = optimized
        .render(view, engine, (480, 360), dpi, None, None)
        .unwrap();
    let expected = reference
        .render(view, engine, (480, 360), dpi, None, None)
        .unwrap();
    assert!(
        pixels.data_as_u8_slice() == expected.data_as_u8_slice(),
        "pixel mismatch at scroll {}, zoom {}, DPI {dpi}",
        view.scroll_y(),
        view.zoom()
    );
    assert!(
        optimized.metrics.nodes_painted_for_last_frame
            < reference.metrics.nodes_painted_for_last_frame
    );
}

#[test]
fn culling_matches_full_paint_across_scroll_zoom_focus_and_dropdown_changes() {
    let mut doc: Value =
        serde_json::from_str(include_str!("../../../examples/controls.json")).unwrap();
    let children = doc["root"]["children"].as_array_mut().unwrap();
    for i in 0..28 {
        let label = if i % 7 == 0 {
            "Á 文字 🙂"
        } else {
            "List row"
        };
        children.insert(
            0,
            json!({
                "type": "container", "style": {"background": "#EEEEEE"},
                "children": [{"type": "text", "text": format!("{label} {i}")}]
            }),
        );
    }
    children.push(json!({"type":"input","id":"edit","value":{"state":"draft"}}));
    doc["state"]["draft"] = json!("A long editable value with a caret at the end.");
    let mut engine =
        Engine::new(json_browser_protocol::parse(&doc.to_string(), "scroll controls").unwrap())
            .unwrap();
    let mut view = View::new(&mut engine).unwrap();
    let mut optimized = CpuBackend::new();
    let mut reference = CpuBackend::new();
    reference.disable_culling = true;
    let select = engine.find("priority").unwrap();
    let edit = engine.find("edit").unwrap();
    view.document_scrollbar = true;
    for (zoom, dpi) in [(100, 1.), (150, 1.25), (75, 1.5)] {
        view.zoom_percent = zoom;
        let scale = view.zoom() * dpi;
        view.origin_y = 32. / scale;
        view.sync(&mut engine, (480. / scale) as f32, (328. / scale) as f32)
            .unwrap();
        for offset in [0., view.max_scroll_y() * 0.43 + 0.5, view.max_scroll_y()] {
            view.scroll_by(offset - view.scroll_y());
            assert_same_frame(&view, &engine, &mut optimized, &mut reference, dpi);
        }
        view.set_focus(&engine, Some(edit), true);
        view.reveal_focused_control(&engine, edit);
        assert_same_frame(&view, &engine, &mut optimized, &mut reference, dpi);
        let edge = view.rects[&select].y1 + 1. - view.scroll_y();
        view.set_focus(&engine, Some(select), true);
        view.scroll_by(edge);
        assert_same_frame(&view, &engine, &mut optimized, &mut reference, dpi);
        view.reveal_control(select);
        view.activate_control(&mut engine, select).unwrap();
        view.select_key(&mut engine, select, winit::keyboard::NamedKey::End)
            .unwrap();
        assert!(view.select_popup.is_some());
        assert_same_frame(&view, &engine, &mut optimized, &mut reference, dpi);
        view.activate_control(&mut engine, select).unwrap();
        assert!(view.select_popup.is_none());
        assert_eq!(view.input.focused, Some(select));
        view.sync(&mut engine, (480. / scale) as f32, (328. / scale) as f32)
            .unwrap();
        assert_same_frame(&view, &engine, &mut optimized, &mut reference, dpi);
    }
}

fn packing_list(count: usize) -> Engine {
    let mut doc: Value =
        serde_json::from_str(include_str!("../../../examples/packing-list.json")).unwrap();
    doc["state"]["items"] = (0..count)
        .map(|i| {
            json!({
                "id": format!("key{i}"),
                "name": format!("Packing item {i}"),
                "quantity": 1,
                "packed": false,
            })
        })
        .collect();
    Engine::new(json_browser_protocol::parse(&doc.to_string(), "packing list").unwrap()).unwrap()
}

#[test]
#[ignore = "release-mode packing list benchmark; run explicitly with --ignored --nocapture"]
fn packing_list_render_benchmark() {
    use std::{hint::black_box, time::Instant};
    for count in [2, 50, 250, 1000] {
        let mut engine = packing_list(count);
        let mut view = View::new(&mut engine).unwrap();
        view.sync(&mut engine, 960., 640.).unwrap();
        view.scroll_by(view.max_scroll_y() * 0.5);
        let mut renderer = CpuBackend::new();
        let key = format!("key{}", count / 2);
        let mut samples = Vec::new();
        for i in 0..35 {
            engine
                .write_item("items", &key, "name", json!(format!("Changed text {i}")))
                .unwrap();
            view.sync(&mut engine, 960., 640.).unwrap();
            engine
                .write_item("items", &key, "packed", json!(i % 2 == 0))
                .unwrap();
            view.sync(&mut engine, 960., 640.).unwrap();
            let start = Instant::now();
            black_box(
                renderer
                    .render(&view, &engine, (960, 640), 1., None, None)
                    .unwrap()
                    .data_as_u8_slice(),
            );
            if i >= 4 {
                samples.push(start.elapsed());
            }
        }
        samples.sort_unstable();
        println!(
            "{count} rows: median {:.3} ms, p95 {:.3} ms, {} nodes visited, {} painted",
            samples[15].as_secs_f64() * 1000.,
            samples[29].as_secs_f64() * 1000.,
            renderer.metrics.nodes_visited_for_last_frame,
            renderer.metrics.nodes_painted_for_last_frame
        );
    }
}
