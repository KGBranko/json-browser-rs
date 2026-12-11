use super::*;
use crate::{
    signed_provider::{SignedProvider, local_path},
    tests::fixture,
};
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

fn signer(seed: u8) -> Ed25519KeyPair {
    Ed25519KeyPair::from_seed_unchecked(&[seed; 32]).unwrap() // Disposable test keys only.
}
fn public_key() -> String {
    signer(9)
        .public_key()
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
struct Package {
    directory: PathBuf,
    manifest: PathBuf,
    signature: PathBuf,
    component: PathBuf,
}
impl Package {
    fn new() -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "json-browser-ex13-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory)?;
        Ok(Self {
            manifest: directory.join("manifest.json"),
            signature: directory.join("signature.bin"),
            component: directory.join("provider.wasm"),
            directory,
        })
    }
    fn write(&self, bytes: &[u8], version: &str) -> Result<()> {
        fs::write(&self.component, bytes)?;
        fs::write(
            &self.manifest,
            json!({
                "schema_version":1, "module":"task-service", "version":version,
                "required_interface": SERVICE, "component":"provider.wasm",
                "component_sha256":format!("{:x}", Sha256::digest(bytes))
            })
            .to_string(),
        )?;
        self.sign(9)
    }
    fn sign(&self, seed: u8) -> Result<()> {
        fs::write(
            &self.signature,
            signer(seed).sign(&fs::read(&self.manifest)?).as_ref(),
        )?;
        Ok(())
    }
    fn selection(&self) -> Result<SignedProvider> {
        SignedProvider::new(
            "task-service",
            &self.manifest,
            &self.signature,
            &public_key(),
        )
    }
}
impl Drop for Package {
    fn drop(&mut self) {
        for path in [&self.manifest, &self.signature, &self.component] {
            let _ = fs::remove_file(path);
        }
        let _ = fs::remove_dir(&self.directory);
    }
}

#[test]
fn signed_selection_requires_local_paths_valid_module_and_host_key() -> Result<()> {
    let package = Package::new()?;
    let key = public_key();
    for (module, manifest, signature, public_key) in [
        (
            "",
            package.manifest.as_path(),
            package.signature.as_path(),
            key.as_str(),
        ),
        (
            "../module",
            package.manifest.as_path(),
            package.signature.as_path(),
            key.as_str(),
        ),
        (
            "task-service",
            Path::new("https://example.com/manifest.json"),
            package.signature.as_path(),
            key.as_str(),
        ),
        (
            "task-service",
            package.manifest.as_path(),
            Path::new("//server/signature"),
            key.as_str(),
        ),
        (
            "task-service",
            package.manifest.as_path(),
            package.signature.as_path(),
            "bad-key",
        ),
    ] {
        assert!(SignedProvider::new(module, manifest, signature, public_key).is_err());
    }
    for path in [
        "",
        "\\\\server\\file",
        "/\\server/file",
        "\\/server/file",
        "\\\\?\\C:\\file",
        "file:stream",
        "file\nname",
        "http://example.com/file",
    ] {
        assert!(local_path(Path::new(path)).is_err(), "{path}");
    }
    assert!(local_path(&package.manifest)?.is_absolute());
    Ok(())
}

