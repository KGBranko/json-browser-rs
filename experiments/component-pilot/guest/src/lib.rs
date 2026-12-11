#[allow(unsafe_code)]
mod bindings {
    wit_bindgen::generate!({ path: "wit", world: "widget" });
}
use bindings::exports::json_browser::component_pilot::component::{
    Emission, Guest, Property, Scalar,
};
struct Component;
fn max() -> u32 {
    if cfg!(feature = "progress100") {
        100
    } else {
        5
    }
}
fn snapshot(properties: Vec<Property>) -> Result<(String, u32), String> {
    let mut label = None;
    let mut value = None;
    for p in properties {
        match (p.name.as_str(), p.value) {
            ("label", Scalar::Text(s)) => label = Some(s),
            ("value", Scalar::Unsigned(n)) => value = Some(n),
            ("enabled", Scalar::Flag(_)) => {}
            _ => return Err("Unsupported property".into()),
        }
    }
    let value = value.ok_or("Missing value")?;
    if value > max() {
        return Err("Value outside range".into());
    }
    Ok((label.ok_or("Missing label")?, value))
}
fn button_id(n: u32) -> String {
    format!("choose-{n}")
}
impl Guest for Component {
    fn describe() -> Result<String, String> {
        Ok(if cfg!(feature = "progress100") {
            include_str!("../descriptors/progress100.json")
        } else if cfg!(feature = "progress") {
            include_str!("../descriptors/progress.json")
        } else if cfg!(feature = "variant-b") {
            include_str!("../descriptors/rating-b.json")
        } else {
            include_str!("../descriptors/rating-a.json")
        }
        .into())
    }
    fn present(properties: Vec<Property>) -> Result<String, String> {
        let (label, value) = snapshot(properties)?;
        #[cfg(feature = "faults")]
        match label.as_str() {
            "trap" => panic!("conformance trap"),
            "loop" => loop {
                std::hint::black_box(0);
            },
            "oversized" => return Ok("x".repeat(16 * 1024 + 1)),
            "malformed" => return Ok("{}".into()),
            _ => {}
        }
        let quote = |s: String| serde_json::to_string(&s).unwrap();
        let mut nodes = vec![format!(
            r#"{{"id":"caption","text":{}}}"#,
            quote(format!("{label}: {value} of {}", max()))
        )];
        if cfg!(feature = "progress") {
            let mut commands =
                vec![r#"{"op":"rect","bounds":[0,0,300,40],"color":[224,230,240]}"#.to_string()];
            if value > 0 {
                let x = 10.0 + 280.0 * f64::from(value) / f64::from(max());
                let color = if cfg!(feature = "variant-b") {
                    "105,65,165"
                } else {
                    "47,94,210"
                };
                commands.push(format!(
                    r#"{{"op":"rect","bounds":[10,10,{x},30],"color":[{color}]}}"#
                ));
            }
            nodes.push(format!(
                r#"{{"id":"bar","commands":[{}]}}"#,
                commands.join(",")
            ));
        } else {
            for n in 0..=5 {
                let text = format!(
                    "{label}: {}, {}",
                    if n == 0 {
                        "Clear".into()
                    } else {
                        format!("{n} of 5")
                    },
                    if n == value {
                        "selected"
                    } else {
                        "not selected"
                    }
                );
                nodes.push(format!(
                    r#"{{"id":"{}","text":{}}}"#,
                    button_id(n),
                    quote(text)
                ));
            }
        }
        Ok(format!(r#"{{"version":1,"nodes":[{}]}}"#, nodes.join(",")))
    }
    fn activate(properties: Vec<Property>, source: String) -> Result<Option<Emission>, String> {
        let _ = snapshot(properties)?;
        if cfg!(feature = "progress") {
            return Err("Read-only component".into());
        }
        let n = source
            .strip_prefix("choose-")
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|n| *n <= 5)
            .ok_or("Unknown rating action")?;
        Ok(Some(Emission {
            event: "change".into(),
            value: Scalar::Unsigned(n),
        }))
    }
}
#[allow(unsafe_code)]
mod exports {
    use super::{Component, bindings};
    bindings::export!(Component with_types_in bindings);
}
