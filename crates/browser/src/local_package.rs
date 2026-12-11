//! Browser-specific adapters over shared local package verification.
#[cfg(feature = "ex1")]
use json_browser_ex1_host::PreparedModule;
pub use json_browser_local_package::{public_key, verified_bytes, verified_signed_bytes};
#[cfg(feature = "ex1")]
use std::path::Path;

#[cfg(feature = "ex1")]
pub fn prepare(path: &Path, authorized_module: &str) -> Result<PreparedModule, String> {
    let bytes = verified_bytes(
        path,
        authorized_module,
        "json-browser:ex1/calculation@0.1.0",
    )?;
    prepare_calculation(bytes)
}

#[cfg(feature = "ex1")]
fn prepare_calculation(bytes: Vec<u8>) -> Result<PreparedModule, String> {
    PreparedModule::from_bytes(bytes).map_err(|error| {
        crate::ex1::diagnostic(
            format_args!("Package compatibility preflight: {error:#}"),
            2048,
        )
    })
}

#[cfg(feature = "ex1")]
pub fn prepare_signed(
    path: &Path,
    authorized_module: &str,
    signature: &Path,
    public_key: &[u8; 32],
) -> Result<PreparedModule, String> {
    let bytes = verified_signed_bytes(
        path,
        authorized_module,
        "json-browser:ex1/calculation@0.1.0",
        signature,
        public_key,
    )?;
    prepare_calculation(bytes)
}
