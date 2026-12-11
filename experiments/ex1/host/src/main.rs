#![deny(unsafe_code)]
use anyhow::{Context, Result, bail, ensure};
use json_browser_ex1_host::{
    MAX_COMPONENT_BYTES, engine, execute, prepare, prepare_component, read_bounded, read_component,
};
use std::{
    env, fs,
    path::Path,
    time::{Duration, Instant},
};
use wasmtime::component::{Component, types::ComponentItem};

fn main() {
    if let Err(error) = cli() {
        // Keep the root cause visible without printing guest backtraces or
        // unbounded module names. chars() truncates safely at UTF-8 boundaries.
        let diagnostic = error
            .chain()
            .rev()
            .map(|cause| {
                cause
                    .to_string()
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect::<Vec<_>>()
            .join(": ");
        let diagnostic: String = diagnostic.chars().take(2048).collect();
        eprintln!("EX1 error: {diagnostic}");
        std::process::exit(1);
    }
}

fn cli() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.first().and_then(|arg| arg.to_str()) {
        Some("encode") if args.len() == 3 => {
            let core = read_bounded(Path::new(&args[1]))?;
            let component = wit_component::ComponentEncoder::default()
                .module(&core)
                .context("read core module and embedded WIT")?
                .validate(true)
                .encode()
                .context("encode component without adapters")?;
            ensure!(
                component.len() <= MAX_COMPONENT_BYTES,
                "encoded component exceeds size limit"
            );
            fs::write(&args[2], &component).context("write component")?;
            println!("encoded_bytes={}", component.len());
        }
        Some("inspect") if args.len() == 2 => {
            let engine = engine()?;
            let bytes = read_component(Path::new(&args[1]))?;
            let component = Component::new(&engine, &bytes)
                .map_err(anyhow::Error::from)
                .context("validate and compile component")?;
            let ty = component.component_type();
            println!("component_bytes={}", bytes.len());
            println!("imports={}", ty.imports(&engine).len());
            for (name, _) in ty.imports(&engine) {
                println!("import {name:?}");
            }
            for (name, item) in ty.exports(&engine) {
                println!("export {name:?}");
                if let ComponentItem::ComponentInstance(interface) = item.ty {
                    for (member, _) in interface.exports(&engine) {
                        println!("  member {member:?}");
                    }
                }
            }
            prepare_component(&engine, &component)?;
            println!("contract=task-summary@0.1.0 (validated without instantiation)");
        }
        Some("run") if (4..=5).contains(&args.len()) => {
            let total = parse_u32(&args[2], "total")?;
            let completed = parse_u32(&args[3], "completed")?;
            let repetitions = args
                .get(4)
                .map(|arg| parse_u32(arg, "repetitions"))
                .transpose()?
                .unwrap_or(1);
            ensure!(
                (1..=1000).contains(&repetitions),
                "repetitions must be 1..=1000"
            );
            let bytes = read_component(Path::new(&args[1]))?;
            let started = Instant::now();
            let engine = engine()?;
            let pre = prepare(&engine, &bytes)?;
            let compile = started.elapsed();
            let first = execute(&pre, total, completed)?;
            println!("result={:?}", first.value);
            let mut repeated = Duration::ZERO;
            for _ in 1..repetitions {
                let result = execute(&pre, total, completed)?;
                ensure!(
                    result.value == first.value,
                    "repeated call changed its result"
                );
                repeated += result.duration;
            }
            println!(
                "component_bytes={} compile_ms={:.3} first_fresh_store_ms={:.3} fuel_used={} calls={repetitions}",
                bytes.len(),
                compile.as_secs_f64() * 1000.0,
                first.duration.as_secs_f64() * 1000.0,
                first.fuel_used,
            );
            if repetitions > 1 {
                println!(
                    "repeated_fresh_store_mean_ms={:.3}",
                    repeated.as_secs_f64() * 1000.0 / f64::from(repetitions - 1)
                );
            }
        }
        _ => bail!(
            "usage: ex1-host encode CORE.wasm COMPONENT.wasm | inspect COMPONENT.wasm | run COMPONENT.wasm TOTAL COMPLETED [REPETITIONS]"
        ),
    }
    Ok(())
}

fn parse_u32(value: &std::ffi::OsStr, name: &str) -> Result<u32> {
    value
        .to_str()
        .context("argument is not UTF-8")?
        .parse()
        .with_context(|| format!("{name} must be a u32"))
}
