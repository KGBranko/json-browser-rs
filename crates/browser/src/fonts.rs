//! Resolve document-owned faces before the first shaping pass.
use crate::Source;
use parley::{FontContext, fontique::FontInfoOverride};
use std::{collections::BTreeMap, fs::File, io::Read, path::Path};

pub(super) type Files = BTreeMap<String, Vec<u8>>;
const FONT_BUDGET: u64 = 8 * 1024 * 1024;

fn font_url(document: &url::Url, relative: &str) -> Result<url::Url, String> {
    let mut url = document.clone();
    url.set_query(None);
    // The grammar provides literal file names. Encode each segment so '%' and
    // URL delimiters in a name cannot change the path or origin.
    url.path_segments_mut()
        .map_err(|_| "font document has no base directory")?
        .pop()
        .extend(relative.split('/'));
    Ok(url)
}

pub(super) async fn download(
    declarations: &BTreeMap<String, String>,
    document: &url::Url,
    client: &reqwest::Client,
    policy: &crate::development::Policy,
    superseded: impl Fn() -> bool,
) -> Result<Files, String> {
    let mut remaining = FONT_BUDGET as usize;
    let mut files = Files::new();
    for (name, relative) in declarations {
        if superseded() {
            return Err("document load superseded".into());
        }
        let url = font_url(document, relative)?;
        let bytes = crate::loader::fetch_bytes_with_policy(
            client,
            &url,
            crate::loader::REQUEST_TIMEOUT,
            remaining,
            crate::loader::Media::Font,
            policy,
        )
        .await
        .and_then(check_font)
        .map_err(|e| format!("fonts[{name:?}] ({relative}): {e}"))?;
        remaining -= bytes.len();
        files.insert(name.clone(), bytes);
    }
    Ok(files)
}

pub(super) fn context(
    fonts: &BTreeMap<String, String>,
    source: Option<&Source>,
    mut downloaded: Files,
) -> Result<FontContext, String> {
    let mut context = FontContext::new();
    if fonts.is_empty() {
        return Ok(context);
    }
    let directory = match source {
        Some(Source::File(document)) => Some(
            document
                .parent()
                .ok_or("fonts: missing document directory")?,
        ),
        Some(Source::Https(_) | Source::Loopback(_)) => None,
        None => return Err("fonts: packaged fonts require a source document".into()),
    };
    let mut remaining = FONT_BUDGET;
    for (name, relative) in fonts {
        let bytes = match directory {
            Some(dir) => read_font(dir, relative, remaining),
            None => downloaded
                .remove(name)
                .ok_or_else(|| "missing downloaded font".to_owned()),
        }
        .and_then(check_font)
        .map_err(|e| format!("fonts[{name:?}] ({relative}): {e}"))?;
        remaining = remaining
            .checked_sub(bytes.len() as u64)
            .ok_or("document fonts exceed the 8 MiB total limit")?;
        let info = FontInfoOverride {
            family_name: Some(name),
            ..Default::default()
        };
        if context
            .collection
            .register_fonts(bytes.into(), Some(info))
            .is_empty()
        {
            return Err(format!("fonts[{name:?}] ({relative}): unreadable font"));
        }
    }
    Ok(context)
}

pub(super) fn local_font_path(
    directory: &Path,
    relative: &str,
) -> Result<std::path::PathBuf, String> {
    let directory = directory.canonicalize().map_err(|e| e.to_string())?;
    let path = directory
        .join(relative)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !path.starts_with(directory) || !path.is_file() {
        return Err("expected a regular file inside the document directory".into());
    }
    Ok(path)
}

fn read_font(directory: &Path, relative: &str, remaining: u64) -> Result<Vec<u8>, String> {
    let file = File::open(local_font_path(directory, relative)?).map_err(|e| e.to_string())?;
    if file.metadata().map_err(|e| e.to_string())?.len() > remaining {
        return Err("document fonts exceed the 8 MiB total limit".into());
    }
    let mut bytes = Vec::new();
    file.take(remaining + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > remaining {
        return Err("document fonts exceed the 8 MiB total limit".into());
    }
    Ok(bytes)
}

fn check_font(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    if !bytes.starts_with(&[0, 1, 0, 0]) && !bytes.starts_with(b"OTTO") {
        return Err("expected a single TrueType or OpenType face".into());
    }
    Ok(bytes)
}
