//! Host-selected signed provider files and immutable pinned key; no guest authority.
use crate::{Prepared, SERVICE};
use anyhow::{Result, ensure};
use std::path::{Path, PathBuf};
use wasmtime::Engine;

pub struct SignedProvider {
    module: String,
    manifest: PathBuf,
    signature: PathBuf,
    public_key: [u8; 32],
}

/// Local paths only, with no URL, UNC/device path or alternate data stream.
pub fn local_path(path: &Path) -> Result<PathBuf> {
    let text = path.to_string_lossy();
    ensure!(
        !text.is_empty()
            && !text.chars().any(char::is_control)
            && !text.replace('\\', "/").starts_with("//")
            && !text.contains("://")
            && !text.bytes().enumerate().any(|(i, b)| {
                b == b':' && !(cfg!(windows) && i == 1 && text.as_bytes()[0].is_ascii_alphabetic())
            }),
        "requires a selected local file path"
    );
    Ok(std::path::absolute(path)?)
}

impl SignedProvider {
    pub fn new(module: &str, manifest: &Path, signature: &Path, key: &str) -> Result<Self> {
        ensure!(
            !module.is_empty()
                && module.len() <= 64
                && module
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)),
            "expected a logical module identifier of 1-64 ASCII letters, digits, dots, underscores or hyphens"
        );
        Ok(Self {
            module: module.into(),
            manifest: local_path(manifest)?,
            signature: local_path(signature)?,
            public_key: json_browser_local_package::public_key(key).map_err(anyhow::Error::msg)?,
        })
    }

    pub(super) fn prepare(&self, engine: &Engine) -> Result<Prepared> {
        let bytes = json_browser_local_package::verified_signed_bytes(
            &self.manifest,
            &self.module,
            SERVICE,
            &self.signature,
            &self.public_key,
        )
        .map_err(anyhow::Error::msg)?;
        Prepared::new(engine, &bytes, false)
    }

    /// Same authentication/WIT preflight as reload; never initializes or invokes a guest.
    pub fn check(&self, engine: &Engine) -> Result<()> {
        self.prepare(engine).map(|_| ())
    }
}
