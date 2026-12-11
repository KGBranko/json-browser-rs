//! Bounded local packages. Manifest metadata never supplies host authority.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read, path::Path};

const MAX_MANIFEST_BYTES: usize = 16 * 1024;
const MAX_COMPONENT_BYTES: usize = 8 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema_version: u32,
    module: String,
    version: String,
    required_interface: String,
    component: String,
    component_sha256: String,
}

/// A launch-selected key, never obtained from package metadata or reread on reload.
pub fn public_key(text: &str) -> Result<[u8; 32], String> {
    if text.len() != 64
        || !text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err("Ed25519 public key must be 64 lowercase hexadecimal digits".into());
    }
    let digit = |byte: u8| {
        if byte <= b'9' {
            byte - b'0'
        } else {
            byte - b'a' + 10
        }
    };
    let bytes = text.as_bytes();
    Ok(std::array::from_fn(|i| {
        (digit(bytes[2 * i]) << 4) | digit(bytes[2 * i + 1])
    }))
}

/// Authenticate and parse one manifest buffer, then return its exact digest-checked bytes.
/// Interface-specific preparation must compile this buffer before executing guest code.
pub fn verified_signed_bytes(
    path: &Path,
    authorized_module: &str,
    required_interface: &str,
    signature: &Path,
    public_key: &[u8; 32],
) -> Result<Vec<u8>, String> {
    let manifest = read_manifest(path)?;
    let mut signature_bytes = Vec::new();
    File::open(signature)
        .and_then(|file| file.take(65).read_to_end(&mut signature_bytes))
        .map_err(|error| format!("Package signature read failed: {error}"))?;
    if signature_bytes.len() != 64 {
        return Err("Package signature must be exactly 64 raw Ed25519 bytes".into());
    }
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, public_key)
        .verify(&manifest, &signature_bytes)
        .map_err(|_| {
            "Package signature verification failed for the selected public key".to_string()
        })?;
    // Parse this same authenticated buffer; never reopen the manifest after verification.
    verified_component(path, authorized_module, required_interface, &manifest)
}

/// Returns the exact bounded owned bytes verified against the manifest.
/// The caller performs its interface-specific preflight on this same buffer.
pub fn verified_bytes(
    path: &Path,
    authorized_module: &str,
    required_interface: &str,
) -> Result<Vec<u8>, String> {
    let manifest = read_manifest(path)?;
    verified_component(path, authorized_module, required_interface, &manifest)
}

fn read_manifest(path: &Path) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| {
            file.take((MAX_MANIFEST_BYTES + 1) as u64)
                .read_to_end(&mut bytes)
        })
        .map_err(|error| format!("Package manifest read failed: {error}"))?;
    if bytes.len() > MAX_MANIFEST_BYTES {
        return Err(format!(
            "Package manifest exceeds {MAX_MANIFEST_BYTES}-byte limit"
        ));
    }
    Ok(bytes)
}

fn verified_component(
    path: &Path,
    authorized_module: &str,
    required_interface: &str,
    manifest_bytes: &[u8],
) -> Result<Vec<u8>, String> {
    let manifest: Manifest = serde_json::from_slice(manifest_bytes)
        .map_err(|error| format!("Invalid package manifest: {error}"))?;
    if manifest.schema_version != 1 {
        return Err("Unsupported package schema_version; expected 1".into());
    }
    if manifest.module != authorized_module {
        return Err("Package module does not match the local authorization".into());
    }
    // This first format accepts only release versions: three decimal components.
    let parts: Vec<_> = manifest.version.split('.').collect();
    if parts.len() != 3
        || parts.iter().any(|part| {
            part.is_empty()
                || (part.len() > 1 && part.starts_with('0'))
                || !part.bytes().all(|byte| byte.is_ascii_digit())
                || part.parse::<u64>().is_err()
        })
    {
        return Err("Invalid package version; expected MAJOR.MINOR.PATCH release version".into());
    }
    if manifest.required_interface != required_interface {
        return Err(format!(
            "Incompatible package interface; expected {required_interface}"
        ));
    }
    // A portable sibling filename only: no traversal, absolute/UNC paths, URL or ADS.
    let name = &manifest.component;
    if name.is_empty()
        || name.starts_with('.')
        || !name.ends_with(".wasm")
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    {
        return Err("Package component must be a sibling .wasm filename (letters, digits, dot, underscore, hyphen)".into());
    }
    if manifest.component_sha256.len() != 64
        || !manifest
            .component_sha256
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err("Package component_sha256 must be 64 lowercase hexadecimal digits".into());
    }
    let component_path = path
        .parent()
        .ok_or("Package manifest requires a parent directory")?
        .join(name);
    let mut bytes = Vec::new();
    File::open(&component_path)
        .and_then(|file| {
            file.take((MAX_COMPONENT_BYTES + 1) as u64)
                .read_to_end(&mut bytes)
        })
        .map_err(|error| format!("Package component read failed: {error}"))?;
    if bytes.len() > MAX_COMPONENT_BYTES {
        return Err(format!(
            "Package component exceeds {MAX_COMPONENT_BYTES}-byte limit"
        ));
    }
    if !bytes.starts_with(b"\0asm\x0d\0\x01\0") {
        return Err("Package requires ordinary binary component Wasm bytes".into());
    }
    if format!("{:x}", Sha256::digest(&bytes)) != manifest.component_sha256 {
        return Err("Package component SHA256 mismatch; component bytes have changed".into());
    }
    Ok(bytes)
}
