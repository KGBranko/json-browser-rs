use anyhow::{Result, ensure};
mod proof;
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|a| a == "prove") {
        return proof::run(&args[1..]);
    }
    ensure!(
        args.len() == 3 && args[0] == "encode",
        "usage: json-browser-component-pilot-host encode CORE.wasm COMPONENT.wasm"
    );
    let core = std::fs::read(&args[1])?;
    let component = wit_component::ComponentEncoder::default()
        .module(&core)?
        .validate(true)
        .encode()?;
    std::fs::write(&args[2], component)?;
    Ok(())
}
