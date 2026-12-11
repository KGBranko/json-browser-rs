use anyhow::{Result, ensure};
use json_browser_component_pilot_host::{Control, Prepared, read_bounded};
use json_browser_engine::{Engine, NodeId, PilotCandidate};
use json_browser_protocol::pilot::Input;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, ffi::OsString, path::Path};
fn inputs(module: &Prepared, key: &str) -> BTreeMap<String, Input> {
    module
        .descriptor
        .properties
        .keys()
        .map(|name| {
            (
                name.clone(),
                match name.as_str() {
                    "value" => Input::State { state: key.into() },
                    "enabled" => Input::Literal {
                        literal: json!(true),
                    },
                    _ => Input::Literal {
                        literal: json!("Probe"),
                    },
                },
            )
        })
        .collect()
}
fn candidate(e: &Engine, module: &Prepared, name: &str, key: &str) -> Result<PilotCandidate> {
    let bindings = inputs(module, key);
    let state = serde_json::from_value(json!({key:e.state(key).unwrap()}))?;
    let props = module.descriptor.snapshot(&bindings, &state)?;
    Ok(PilotCandidate {
        name: name.into(),
        parent: e.find("page").unwrap(),
        descriptor: module.descriptor.clone(),
        bindings,
        events: module
            .descriptor
            .events
            .keys()
            .map(|event| (event.clone(), key.into()))
            .collect(),
        presentation: module.present(&props, Control::default())?,
    })
}
fn refresh(e: &mut Engine, root: NodeId, module: &Prepared) -> Result<()> {
    let job = e.pilot_present(root)?;
    let presentation = module.present(&job.properties, Control::default())?;
    e.pilot_finish_present(&job.ticket, Ok(presentation))?;
    Ok(())
}
pub fn run(args: &[OsString]) -> Result<()> {
    ensure!(
        args.len() == 5,
        "prove RATING-A RATING-B PROGRESS PROGRESS100 FAULTS"
    );
    let modules = args
        .iter()
        .map(|path| {
            let bytes = read_bounded(Path::new(path))?;
            Prepared::new(&bytes, format!("{:x}", Sha256::digest(&bytes)))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut e = Engine::new(json_browser_protocol::parse(
        r#"{"version":1,"title":"proof","state":{"a":2,"b":1,"percent":37,"note":"kept"},"root":{"type":"container","id":"page","children":[{"type":"input","id":"note","value":{"state":"note"}}]}}"#,
        "proof",
    )?)?;
    let a = e.pilot_mount(candidate(&e, &modules[0], "a", "a")?)?;
    let b = e.pilot_mount(candidate(&e, &modules[0], "b", "b")?)?;
    let p = e.pilot_mount(candidate(&e, &modules[2], "p", "a")?)?;
    let hundred = e.pilot_mount(candidate(&e, &modules[3], "hundred", "percent")?)?;
    let ids: Vec<_> = e.nodes().map(|(id, _)| id).collect();
    e.write_state("note", json!("preserved edit"))?;
    ensure!(
        e.pilot_dirty().is_empty(),
        "unrelated write invoked components"
    );
    e.write_state("a", json!(2))?;
    ensure!(e.pilot_dirty().is_empty(), "equal write invoked components");
    e.click(e.find("pilot/a/choose-3").unwrap())?;
    let job = e.pilot_take_event().unwrap();
    let emission = modules[0].activate(
        &job.properties,
        job.source.as_ref().unwrap(),
        Control::default(),
    )?;
    e.pilot_finish_event(&job.ticket, Ok(emission))?;
    refresh(&mut e, a, &modules[0])?;
    refresh(&mut e, p, &modules[2])?;
    ensure!(
        e.state("a") == Some(&json!(3))
            && e.state("b") == Some(&json!(1))
            && e.pilot_mounts()[&b].ready,
        "independent bindings"
    );
    ensure!(
        ids == e.nodes().map(|(id, _)| id).collect::<Vec<_>>(),
        "property update replaced IDs"
    );
    let fixed = e.pilot_mounts()[&b].ids.clone();
    let note = e.find("note");
    let mut invalid = candidate(&e, &modules[1], "a", "a")?;
    invalid.events.insert("bad".into(), "a".into());
    ensure!(
        e.pilot_mount(invalid).is_err() && e.node(a).is_some(),
        "invalid replacement did not preserve live mount"
    );
    let replaced = e.pilot_mount(candidate(&e, &modules[1], "a", "a")?)?;
    ensure!(
        replaced != a
            && e.pilot_mounts()[&b].ids == fixed
            && e.find("note") == note
            && e.state("note") == Some(&json!("preserved edit")),
        "targeted replacement changed unrelated data"
    );
    let surface = e.find("pilot/hundred/bar").unwrap();
    let before = e.pilot_surface(surface).unwrap().commands;
    e.write_state("percent", json!(63))?;
    refresh(&mut e, hundred, &modules[3])?;
    ensure!(
        before != e.pilot_surface(surface).unwrap().commands,
        "numeric geometry was static"
    );
    for n in [0, 100] {
        e.write_state("percent", json!(n))?;
        refresh(&mut e, hundred, &modules[3])?;
    }
    let pending = e.pilot_present(replaced)?;
    e.remove_subtree(replaced)?;
    let remount = e.pilot_mount(candidate(&e, &modules[0], "a", "a")?)?;
    ensure!(
        remount != replaced
            && e.pilot_finish_present(&pending.ticket, Err("late".into()))
                .is_err(),
        "stale remount completion accepted"
    );
    ensure!(
        Prepared::new(b"invalid", String::new()).is_err(),
        "invalid component accepted"
    );
    for label in ["trap", "loop", "oversized", "malformed"] {
        let properties = BTreeMap::from([
            ("enabled".into(), json!(true)),
            ("label".into(), json!(label)),
            ("value".into(), json!(2)),
        ]);
        ensure!(
            modules[4].present(&properties, Control::default()).is_err(),
            "fault {label} accepted"
        );
        let mut recovered = properties;
        recovered.insert("label".into(), json!("Recovered"));
        modules[4].present(&recovered, Control::default())?;
    }
    for (index, module) in modules.iter().enumerate() {
        println!(
            "guest={index} sha256={} properties={}",
            module.sha256,
            module.descriptor.properties.len()
        );
    }
    println!(
        "PASS actual typed guests, independent bindings, generated geometry, stable IDs, targeted A/B rejection/replacement and cleanup"
    );
    Ok(())
}
