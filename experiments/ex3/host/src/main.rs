use anyhow::{Context, Result, bail, ensure};
use json_browser_ex3_host::{CLIENT, MAX_COMPONENT_BYTES, SERVICE, Session, read_bounded, runtime};
use std::{env, fs, path::Path};

mod signed_cli;

fn main() {
    if let Err(error) = cli() {
        let message: String = format!("{error:#}")
            .chars()
            .take(1024)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        eprintln!("EX3 error: {message}");
        std::process::exit(1);
    }
}

fn cli() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if let Some(status) = signed_cli::run(&args) {
        std::process::exit(status);
    }
    match args.first().and_then(|a| a.to_str()) {
        Some("inspect") if args.len() == 2 => {
            let engine = runtime()?;
            let component =
                wasmtime::component::Component::new(&engine, read_bounded(Path::new(&args[1]))?)?;
            let ty = component.component_type();
            println!(
                "imports={:?} exports={:?}",
                ty.imports(&engine)
                    .map(|(name, _)| name)
                    .collect::<Vec<_>>(),
                ty.exports(&engine)
                    .map(|(name, _)| name)
                    .collect::<Vec<_>>()
            );
        }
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
        Some("prove") if args.len() == 4 => {
            let engine = runtime()?;
            let consumer = read_bounded(Path::new(&args[1]))?;
            let mut session = Session::new(&engine, &consumer)?;
            ensure!(session.call(3, 1).is_err(), "missing provider must reject");
            println!("consumer imports only {SERVICE}; exports {CLIENT}");
            for (path, expected) in [
                (&args[2], "Consumer: 2 remaining (provider A)"),
                (&args[3], "Consumer: 1/3 completed; 2 left (provider B)"),
            ] {
                session.reload_provider(&read_bounded(Path::new(path))?)?;
                let value = session
                    .call(3, 1)?
                    .map_err(|()| anyhow::anyhow!("unexpected typed error"))?;
                ensure!(value == expected, "unexpected delegated output: {value}");
                println!("reload={value:?}");
                ensure!(
                    session.call(1, 2)? == Err(()),
                    "typed invalid-count error must propagate"
                );
                ensure!(
                    session.reload_provider(b"bad replacement").is_err(),
                    "bad reload accepted"
                );
                ensure!(
                    session.call(3, 1)? == Ok(value),
                    "failed preflight lost provider"
                );
            }
            println!(
                "PASS provider A/B reload, typed errors, explicit authority and failed-preflight preservation"
            );
        }
        Some("recover") if args.len() == 5 => {
            let engine = runtime()?;
            let mut session = Session::new(&engine, &read_bounded(Path::new(&args[1]))?)?;
            session.reload_provider(&read_bounded(Path::new(&args[3]))?)?;
            let error = session.call(3, 1).expect_err("fault provider must fail");
            let expected = args[4].to_str().context("expected failure must be UTF-8")?;
            ensure!(
                format!("{error:#}").contains(expected),
                "unexpected failure: {error:#}"
            );
            session.reload_provider(&read_bounded(Path::new(&args[2]))?)?;
            ensure!(
                session.call(3, 1)? == Ok("Consumer: 2 remaining (provider A)".into()),
                "recovery failed"
            );
            println!("PASS delegated {expected} failure and fresh-store recovery");
        }
        Some("consumer-fault") if args.len() == 4 => {
            let engine = runtime()?;
            let mut session = Session::new(&engine, &read_bounded(Path::new(&args[1]))?)?;
            session.reload_provider(&read_bounded(Path::new(&args[2]))?)?;
            let error = session.call(3, 0).expect_err("fault consumer must fail");
            let expected = args[3].to_str().context("expected failure must be UTF-8")?;
            ensure!(
                format!("{error:#}").contains(expected),
                "unexpected failure: {error:#}"
            );
            ensure!(
                session.call(3, 1)? == Ok("Consumer: 2 remaining (provider A)".into()),
                "consumer recovery failed"
            );
            println!("PASS consumer {expected} failure and recovery on the same session");
        }
        Some("call") if args.len() == 3 => {
            let engine = runtime()?;
            let mut session = Session::new(&engine, &read_bounded(Path::new(&args[1]))?)?;
            session.reload_provider(&read_bounded(Path::new(&args[2]))?)?;
            println!("{:?}", session.call(3, 1).context("consumer invocation")?);
        }
        _ => bail!(
            "usage: ex3-host inspect COMPONENT | encode CORE COMPONENT | prove CONSUMER PROVIDER_A PROVIDER_B | call CONSUMER PROVIDER | recover CONSUMER GOOD_PROVIDER BAD_PROVIDER EXPECTED_ERROR | consumer-fault CONSUMER PROVIDER EXPECTED_ERROR\n{}",
            signed_cli::USAGE
        ),
    }
    Ok(())
}
