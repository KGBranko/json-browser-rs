//! Signed commands remain local to the excluded synchronous EX3 host.
use json_browser_ex3_host::{
    Session, read_bounded, runtime,
    signed_provider::{SignedProvider, local_path},
};
use std::{
    ffi::OsString,
    io::{self, BufRead, Write},
    path::Path,
};

pub(super) const USAGE: &str = "usage: ex3-host --check-signed-package ex3 MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX | signed-session CONSUMER.wasm MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX";

fn diagnostic(error: impl std::fmt::Display) -> String {
    let message: String = error
        .to_string()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if message.chars().count() <= 1024 {
        return message;
    }
    // Preserve the final cause as well as context when Wasm backtraces are long.
    let prefix: String = message.chars().take(512).collect();
    let suffix: String = message
        .chars()
        .rev()
        .take(507)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("{prefix} ... {suffix}")
}

pub fn run(args: &[OsString]) -> Option<i32> {
    let check = match args.first().and_then(|a| a.to_str()) {
        Some("--check-signed-package") => true,
        Some("signed-session") => false,
        _ => return None,
    };
    Some(match execute(args, check) {
        Ok(()) => 0,
        Err((status, message)) => {
            eprintln!("EX3 signed package: {}", diagnostic(message));
            status
        }
    })
}

fn execute(args: &[OsString], check: bool) -> Result<(), (i32, String)> {
    if args.len() != 6 || (check && args[1] != "ex3") {
        return Err((2, USAGE.into()));
    }
    let module = args[2]
        .to_str()
        .ok_or((2, "module identifier must be UTF-8".into()))?;
    let key = args[5]
        .to_str()
        .ok_or((2, "public key must be UTF-8 hexadecimal".into()))?;
    let selection = SignedProvider::new(module, Path::new(&args[3]), Path::new(&args[4]), key)
        .map_err(|e| (2, format!("{e:#}")))?;
    let consumer = if check {
        None
    } else {
        Some(local_path(Path::new(&args[1])).map_err(|e| (2, e.to_string()))?)
    };
    let result = (|| -> anyhow::Result<()> {
        let engine = runtime()?;
        if check {
            selection.check(&engine)?;
            println!("Package preflight passed. Provider execution requires separate validation.");
            return Ok(());
        }
        let mut session = Session::new(&engine, &read_bounded(&consumer.unwrap())?)?;
        session.reload_signed_provider(&selection)?;
        println!("READY signed provider; commands: reload | call TOTAL COMPLETED | quit");
        io::stdout().flush()?;
        for line in io::stdin().lock().lines() {
            let line = line?;
            let words: Vec<_> = line.split_whitespace().collect();
            match words.as_slice() {
                ["quit"] => break,
                ["reload"] => match session.reload_signed_provider(&selection) {
                    Ok(()) => println!("OK reload"),
                    Err(e) => println!("ERROR {}", diagnostic(format_args!("{e:#}"))),
                },
                ["call", total, completed] => {
                    match (total.parse::<u32>(), completed.parse::<u32>()) {
                        (Ok(total), Ok(completed)) => match session.call(total, completed) {
                            Ok(value) => println!("RESULT {value:?}"),
                            Err(e) => println!("ERROR {}", diagnostic(format_args!("{e:#}"))),
                        },
                        _ => println!("ERROR call requires two u32 values"),
                    }
                }
                _ => println!("ERROR expected: reload | call TOTAL COMPLETED | quit"),
            }
            io::stdout().flush()?;
        }
        Ok(())
    })();
    result.map_err(|e| (1, format!("{e:#}")))
}
