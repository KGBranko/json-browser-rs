# Shared local package verification

This small excluded library contains the existing version-1 manifest, SHA256 and exact-manifest Ed25519 verification used by browser EX1/EX2/EX4 packages and the standalone [EX3 signed provider host](../../docs/SIGNED_EX3_PROVIDERS.md). It owns no WIT runtime, guest execution, renderer, network transport, trust store or permission policy. Callers select paths/module/interface/key and compile only the returned owned verified bytes.

The browser depends on it only through optional extension features. EX3 depends on it directly without pulling browser, engine or protocol code into its standalone host. See the [manifest contract](../../docs/LOCAL_MODULE_PACKAGES.md) and [signature contract](../../docs/SIGNED_EX1_PACKAGES.md).

Focused browser and EX3 host tests exercise the shared verifier through its production callers. For independent formatting/build checks, use `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `cargo build` with `--manifest-path experiments/local-package/Cargo.toml --target-dir target` where applicable. This crate has no native UI or standalone test fixtures of its own.