#[test]
fn authentication_and_exact_service_contract_precede_provider_execution() -> Result<()> {
    let engine = runtime()?;
    let package = Package::new()?;
    let selection = package.selection()?;
    let good = fixture(false, "", "i32.const 0", "", "A")?;
    let trapped = fixture(false, "unreachable", "i32.const 0", "", "trap")?;
    for (case, expected) in [
        ("unsigned", "signature read failed"),
        ("wrong-key", "signature verification failed"),
        ("short-signature", "exactly 64"),
        ("long-signature", "exactly 64"),
        ("manifest", "signature verification failed"),
        ("digest", "signature verification failed"),
        ("component", "SHA256 mismatch"),
        ("module", "module does not match"),
        ("interface", "Incompatible package interface"),
        ("actual-interface", "missing exact"),
        ("actual-signature", "result<string>"),
        ("imports", "provider imports are forbidden"),
        ("unknown-key", "unknown field"),
        ("oversized-manifest", "manifest exceeds"),
        ("oversized-component", "component exceeds"),
    ] {
        package.write(&good, "1.0.0")?;
        match case {
            "unsigned" => { package.write(&trapped, "1.0.0")?; fs::remove_file(&package.signature)?; }
            "wrong-key" => package.sign(10)?,
            "short-signature" => fs::write(&package.signature, [0; 63])?,
            "long-signature" => fs::write(&package.signature, [0; 65])?,
            "manifest" => fs::write(&package.manifest, b"{modified")?,
            "digest" => {
                let old_signature = fs::read(&package.signature)?;
                package.write(&trapped, "1.0.0")?;
                fs::write(&package.signature, old_signature)?;
            }
            "component" => fs::write(&package.component, &trapped)?,
            "actual-interface" => package.write(&wat::parse_str("(component)")?, "1.0.0")?,
            "actual-signature" => package.write(&wat::parse_str(format!(r#"(component
                (core module $m (func $s unreachable) (start $s)
                    (func (export "run") (param i32 i32) (result i32) i32.const 0))
                (core instance $i (instantiate $m))
                (alias core export $i "run" (core func $run))
                (func $f (param "total" u32) (param "completed" u32) (result u32) (canon lift (core func $run)))
                (instance $api (export "summarize" (func $f)))
                (export "{SERVICE}" (instance $api)))"#))?, "1.0.0")?,
            "imports" => package.write(&fixture(true, "unreachable", "i32.const 0", "", "consumer")?, "1.0.0")?,
            "oversized-manifest" => fs::write(&package.manifest, vec![b' '; 16 * 1024 + 1])?,
            "oversized-component" => fs::write(&package.component, vec![0; MAX_COMPONENT_BYTES + 1])?,
            _ => {
                let mut metadata: serde_json::Value = serde_json::from_slice(&fs::read(&package.manifest)?)?;
                match case {
                    "module" => metadata["module"] = json!("not-authorized"),
                    "interface" => metadata["required_interface"] = json!(CLIENT),
                    _ => metadata["public_key"] = json!(public_key()),
                }
                fs::write(&package.manifest, metadata.to_string())?;
                package.sign(9)?;
            }
        }
        let error = selection.check(&engine).unwrap_err();
        assert!(format!("{error:#}").contains(expected), "{case}: {error:#}");
        assert!(
            !format!("{error:#}").contains("unreachable"),
            "executed rejected guest"
        );
    }
    // Valid signed code with a trapping initializer passes preflight without execution.
    package.write(&trapped, "1.0.0")?;
    selection.check(&engine)?;
    package.write(&good, "1.0.0")?;
    selection.check(&engine)?;
    Ok(())
}

#[test]
fn signed_reload_keeps_authenticated_snapshots_rejects_bad_candidates_and_repairs() -> Result<()> {
    let engine = runtime()?;
    let package = Package::new()?;
    let selection = package.selection()?;
    let mut session = Session::new(&engine, &fixture(true, "", "i32.const 0", "", "client")?)?;
    for (text, version) in [("A", "1.0.0"), ("B", "1.1.0")] {
        package.write(&fixture(false, "", "i32.const 0", "", text)?, version)?;
        session.reload_signed_provider(&selection)?;
        let snapshot = session.provider.clone().unwrap();
        fs::write(&package.component, b"changed after verification")?;
        fs::write(&package.manifest, b"{changed after verification")?;
        fs::write(&package.signature, [0; 64])?;
        assert_eq!(snapshot.call(3, 1)?, Ok(text.into()));
        for case in ["unsigned", "wrong-key", "component", "contract"] {
            package.write(
                &fixture(false, "", "i32.const 0", "", "candidate")?,
                "2.0.0",
            )?;
            match case {
                "unsigned" => fs::remove_file(&package.signature)?,
                "wrong-key" => package.sign(10)?,
                "component" => fs::write(&package.component, b"modified")?,
                _ => package.write(&wat::parse_str("(component)")?, "2.0.0")?,
            }
            assert!(selection.check(&engine).is_err());
            assert!(session.reload_signed_provider(&selection).is_err());
            assert!(Arc::ptr_eq(&snapshot, session.provider.as_ref().unwrap()));
            assert_eq!(
                session.provider.as_ref().unwrap().call(3, 1)?,
                Ok(text.into())
            );
            assert_eq!(session.call(3, 1)?, Ok("client".into()));
        }
    }
    package.write(&fixture(false, "", "i32.const 0", "", "repaired")?, "1.0.0")?;
    selection.check(&engine)?;
    session.reload_signed_provider(&selection)?;
    assert_eq!(
        session.provider.as_ref().unwrap().call(3, 1)?,
        Ok("repaired".into())
    );
    Ok(())
}

#[test]
fn signed_providers_retain_runtime_limits_and_explicit_repair_after_call_failure() -> Result<()> {
    let engine = runtime()?;
    let package = Package::new()?;
    let selection = package.selection()?;
    let mut session = Session::new(&engine, &fixture(true, "", "i32.const 0", "", "client")?)?;
    for (start, call, post, text, expected) in [
        (
            "unreachable",
            "i32.const 0",
            "",
            "bad".into(),
            "unreachable",
        ),
        ("", "(loop br 0) i32.const 0", "", "bad".into(), "fuel"),
        ("", "i32.const 0", "(loop br 0)", "bad".into(), "fuel"),
        (
            "",
            "i32.const 0",
            "",
            "x".repeat(MAX_SERVICE_BYTES + 1),
            "result exceeds",
        ),
    ] {
        package.write(&fixture(false, start, call, post, &text)?, "1.1.0")?;
        selection.check(&engine)?; // Checkers do not execute providers.
        session.reload_signed_provider(&selection)?;
        let selected = session.provider.clone().unwrap();
        let error = selected.call(3, 1).unwrap_err();
        assert!(format!("{error:#}").contains(expected), "{error:#}");
        assert!(Arc::ptr_eq(&selected, session.provider.as_ref().unwrap())); // No implicit rollback.
        package.write(&fixture(false, "", "i32.const 0", "", "repaired")?, "1.0.0")?;
        session.reload_signed_provider(&selection)?;
        assert_eq!(
            session.provider.as_ref().unwrap().call(3, 1)?,
            Ok("repaired".into())
        );
    }
    Ok(())
}
