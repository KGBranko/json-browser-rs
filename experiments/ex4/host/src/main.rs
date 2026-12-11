use anyhow::{Result, bail, ensure};
use json_browser_ex2_host::{proof, read_bounded, runtime};
use json_browser_ex4_host::{Appearance, prepare};
use std::{env, fs, path::Path};
use vello_cpu::{
    Pixmap, RenderContext, Resources,
    kurbo::{Affine, Rect},
};

fn main() {
    if let Err(error) = run() {
        let message: String = format!("{error:#}")
            .chars()
            .take(1024)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        eprintln!("EX4 error: {message}");
        std::process::exit(1);
    }
}
fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.first().and_then(|a| a.to_str()) {
        Some("encode") if args.len() == 3 => {
            let bytes = wit_component::ComponentEncoder::default()
                .module(&read_bounded(Path::new(&args[1]))?)?
                .validate(true)
                .encode()?;
            ensure!(
                bytes.len() <= json_browser_ex2_host::MAX_COMPONENT_BYTES,
                "encoded component exceeds limit"
            );
            fs::write(&args[2], bytes)?;
        }
        Some("prove") if args.len() == 2 => {
            let runtime = runtime()?;
            let bytes = read_bounded(Path::new(&args[1]))?;
            let component = wasmtime::component::Component::new(&runtime, &bytes)?;
            let ty = component.component_type();
            println!(
                "imports={:?} exports={:?}",
                ty.imports(&runtime).map(|(n, _)| n).collect::<Vec<_>>(),
                ty.exports(&runtime).map(|(n, _)| n).collect::<Vec<_>>()
            );
            let (prepared, drawing) = prepare(&runtime, &bytes)?;
            let description = prepared.describe()?;
            proof::run(&description)?;
            proof::events(&description, &prepared)?;
            for name in ["Complete task", "Reopen task"] {
                let mut context = RenderContext::new(200, 160);
                ensure!(
                    drawing.paint(
                        &mut context,
                        Rect::new(10.0, 10.0, 190.0, 150.0),
                        Affine::IDENTITY,
                        name,
                        Appearance {
                            enabled: true,
                            ..Default::default()
                        }
                    ),
                    "missing frame"
                );
                let mut pixels = Pixmap::new(200, 160);
                context.flush();
                context.render(&mut pixels, &mut Resources::new());
                let sum: u64 = pixels
                    .data()
                    .iter()
                    .map(|p| u64::from(p.r) + u64::from(p.g) + u64::from(p.b))
                    .sum();
                ensure!(sum > 0, "empty drawing");
                println!("frame={name:?} rgb_sum={sum}");
            }
            println!("PASS bounded display data and existing Vello CPU drawing");
        }
        _ => bail!("usage: ex4-host encode CORE COMPONENT | prove COMPONENT"),
    }
    Ok(())
}
