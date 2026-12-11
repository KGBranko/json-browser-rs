use anyhow::{Result, bail, ensure};
use json_browser_ex2_host::{MAX_COMPONENT_BYTES, Prepared, proof, read_bounded, runtime};
use std::{env, fs, path::Path};

fn main() {
    if let Err(error) = cli() {
        // Guest strings and diagnostic chains may be large. Keep CLI feedback
        // bounded and single-line; no UI thread or user document is involved.
        let message: String = format!("{error:#}")
            .chars()
            .take(1024)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        eprintln!("EX2 error: {message}");
        std::process::exit(1);
    }
}

fn cli() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.first().and_then(|s| s.to_str()) {
        Some("encode") if args.len() == 3 => {
            let core = read_bounded(Path::new(&args[1]))?;
            let bytes = wit_component::ComponentEncoder::default()
                .module(&core)?
                .validate(true)
                .encode()?;
            ensure!(
                bytes.len() <= MAX_COMPONENT_BYTES,
                "encoded component exceeds byte limit"
            );
            fs::write(&args[2], bytes)?;
        }
        Some("prove") if args.len() == 2 => {
            let runtime = runtime()?;
            let bytes = read_bounded(Path::new(&args[1]))?;
            let prepared = Prepared::new(&runtime, &bytes)?;
            println!(
                "imports=0 contract=json-browser:ex2/composition@0.2.0 describe:() -> string request-completion:(bool) -> bool bytes={}",
                bytes.len()
            );
            let description = prepared.describe()?;
            proof::run(&description)?;
            proof::events(&description, &prepared)?;
            // Repeated fresh stores must produce usable compositions too.
            for _ in 0..3 {
                prepared.describe()?;
            }
            println!("PASS repeated descriptions in fresh stores");
        }
        _ => bail!("usage: ex2-host encode CORE.wasm COMPONENT.wasm | prove COMPONENT.wasm"),
    }
    Ok(())
}
