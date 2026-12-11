use crate::source::Source;
use json_browser_protocol::ExternalTarget;
use std::{error::Error, ffi::OsString, fs, io::Read, path::Path};

#[derive(Default)]
pub(super) struct Launcher {
    pub events: Option<crate::tabs::Events>,
    pub pending: bool,
}

pub(super) struct Outcome {
    pub generation: u64,
    pub target: String,
    pub error: Option<String>,
}

impl Launcher {
    pub fn start(
        &mut self,
        source: Option<Source>,
        target: &str,
        generation: u64,
    ) -> Result<(), Box<dyn Error>> {
        if self.pending {
            return Err("another external link is still opening".into());
        }
        let events = self.events.clone().ok_or("system launcher unavailable")?;
        let target = target.to_owned();
        std::thread::Builder::new()
            .name("external-link".into())
            .spawn(move || {
                let error = open(source.as_ref(), &target).err().map(|e| e.to_string());
                events.send(crate::AppEvent::External(Outcome {
                    generation,
                    target,
                    error,
                }));
            })?;
        self.pending = true;
        Ok(())
    }
}

fn open(source: Option<&Source>, target: &str) -> Result<(), Box<dyn Error>> {
    let destination = resolve(source, target)?;
    open::that_detached(&destination)?;
    Ok(())
}

pub(super) fn resolve(source: Option<&Source>, target: &str) -> Result<OsString, Box<dyn Error>> {
    let relative = match ExternalTarget::parse(target)? {
        ExternalTarget::Web(url) => return Ok(url.as_str().into()),
        ExternalTarget::Mail(address) => return Ok(address.into()),
        ExternalTarget::Resource(relative) => relative,
    };
    match source {
        Some(Source::Https(base) | Source::Loopback(base)) => {
            Ok(base.join(relative)?.as_str().into())
        }
        Some(Source::File(document)) => {
            let directory =
                dunce::canonicalize(document.parent().ok_or("document has no directory")?)?;
            let file = dunce::canonicalize(directory.join(relative))?;
            let extension = Path::new(relative).extension().unwrap_or_default();
            if !file.starts_with(&directory)
                || file
                    .extension()
                    .is_none_or(|actual| !actual.eq_ignore_ascii_case(extension))
                || !file.is_file()
            {
                return Err("expected a PDF or calendar file inside the document directory".into());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if file.metadata()?.permissions().mode() & 0o111 != 0 {
                    return Err("resource has executable permissions".into());
                }
            }
            let mut prefix = Vec::new();
            fs::File::open(&file)?.take(20).read_to_end(&mut prefix)?;
            let valid = if extension.eq_ignore_ascii_case("pdf") {
                prefix.starts_with(b"%PDF-")
            } else {
                let data = prefix.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&prefix);
                data.get(..15)
                    .is_some_and(|s| s.eq_ignore_ascii_case(b"BEGIN:VCALENDAR"))
                    && matches!(data.get(15), Some(b'\r' | b'\n'))
            };
            if !valid {
                return Err("file contents do not match the PDF or calendar type".into());
            }
            Ok(file.into_os_string())
        }
        None => Err("relative external files require a document source".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reload_tests::DocumentFile;

    #[test]
    fn document_source_controls_relative_file_handoff() {
        let remote = Source::https("https://example.org/events/page.json").unwrap();
        let relative = "files/Annual meeting.ics";
        assert_eq!(
            resolve(Some(&remote), relative).unwrap(),
            "https://example.org/events/files/Annual%20meeting.ics"
        );
        assert!(resolve(None, relative).is_err());
        let doc = DocumentFile::new(&serde_json::json!({}));
        let source = Source::File(doc.0.clone());
        for (extension, content) in [
            ("pdf", "%PDF-1.7\n"),
            ("ics", "\u{feff}BEGIN:VCALENDAR\r\n"),
        ] {
            let resource = DocumentFile(doc.0.with_extension(extension));
            let name = resource.0.file_name().unwrap().to_str().unwrap();
            assert!(resolve(Some(&source), name).is_err());
            resource.write(content);
            assert_eq!(
                resolve(Some(&source), name).unwrap(),
                dunce::canonicalize(&resource.0).unwrap().as_os_str()
            );
            resource.write("document with an incorrect extension");
            assert!(resolve(Some(&source), name).is_err());
        }
    }
}
