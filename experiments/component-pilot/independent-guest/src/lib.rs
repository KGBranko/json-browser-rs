// wit-bindgen emits the canonical ABI shims in this module.
#[allow(unsafe_code)]
mod abi {
    wit_bindgen::generate!({
        world: "widget",
        path: "../../../docs/component-pilot/component.wit",
    });
    use super::Widget;
    export!(Widget);
}

use abi::exports::json_browser::component_pilot::component::{Emission, Guest, Property, Scalar};
use std::fmt::Write;

struct Widget;

const IS_PROGRESS: bool = cfg!(feature = "progress");
const IS_BALLOT: bool = cfg!(feature = "ballot");
const MAXIMUM: u32 = if cfg!(feature = "percent") { 100 } else { 5 };
const IDS: [&str; 6] = ["zero", "one", "two", "three", "four", "five"];

struct Snapshot<'a> {
    label: &'a str,
    score: u32,
    enabled: bool,
}

impl<'a> Snapshot<'a> {
    fn read(properties: &'a [Property]) -> Result<Self, String> {
        let (enabled, rest) = if IS_PROGRESS {
            (false, properties)
        } else {
            let Some((first, rest)) = properties.split_first() else {
                return Err("Missing enabled property".into());
            };
            match (&*first.name, &first.value) {
                ("enabled", Scalar::Flag(flag)) => (*flag, rest),
                _ => return Err("Expected enabled flag".into()),
            }
        };
        let [label, value] = rest else {
            return Err("Expected label and value".into());
        };
        match (&*label.name, &label.value, &*value.name, &value.value) {
            ("label", Scalar::Text(label), "value", Scalar::Unsigned(score))
                if *score <= MAXIMUM =>
            {
                Ok(Self {
                    label,
                    score: *score,
                    enabled,
                })
            }
            _ => Err("Invalid label or value".into()),
        }
    }
}

fn button_order() -> [usize; 6] {
    if IS_BALLOT {
        [5, 4, 3, 2, 1, 0]
    } else {
        [0, 1, 2, 3, 4, 5]
    }
}

fn caption_kind() -> &'static str {
    if IS_BALLOT { "Ballot" } else { "Scorecard" }
}

fn text(id: &str, value: &str) -> String {
    let quoted = serde_json::to_string(value).expect("string serialization");
    format!(r#"{{"id":"{id}","text":{quoted}}}"#)
}

fn meter(score: u32) -> String {
    let mut commands = String::from(r#"{"op":"rect","bounds":[0,0,200,32],"color":[35,55,65]}"#);
    if score > 0 {
        let right = 200 * score / MAXIMUM;
        write!(
            commands,
            r#",{{"op":"rect","bounds":[0,0,{right},32],"color":[32,170,135]}}"#
        )
        .unwrap();
    }
    format!(r#"{{"id":"meter","commands":[{commands}]}}"#)
}

impl Guest for Widget {
    fn describe() -> Result<String, String> {
        let mut properties = format!(
            r#""label":{{"type":"string","maxBytes":256}},"value":{{"type":"u32","min":0,"max":{MAXIMUM}}}"#
        );
        let mut nodes = String::from(r#"{"type":"text","id":"title"}"#);
        let mut events = "";
        if IS_PROGRESS {
            nodes.push_str(r#",{"type":"surface","id":"meter","width":200,"height":32,"semantics":{"role":"progress","label":"label","value":"value"}}"#);
        } else {
            properties.push_str(r#","enabled":{"type":"bool"}"#);
            events = r#""change":"value""#;
            nodes.push_str(r#",{"type":"container","id":"choices","layout":{"direction":"row","gap":4},"children":["#);
            for (index, score) in button_order().into_iter().enumerate() {
                if index > 0 {
                    nodes.push(',');
                }
                let id = IDS[score];
                write!(
                    nodes,
                    r#"{{"type":"button","id":"{id}","event":"change","enabled":"enabled"}}"#
                )
                .unwrap();
            }
            nodes.push_str("]}");
        }
        Ok(format!(
            r#"{{"version":1,"properties":{{{properties}}},"events":{{{events}}},"root":{{"type":"container","id":"panel","layout":{{"direction":"column","gap":4}},"children":[{nodes}]}}}}"#
        ))
    }

    fn present(properties: Vec<Property>) -> Result<String, String> {
        let snapshot = Snapshot::read(&properties)?;
        let Snapshot { label, score, .. } = snapshot;
        let mut leaves = if IS_PROGRESS {
            text("title", &format!("{label} | {score} / {MAXIMUM}"))
        } else {
            text(
                "title",
                &format!("{} | {label} | {score} / 5", caption_kind()),
            )
        };
        if IS_PROGRESS {
            leaves.push(',');
            leaves.push_str(&meter(score));
        } else {
            for (choice, id) in IDS.iter().enumerate() {
                let state = if score as usize == choice {
                    "selected"
                } else {
                    "unselected"
                };
                let name = if choice == 0 {
                    format!("{label} Clear (0 of 5), {state}")
                } else {
                    format!("{label} {choice} of 5, {state}")
                };
                leaves.push(',');
                leaves.push_str(&text(id, &name));
            }
        }
        Ok(format!(r#"{{"version":1,"nodes":[{leaves}]}}"#))
    }

    fn activate(properties: Vec<Property>, source: String) -> Result<Option<Emission>, String> {
        let snapshot = Snapshot::read(&properties)?;
        if IS_PROGRESS || !snapshot.enabled {
            return Ok(None);
        }
        let score = IDS
            .iter()
            .position(|id| *id == source)
            .ok_or("Unknown button")?;
        Ok(Some(Emission {
            event: "change".into(),
            value: Scalar::Unsigned(score as u32),
        }))
    }
}
