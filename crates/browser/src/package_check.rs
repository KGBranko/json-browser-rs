//! Headless local package preflight, dispatched before any browser services start.
use std::ffi::OsString;

const USAGE: &str = "usage: json-browser --check-package ex1|ex2|ex4 MODULE_ID MANIFEST.json";
const SIGNED_USAGE: &str = "usage: json-browser --check-signed-package ex1|ex2|ex4 MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX";

/// None leaves ordinary browser arguments untouched. Checker exits: 0 pass, 1
/// package rejection, 2 invalid command or unavailable build feature.
pub fn run(args: &[OsString]) -> Option<i32> {
    let result = check(args)?;
    Some(match result {
        Ok(()) => {
            println!(
                "Package preflight passed. Application bindings and behavior require separate validation."
            );
            0
        }
        Err((status, message)) => {
            eprintln!("Package check: {message}");
            status
        }
    })
}

fn check(args: &[OsString]) -> Option<Result<(), (i32, String)>> {
    let signed = args
        .first()
        .is_some_and(|arg| arg == "--check-signed-package");
    if !signed && args.first().is_none_or(|arg| arg != "--check-package") {
        return None;
    }
    Some((|| {
        let usage = if signed { SIGNED_USAGE } else { USAGE };
        if args.len() != if signed { 6 } else { 4 } {
            return Err((2, usage.into()));
        }
        let mode = args[1].to_str().unwrap_or("");
        let enabled = match mode {
            "ex1" => cfg!(feature = "ex1"),
            "ex2" => cfg!(feature = "ex2"),
            "ex4" => cfg!(feature = "ex4"),
            _ => return Err((2, usage.into())),
        };
        if !enabled {
            return Err((
                2,
                format!("{mode} is unavailable; rebuild with --features {mode}"),
            ));
        }
        let module = args[2]
            .to_str()
            .ok_or_else(|| (2, "module identifier must be UTF-8".into()))?;
        json_browser_protocol::validate_calculation_module_id(module)
            .map_err(|error| (2, error.to_string()))?;
        let source =
            crate::Source::from_argument(&args[3]).map_err(|error| (2, error.to_string()))?;
        let crate::Source::File(path) = source else {
            return Err((
                2,
                "checker requires a selected local package manifest".into(),
            ));
        };
        #[cfg(any(feature = "ex1", feature = "ex2"))]
        if signed {
            let source =
                crate::Source::from_argument(&args[4]).map_err(|error| (2, error.to_string()))?;
            let crate::Source::File(signature) = source else {
                return Err((
                    2,
                    "checker requires a selected local package signature".into(),
                ));
            };
            let key = args[5]
                .to_str()
                .ok_or_else(|| (2, "public key must be UTF-8 hexadecimal".into()))?;
            let key = crate::local_package::public_key(key).map_err(|error| (2, error))?;
            let result = match mode {
                #[cfg(feature = "ex1")]
                "ex1" => crate::local_package::prepare_signed(&path, module, &signature, &key)
                    .map(|_| ()),
                #[cfg(feature = "ex2")]
                "ex2" | "ex4" => (|| {
                    let bytes = crate::local_package::verified_signed_bytes(
                        &path,
                        module,
                        if mode == "ex4" {
                            "json-browser:ex4/drawing@0.1.0"
                        } else {
                            "json-browser:ex2/composition@0.2.0"
                        },
                        &signature,
                        &key,
                    )?;
                    #[cfg(feature = "ex4")]
                    let custom_drawing = mode == "ex4";
                    crate::ex2::Module::prepare(
                        bytes,
                        #[cfg(feature = "ex4")]
                        custom_drawing,
                    )
                    .map(|_| ())
                })(),
                _ => Err("unsupported signed package interface".into()),
            };
            return result.map_err(|message| (1, diagnostic(&message)));
        }
        validate(mode, module, &path).map_err(|message| (1, diagnostic(&message)))
    })())
}

fn diagnostic(message: &str) -> String {
    message
        .chars()
        .take(2048)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

fn validate(mode: &str, module: &str, path: &std::path::Path) -> Result<(), String> {
    // Keep feature selection local: EX2/EX4-only builds do not pull in EX1.
    match mode {
        #[cfg(feature = "ex1")]
        "ex1" => crate::local_package::prepare(path, module).map(|_| ()),
        #[cfg(feature = "ex2")]
        "ex2" | "ex4" => {
            let interface = if mode == "ex4" {
                "json-browser:ex4/drawing@0.1.0"
            } else {
                "json-browser:ex2/composition@0.2.0"
            };
            let bytes = crate::local_package::verified_bytes(path, module, interface)?;
            #[cfg(feature = "ex4")]
            let custom_drawing = mode == "ex4";
            crate::ex2::Module::prepare(
                bytes,
                #[cfg(feature = "ex4")]
                custom_drawing,
            )
            .map(|_| ())
        }
        _ => {
            let _ = (module, path);
            Err("unsupported package interface".into())
        }
    }
}

#[cfg(test)]
#[path = "package_check_tests.rs"]
mod tests;
