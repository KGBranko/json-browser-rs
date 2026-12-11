use super::*;

fn args(mode: &str, module: &str, manifest: &std::path::Path) -> Vec<OsString> {
    vec![
        "--check-package".into(),
        mode.into(),
        module.into(),
        manifest.into(),
    ]
}

#[test]
fn dispatch_preserves_browser_arguments_and_rejects_invalid_checker_commands() {
    for arguments in [
        vec![],
        vec!["local.json".into()],
        vec!["--ex2-package".into()],
    ] {
        assert!(check(&arguments).is_none());
    }
    for arguments in [
        vec!["--check-package".into()],
        vec!["--check-signed-package".into()],
        args("ex3", "task-status", "unused.json".as_ref()),
        args("EX2", "task-status", "unused.json".as_ref()),
    ] {
        let (status, error) = check(&arguments).unwrap().unwrap_err();
        assert_eq!(status, 2);
        assert!(error.contains("usage:"));
    }
    assert_eq!(diagnostic("message\n\0"), "message  ");
    assert_eq!(diagnostic(&"x".repeat(3000)).len(), 2048);
}

#[test]
fn build_features_and_local_selection_are_explicit() {
    for (mode, enabled) in [
        ("ex1", cfg!(feature = "ex1")),
        ("ex2", cfg!(feature = "ex2")),
        ("ex4", cfg!(feature = "ex4")),
    ] {
        let signed = vec![
            "--check-signed-package".into(),
            mode.into(),
            "../module".into(),
            "unused.json".into(),
            "unused.sig".into(),
            "00".repeat(32).into(),
        ];
        let (status, message) = check(&signed).unwrap().unwrap_err();
        assert_eq!(status, 2);
        assert_eq!(message.contains("--features"), !enabled);
    }
    for (mode, enabled) in [
        ("ex1", cfg!(feature = "ex1")),
        ("ex2", cfg!(feature = "ex2")),
        ("ex4", cfg!(feature = "ex4")),
    ] {
        for (module, path) in [
            ("../module", "unused.json"),
            ("task-status", "https://example.com/package.json"),
            ("task-status", "//server/package.json"),
        ] {
            let (status, error) = check(&args(mode, module, path.as_ref()))
                .unwrap()
                .unwrap_err();
            assert_eq!(status, 2, "{error}");
            assert_eq!(error.contains("--features"), !enabled, "{error}");
        }
    }
}

#[cfg(any(feature = "ex1", feature = "ex2"))]
mod packages {
    use super::*;
    use crate::reload_tests::DocumentFile;
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};

    struct Package {
        manifest: DocumentFile,
        component: std::path::PathBuf,
        mode: &'static str,
        metadata: Value,
    }
    impl Package {
        fn new(mode: &'static str, interface: &str, bytes: &[u8]) -> Self {
            let manifest = DocumentFile::new(&json!(null));
            let component = manifest.0.with_extension("wasm");
            let metadata = json!({"schema_version":1,"module":"module","version":"1.0.0",
                "required_interface":interface,"component":component.file_name().unwrap().to_str().unwrap(),
                "component_sha256":format!("{:x}",Sha256::digest(bytes))});
            std::fs::write(&component, bytes).unwrap();
            manifest.write(&metadata.to_string());
            Self {
                manifest,
                component,
                mode,
                metadata,
            }
        }
        fn check(&self) -> Result<(), (i32, String)> {
            check(&args(self.mode, "module", &self.manifest.0)).unwrap()
        }
        fn reject(&self, expected: &str) {
            let (status, message) = self.check().unwrap_err();
            assert_eq!(status, 1);
            assert!(message.contains(expected), "{message}");
        }
        fn metadata_and_integrity(&self) {
            self.check().unwrap();
            self.manifest.write("{");
            self.reject("Invalid package manifest");
            let mut bad = self.metadata.clone();
            bad["required_interface"] = json!("json-browser:unknown/interface@9.0.0");
            self.manifest.write(&bad.to_string());
            self.reject("Incompatible package interface");
            self.manifest.write(&self.metadata.to_string());
            let mut bytes = std::fs::read(&self.component).unwrap();
            bytes.push(0);
            std::fs::write(&self.component, &bytes).unwrap();
            self.reject("SHA256 mismatch");
            std::fs::write(&self.component, &bytes[..bytes.len() - 1]).unwrap();
            self.check().unwrap();
        }
    }
    impl Drop for Package {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.component);
        }
    }

    #[cfg(feature = "ex1")]
    #[test]
    fn calculation_checks_exact_bytes_and_actual_contract_without_initializing() {
        let source = crate::ex1_tests::component_source("unreachable", "i32.const 0");
        let good = wat::parse_str(&source).unwrap();
        Package::new("ex1", "json-browser:ex1/calculation@0.1.0", &good).metadata_and_integrity();
        let bad = wat::parse_str(source.replace("calculation@0.1.0", "calculation@0.2.0")).unwrap();
        Package::new("ex1", "json-browser:ex1/calculation@0.1.0", &bad)
            .reject("missing calculation interface");
    }

    #[cfg(feature = "ex2")]
    #[test]
    fn composition_checks_actual_contract_and_bounded_descriptions() {
        let source = crate::ex2_tests::component_source(
            "local.get 0 i32.eqz",
            crate::ex2_tests::DESCRIPTION,
        );
        Package::new(
            "ex2",
            "json-browser:ex2/composition@0.2.0",
            &wat::parse_str(&source).unwrap(),
        )
        .metadata_and_integrity();
        for (source, expected) in [
            (
                source
                    .replace("composition@0.2.0", "composition@0.1.0")
                    .replace(
                        "(core module $m (memory",
                        "(core module $m (func $s unreachable) (start $s) (memory",
                    ),
                "composition@0.2.0",
            ),
            (
                crate::ex2_tests::component_source("local.get 0 i32.eqz", "not JSON"),
                "description JSON",
            ),
            (
                source.replace(
                    "(export \"describe\") (result i32) i32.const 0",
                    "(export \"describe\") (result i32) (loop $spin br $spin) i32.const 0",
                ),
                "fuel",
            ),
        ] {
            Package::new(
                "ex2",
                "json-browser:ex2/composition@0.2.0",
                &wat::parse_str(source).unwrap(),
            )
            .reject(expected);
        }
    }

    #[cfg(feature = "ex4")]
    #[test]
    fn drawing_checks_both_contracts_and_bounded_display_description() {
        let display = crate::ex4_package_tests::display();
        let source = crate::ex4_package_tests::source(&display);
        Package::new(
            "ex4",
            "json-browser:ex4/drawing@0.1.0",
            &wat::parse_str(&source).unwrap(),
        )
        .metadata_and_integrity();
        for name in ["composition@0.2.0", "drawing@0.1.0"] {
            let bad = source.replace(name, "unknown@9.0.0").replace(
                "(core module $m (memory",
                "(core module $m (func $s unreachable) (start $s) (memory",
            );
            Package::new(
                "ex4",
                "json-browser:ex4/drawing@0.1.0",
                &wat::parse_str(bad).unwrap(),
            )
            .reject(name);
        }
        let mut invalid = display;
        invalid["width"] = json!(10000);
        let bad = crate::ex4_package_tests::source(&invalid);
        Package::new(
            "ex4",
            "json-browser:ex4/drawing@0.1.0",
            &wat::parse_str(bad).unwrap(),
        )
        .reject("dimensions");
    }
}
