use super::*;
use serde_json::json;
use vello_cpu::{Pixmap, Resources};

fn source() -> serde_json::Value {
    json!({"target":"toggle","width":80,"height":60,"frames":[
        {"name":"Complete task","commands":[{"op":"rect","bounds":[-100,-100,300,300],"color":[200,20,40]}]},
        {"name":"Reopen task","commands":[{"op":"circle","center":[40,30],"radius":100,"color":[10,180,90]}]}
    ]})
}

#[test]
fn rejects_invalid_or_unbounded_display_data() {
    for value in [
        json!({"unexpected":1}),
        {
            let mut v = source();
            v["width"] = json!(0);
            v
        },
        {
            let mut v = source();
            v["target"] = json!("../host");
            v
        },
        {
            let mut v = source();
            v["frames"][1]["name"] = json!("Complete task");
            v
        },
        {
            let mut v = source();
            v["frames"][0]["commands"][0]["bounds"] = json!([0, 0, 1e100, 1]);
            v
        },
        {
            let mut v = source();
            v["frames"][0]["commands"][0]["op"] = json!("popclip");
            v
        },
        {
            let mut v = source();
            v["frames"][0]["commands"] = json!(vec![
                json!({"op":"circle","center":[0,0],"radius":1,"color":[0,0,0]});
                65
            ]);
            v
        },
        {
            let mut v = source();
            v["frames"][0]["commands"] =
                json!([{"op":"polygon","points":vec![[0,0];257],"color":[0,0,0]}]);
            v
        },
    ] {
        assert!(Drawing::parse(&value.to_string()).is_err(), "{value}");
    }
    assert!(Drawing::parse(&" ".repeat(MAX_DRAWING_BYTES + 1)).is_err());
    assert!(Drawing::parse(&source().to_string()).is_ok());
}

fn pixels(name: &str, scale: f64, appearance: Appearance) -> Pixmap {
    let drawing = Drawing::parse(&source().to_string()).unwrap();
    let mut context = RenderContext::new(240, 160);
    context.set_transform(Affine::scale(scale));
    // A tighter viewport cuts the lower portion of the surface.
    context.push_clip_rect(&Rect::new(0.0, 0.0, 100.0, 60.0));
    assert!(drawing.paint(
        &mut context,
        Rect::new(10.0, 10.0, 90.0, 70.0),
        Affine::scale(scale),
        name,
        appearance
    ));
    context.pop_clip();
    let mut pixels = Pixmap::new(240, 160);
    context.flush();
    context.render(&mut pixels, &mut Resources::new());
    pixels
}

#[test]
fn caller_surface_and_viewport_clips_survive_scale_and_guest_overdraw() {
    for scale in [1.0, 2.0] {
        let pixels = pixels(
            "Complete task",
            scale,
            Appearance {
                enabled: true,
                ..Default::default()
            },
        );
        for y in 0..160 {
            for x in 0..240 {
                let alpha = pixels.data()[y * 240 + x].a;
                let inside = (10.0 * scale..90.0 * scale).contains(&(x as f64))
                    && (10.0 * scale..60.0 * scale).contains(&(y as f64));
                assert_eq!(alpha > 0, inside, "scale={scale} x={x} y={y}");
            }
        }
    }
}

#[test]
fn frames_disabled_focus_and_unknown_frame_behavior_are_explicit() {
    let open = pixels(
        "Complete task",
        1.0,
        Appearance {
            enabled: true,
            ..Default::default()
        },
    );
    let done = pixels(
        "Reopen task",
        1.0,
        Appearance {
            enabled: true,
            ..Default::default()
        },
    );
    let disabled = pixels("Complete task", 1.0, Appearance::default());
    let focused = pixels(
        "Complete task",
        1.0,
        Appearance {
            enabled: true,
            focused: true,
            ..Default::default()
        },
    );
    let at = |p: &Pixmap, x: usize, y: usize| {
        let p = p.data()[y * 240 + x];
        [p.r, p.g, p.b]
    };
    assert_ne!(at(&open, 40, 40), at(&done, 40, 40));
    assert_ne!(at(&open, 40, 40), at(&disabled, 40, 40));
    assert_ne!(at(&open, 13, 30), at(&focused, 13, 30));
    let drawing = Drawing::parse(&source().to_string()).unwrap();
    assert!(!drawing.paint(
        &mut RenderContext::new(10, 10),
        Rect::new(0.0, 0.0, 10.0, 10.0),
        Affine::IDENTITY,
        "unknown",
        Appearance::default()
    ));
}

#[test]
fn missing_or_wrong_drawing_signature_rejects_before_guest_initialization() -> Result<()> {
    let runtime = json_browser_ex2_host::runtime()?;
    let bytes = wat::parse_str(
        r#"(component
      (core module $m (memory (export "memory") 1)
        (func $start (loop br 0)) (start $start)
        (func (export "text") (result i32) i32.const 0)
        (func (export "toggle") (param i32) (result i32) local.get 0))
      (core instance $i (instantiate $m))
      (alias core export $i "memory" (core memory $mem))
      (alias core export $i "text" (core func $text))
      (alias core export $i "toggle" (core func $toggle))
      (func $describe (result string) (canon lift (core func $text) (memory $mem)))
      (func $toggle-fn (param "completed" bool) (result bool) (canon lift (core func $toggle)))
      (instance $composition (export "describe" (func $describe)) (export "request-completion" (func $toggle-fn)))
      (export "json-browser:ex2/composition@0.2.0" (instance $composition))
      (func $wrong (result u32) (canon lift (core func $text)))
      (instance $drawing (export "describe" (func $wrong)))
      (export "json-browser:ex4/drawing@0.1.0" (instance $drawing)))"#,
    )?;
    let error = prepare(&runtime, &bytes).err().expect("wrong signature");
    assert!(error.to_string().contains("() -> string"), "{error:#}");
    Ok(())
}
