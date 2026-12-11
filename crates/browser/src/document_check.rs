//! Local grammar validation before any engine, browser service or guest startup.
use std::ffi::OsString;
mod assets;

const USAGE: &str = "usage: json-browser --validate [--assets] FILE.json (local file only)";

/// None preserves ordinary browser/package arguments. Exit 0 accepts grammar,
/// 1 rejects document content/read failures, and 2 rejects command/source misuse.
pub fn run(args: &[OsString]) -> Option<i32> {
    if args.first().is_none_or(|arg| arg != "--validate") {
        return None;
    }
    let result = (|| {
        let (file, check_assets) = match &args[1..] {
            [file] => (file, false),
            [flag, file] if flag == "--assets" => (file, true),
            _ => return Err((2, USAGE.to_owned())),
        };
        if file.to_str().is_some_and(|s| s.starts_with("--")) {
            return Err((2, USAGE.to_owned()));
        }
        let source =
            crate::Source::from_argument(file).map_err(|error| (2, format!("{error}\n{USAGE}")))?;
        let crate::Source::File(path) = source else {
            return Err((2, USAGE.to_owned()));
        };
        let text =
            std::fs::read_to_string(&path).map_err(|e| (1, format!("{}: {e}", path.display())))?;
        let document = json_browser_protocol::parse(&text, &path.display().to_string())
            .map_err(|e| (1, e.to_string()))?;
        if check_assets {
            let page = serde_json::from_str(&text).map_err(|e| (1, e.to_string()))?;
            let errors = assets::check(&page, &path);
            if !errors.is_empty() {
                return Err((1, errors.join("\n")));
            }
        }
        Ok((path, document.section_link_warnings, check_assets))
    })();
    Some(match result {
        Ok((path, warnings, check_assets)) => {
            println!("Valid document: {}", path.display());
            for warning in warnings {
                println!("Warning: {warning}");
            }
            if check_assets {
                println!("Local asset paths checked.");
            } else {
                println!(
                    "Grammar only; host authorization, resources and runtime behavior require separate checks."
                );
            }
            0
        }
        Err((status, message)) => {
            eprintln!("Document validation: {message}");
            status
        }
    })
}
