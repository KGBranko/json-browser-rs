# Dependency and asset notice inventory

This is a broad reviewed source inventory, not the assembled license bundle.
The [P1.7 Windows GNU builder](BUILD_WINDOWS_PREVIEW.md) collects the exact default
artifact graph and includes actual dependency/runtime texts; its packaged
inventory is distinct from this MSVC/optional-host/guest table.
Project code/docs/examples use [MIT](../LICENSE-MIT) OR
[Apache-2.0](../LICENSE-APACHE), chosen by Branko on 20 October 2026. Third-party
packages retain their own terms. Cargo metadata supplies declared expressions;
an `OR` offers alternatives, while `AND` includes both sets of terms.

## Scope and reproduction

From a normal Rust 1.99.0 setup and Python 3.11+, run:

```powershell
python scripts/update-dependency-notices.py
python scripts/update-dependency-notices.py --check
```

Add `--offline` only when all locked packages are already cached. The generator
reads locked Cargo metadata, follows normal/build dependencies rather than dev
dependencies, and inventories packaged LICENSE/NOTICE/COPYING/COPYRIGHT/AUTHORS
files recursively. It changes only the generated table below. No license text is
inferred from a package name, and no license choice is silently made for a
dependency. Metadata behavior is documented by
[Cargo](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html).

Scopes: **D** = default Windows `x86_64-pc-windows-msvc` browser build;
**H** = optional all-feature browser or separately locked EX1-EX4/local-package
hosts on that target; **G** = separately locked Rust guest builds for
`wasm32-unknown-unknown`. Normal and build-time dependencies are included
conservatively; this is not a symbol-level claim that each package is linked.
Tests, C tools, rustc/standard-library runtime and other platform graphs are
outside the generated Cargo inventory. The preview builder separately traverses
its exact GNU target/default features and includes compiler/runtime notices.
Review the exact graph and runtime for any later artifact configuration.

## Review notes for packaging

- Preserve required license/copyright notices for distributed dependencies.
  Keep custom and compound-license texts: `ring` includes BoringSSL, other-bits,
  once_cell and fiat notices; Unicode packages and unicode-ident include Unicode
  notices; webpki-roots uses CDLA-Permissive-2.0 for certificate data. A single
  project MIT/Apache file does not replace these notices.
- A package can declare a license but omit its text from the published crate.
  Such rows say **upstream text needed** and link the exact published source
  revision when Cargo includes it. The default GNU builder includes reviewed,
  pinned supplements for six such package versions; see the
  [supplement provenance](../scripts/preview/notices/README.md). An unknown missing
  text stops assembly. Broader optional configurations retain their own scope.
- This inventory does not relicense copied/generated third-party code. P1.7's
  archive includes actual texts and is inspected against its default build graph;
  its [local evidence and B4 closure](planning/finished/p1-developer-preview/P1.7-Windows-Preview.md)
  do not establish public distribution or broader optional-host readiness.

## Repository assets

| Asset | Recorded provenance and handling |
| --- | --- |
| `examples/assets/task-icon.png`, `task-board.png` | Repository example art introduced in M10 commit bf748d0; covered by the project's dual-license decision. Preserve the project licenses with shipped examples. |
| `examples/assets/animated.png`, `oversized.png` | Synthetic parser/image rejection fixtures introduced in the same M10 commit. Keep available to source/tests; they are not required user preview art. |
| [Manrope](../examples/showcase/assets/manrope.ttf) | The Fold 27 examples bundle the unmodified variable font from [Google Fonts](https://github.com/google/fonts/tree/main/ofl/manrope), renamed from `Manrope[wght].ttf`. Copyright 2018 The Manrope Project Authors. Keep the [SIL Open Font License 1.1 and copyright](../examples/showcase/assets/OFL.txt) with the font. The current internal Windows archive omits this folder. |
| [Fold 27 artwork](../examples/showcase/README.md#assets-and-reuse) | Original SVGs, an AI-generated fictional venue image and still previews rendered from the three documents. No third-party conference page or event assets are included. |
| Optional VS Code extension | The [npm lockfile](../editors/vscode-fragments/package-lock.json) pins Microsoft's `jsonc-parser` 3.3.1 (MIT) separately from Cargo. Its source is not vendored. Keep the package's `LICENSE.md` with any separately distributed extension that includes it. |
| EX5 C source and generated binding/build outputs | Optional C experiments are outside the default preview. Review their builder/reference sources and preserve generated binding notices with any separately distributed C experiment. |

## Generated Cargo inventory

<!-- BEGIN GENERATED -->
303 unique package/version pairs. Scope letters can overlap.

| Package | Declared license | Scope | Packaged notice files |
| --- | --- | --- | --- |
| [accesskit 0.25.1](https://crates.io/crates/accesskit/0.25.1) | `MIT OR Apache-2.0` | DH | **upstream text needed** ([published source](https://github.com/AccessKit/accesskit/tree/ce8164ba92995cfa86005b6259115e08c8244253)) |
| [accesskit_consumer 0.39.1](https://crates.io/crates/accesskit_consumer/0.39.1) | `MIT OR Apache-2.0` | DH | **upstream text needed** ([published source](https://github.com/AccessKit/accesskit/tree/ce8164ba92995cfa86005b6259115e08c8244253)) |
| [accesskit_windows 0.35.1](https://crates.io/crates/accesskit_windows/0.35.1) | `MIT OR Apache-2.0` | DH | **upstream text needed** ([published source](https://github.com/AccessKit/accesskit/tree/ce8164ba92995cfa86005b6259115e08c8244253)) |
| [accesskit_winit 0.34.1](https://crates.io/crates/accesskit_winit/0.34.1) | `Apache-2.0` | DH | **upstream text needed** ([published source](https://github.com/AccessKit/accesskit/tree/ce8164ba92995cfa86005b6259115e08c8244253)) |
| [addr2line 0.26.1](https://crates.io/crates/addr2line/0.26.1) | `Apache-2.0 OR MIT` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [adler2 2.0.1](https://crates.io/crates/adler2/2.0.1) | `0BSD OR MIT OR Apache-2.0` | DH | `LICENSE-0BSD`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [allocator-api2 0.2.21](https://crates.io/crates/allocator-api2/0.2.21) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [anyhow 1.0.104](https://crates.io/crates/anyhow/1.0.104) | `MIT OR Apache-2.0` | GH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [arbitrary 1.5.0](https://crates.io/crates/arbitrary/1.5.0) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [arboard 3.7.0](https://crates.io/crates/arboard/3.7.0) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE.txt`, `LICENSE-MIT.txt` |
| [arrayref 0.3.9](https://crates.io/crates/arrayref/0.3.9) | `BSD-2-Clause` | DH | `LICENSE` |
| [arrayvec 0.7.8](https://crates.io/crates/arrayvec/0.7.8) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [async-trait 0.1.92](https://crates.io/crates/async-trait/0.1.92) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [atomic-waker 1.1.2](https://crates.io/crates/atomic-waker/1.1.2) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-THIRD-PARTY` |
| [autocfg 1.5.1](https://crates.io/crates/autocfg/1.5.1) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [base64 0.22.1](https://crates.io/crates/base64/0.22.1) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [base64 0.23.1](https://crates.io/crates/base64/0.23.1) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [bitflags 2.13.2](https://crates.io/crates/bitflags/2.13.2) | `MIT OR Apache-2.0` | DGH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [block-buffer 0.10.4](https://crates.io/crates/block-buffer/0.10.4) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [bumpalo 3.20.3](https://crates.io/crates/bumpalo/3.20.3) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [bytemuck 1.25.2](https://crates.io/crates/bytemuck/1.25.2) | `Zlib OR Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-ZLIB` |
| [bytemuck_derive 1.12.1](https://crates.io/crates/bytemuck_derive/1.12.1) | `Zlib OR Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-ZLIB` |
| [byteorder-lite 0.1.0](https://crates.io/crates/byteorder-lite/0.1.0) | `Unlicense OR MIT` | DH | `LICENSE-MIT` |
| [bytes 1.12.1](https://crates.io/crates/bytes/1.12.1) | `MIT` | DH | `LICENSE` |
| [cc 1.8.0](https://crates.io/crates/cc/1.8.0) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [cfg-if 1.0.5](https://crates.io/crates/cfg-if/1.0.5) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [cfg_aliases 0.2.2](https://crates.io/crates/cfg_aliases/0.2.2) | `MIT` | DH | `LICENSE`, `NOTICES.md` |
| [chacha20 0.10.2](https://crates.io/crates/chacha20/0.10.2) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [clipboard-win 5.4.1](https://crates.io/crates/clipboard-win/5.4.1) | `BSL-1.0` | DH | **upstream text needed** ([published source](https://github.com/DoumanAsh/clipboard-win/tree/3b27cf2bfd1adcfa6e0264eb51c1025ddaf0f342)) |
| [cobs 0.3.0](https://crates.io/crates/cobs/0.3.0) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [color 0.3.3](https://crates.io/crates/color/0.3.3) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [core_detect 1.0.0](https://crates.io/crates/core_detect/1.0.0) | `MIT/Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [cpp_demangle 0.5.1](https://crates.io/crates/cpp_demangle/0.5.1) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [cpufeatures 0.2.17](https://crates.io/crates/cpufeatures/0.2.17) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [cpufeatures 0.3.1](https://crates.io/crates/cpufeatures/0.3.1) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [cranelift-assembler-x64 0.136.3](https://crates.io/crates/cranelift-assembler-x64/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** |
| [cranelift-assembler-x64-meta 0.136.3](https://crates.io/crates/cranelift-assembler-x64-meta/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** |
| [cranelift-bforest 0.136.3](https://crates.io/crates/cranelift-bforest/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE` |
| [cranelift-bitset 0.136.3](https://crates.io/crates/cranelift-bitset/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** ([published source](https://github.com/bytecodealliance/wasmtime/tree/f96eabaa11a06086e4fb779ed1c1688481067ab9)) |
| [cranelift-codegen 0.136.3](https://crates.io/crates/cranelift-codegen/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE` |
| [cranelift-codegen-meta 0.136.3](https://crates.io/crates/cranelift-codegen-meta/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE` |
| [cranelift-codegen-shared 0.136.3](https://crates.io/crates/cranelift-codegen-shared/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE` |
| [cranelift-control 0.136.3](https://crates.io/crates/cranelift-control/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE` |
| [cranelift-entity 0.136.3](https://crates.io/crates/cranelift-entity/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE` |
| [cranelift-frontend 0.136.3](https://crates.io/crates/cranelift-frontend/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE` |
| [cranelift-isle 0.136.3](https://crates.io/crates/cranelift-isle/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** ([published source](https://github.com/bytecodealliance/wasmtime/tree/f96eabaa11a06086e4fb779ed1c1688481067ab9)) |
| [cranelift-native 0.136.3](https://crates.io/crates/cranelift-native/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE` |
| [cranelift-srcgen 0.136.3](https://crates.io/crates/cranelift-srcgen/0.136.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** ([published source](https://github.com/bytecodealliance/wasmtime/tree/f96eabaa11a06086e4fb779ed1c1688481067ab9)) |
| [crc32fast 1.5.2](https://crates.io/crates/crc32fast/1.5.2) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [crypto-common 0.1.7](https://crates.io/crates/crypto-common/0.1.7) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [cursor-icon 1.2.0](https://crates.io/crates/cursor-icon/1.2.0) | `MIT OR Apache-2.0 OR Zlib` | DH | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-ZLIB` |
| [data-url 0.3.2](https://crates.io/crates/data-url/0.3.2) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [digest 0.10.7](https://crates.io/crates/digest/0.10.7) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [displaydoc 0.2.7](https://crates.io/crates/displaydoc/0.2.7) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [dpi 0.1.2](https://crates.io/crates/dpi/0.1.2) | `Apache-2.0 AND MIT` | DH | `LICENSE`, `LICENSE-LIBM-MIT` |
| [dunce 1.0.5](https://crates.io/crates/dunce/1.0.5) | `CC0-1.0 OR MIT-0 OR Apache-2.0` | DH | `LICENSE` |
| [either 1.19.0](https://crates.io/crates/either/1.19.0) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [embedded-io 0.4.0](https://crates.io/crates/embedded-io/0.4.0) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [embedded-io 0.6.1](https://crates.io/crates/embedded-io/0.6.1) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [encoding_rs 0.8.42](https://crates.io/crates/encoding_rs/0.8.42) | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | H | `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-WHATWG` |
| [equivalent 1.0.2](https://crates.io/crates/equivalent/1.0.2) | `Apache-2.0 OR MIT` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [equivalent 1.0.3](https://crates.io/crates/equivalent/1.0.3) | `Apache-2.0 OR MIT` | GH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [error-code 3.4.0](https://crates.io/crates/error-code/3.4.0) | `BSL-1.0` | DH | `LICENSE` |
| [euclid 0.22.14](https://crates.io/crates/euclid/0.22.14) | `MIT OR Apache-2.0` | DH | `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [fdeflate 0.3.7](https://crates.io/crates/fdeflate/0.3.7) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [fearless_simd 0.7.0](https://crates.io/crates/fearless_simd/0.7.0) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [find-msvc-tools 0.1.14](https://crates.io/crates/find-msvc-tools/0.1.14) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [flate2 1.1.10](https://crates.io/crates/flate2/1.1.10) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [float-cmp 0.9.0](https://crates.io/crates/float-cmp/0.9.0) | `MIT` | DH | `LICENSE` |
| [fnv 1.0.7](https://crates.io/crates/fnv/1.0.7) | `Apache-2.0 / MIT` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [foldhash 0.2.0](https://crates.io/crates/foldhash/0.2.0) | `Zlib` | DGH | `LICENSE` |
| [font-types 0.12.6](https://crates.io/crates/font-types/0.12.6) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [fontique 0.12.0](https://crates.io/crates/fontique/0.12.0) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [form_urlencoded 1.2.2](https://crates.io/crates/form_urlencoded/1.2.2) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [futures 0.3.34](https://crates.io/crates/futures/0.3.34) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [futures-channel 0.3.34](https://crates.io/crates/futures-channel/0.3.34) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [futures-core 0.3.34](https://crates.io/crates/futures-core/0.3.34) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [futures-io 0.3.34](https://crates.io/crates/futures-io/0.3.34) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [futures-macro 0.3.34](https://crates.io/crates/futures-macro/0.3.34) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [futures-sink 0.3.34](https://crates.io/crates/futures-sink/0.3.34) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [futures-task 0.3.34](https://crates.io/crates/futures-task/0.3.34) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [futures-util 0.3.34](https://crates.io/crates/futures-util/0.3.34) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [generic-array 0.14.7](https://crates.io/crates/generic-array/0.14.7) | `MIT` | DH | `LICENSE` |
| [getrandom 0.2.17](https://crates.io/crates/getrandom/0.2.17) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [getrandom 0.4.3](https://crates.io/crates/getrandom/0.4.3) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [gimli 0.33.0](https://crates.io/crates/gimli/0.33.0) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [glifo 0.4.0](https://crates.io/crates/glifo/0.4.0) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [grid 1.0.1](https://crates.io/crates/grid/1.0.1) | `MIT` | DH | `LICENSE` |
| [guillotiere 0.7.0](https://crates.io/crates/guillotiere/0.7.0) | `MIT/Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [harfrust 0.12.0](https://crates.io/crates/harfrust/0.12.0) | `MIT` | DH | `LICENSE` |
| [hashbrown 0.16.1](https://crates.io/crates/hashbrown/0.16.1) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [hashbrown 0.17.1](https://crates.io/crates/hashbrown/0.17.1) | `MIT OR Apache-2.0` | DGH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [heck 0.5.0](https://crates.io/crates/heck/0.5.0) | `MIT OR Apache-2.0` | GH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [http 1.5.0](https://crates.io/crates/http/1.5.0) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [http-body 1.1.0](https://crates.io/crates/http-body/1.1.0) | `MIT` | DH | `LICENSE` |
| [http-body-util 0.1.5](https://crates.io/crates/http-body-util/0.1.5) | `MIT` | DH | `LICENSE` |
| [httparse 1.10.1](https://crates.io/crates/httparse/1.10.1) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [hyper 1.12.0](https://crates.io/crates/hyper/1.12.0) | `MIT` | DH | `LICENSE` |
| [hyper-rustls 0.27.10](https://crates.io/crates/hyper-rustls/0.27.10) | `Apache-2.0 OR ISC OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-ISC`, `LICENSE-MIT` |
| [hyper-util 0.1.21](https://crates.io/crates/hyper-util/0.1.21) | `MIT` | DH | `LICENSE` |
| [icu_collections 2.3.0](https://crates.io/crates/icu_collections/2.3.0) | `Unicode-3.0` | DH | `LICENSE` |
| [icu_locale_core 2.3.0](https://crates.io/crates/icu_locale_core/2.3.0) | `Unicode-3.0` | DH | `LICENSE` |
| [icu_locale_fallback 2.3.0](https://crates.io/crates/icu_locale_fallback/2.3.0) | `Unicode-3.0` | DH | `LICENSE` |
| [icu_locale_fallback_data 2.3.0](https://crates.io/crates/icu_locale_fallback_data/2.3.0) | `Unicode-3.0` | DH | `LICENSE` |
| [icu_normalizer 2.3.0](https://crates.io/crates/icu_normalizer/2.3.0) | `Unicode-3.0` | DH | `LICENSE` |
| [icu_normalizer_data 2.3.0](https://crates.io/crates/icu_normalizer_data/2.3.0) | `Unicode-3.0` | DH | `LICENSE` |
| [icu_properties 2.3.0](https://crates.io/crates/icu_properties/2.3.0) | `Unicode-3.0` | DH | `LICENSE` |
| [icu_properties_data 2.3.0](https://crates.io/crates/icu_properties_data/2.3.0) | `Unicode-3.0` | DH | `LICENSE` |
| [icu_provider 2.3.1](https://crates.io/crates/icu_provider/2.3.1) | `Unicode-3.0` | DH | `LICENSE` |
| [icu_segmenter 2.3.0](https://crates.io/crates/icu_segmenter/2.3.0) | `Unicode-3.0` | DH | `LICENSE` |
| [icu_segmenter_data 2.3.0](https://crates.io/crates/icu_segmenter_data/2.3.0) | `Unicode-3.0` | DH | `LICENSE` |
| [id-arena 2.3.0](https://crates.io/crates/id-arena/2.3.0) | `MIT/Apache-2.0` | GH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [idna 1.1.0](https://crates.io/crates/idna/1.1.0) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [idna_adapter 1.2.2](https://crates.io/crates/idna_adapter/1.2.2) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [image 0.25.10](https://crates.io/crates/image/0.25.10) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [image-webp 0.2.4](https://crates.io/crates/image-webp/0.2.4) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [imagesize 0.15.0](https://crates.io/crates/imagesize/0.15.0) | `MIT` | DH | `LICENSE` |
| [indexmap 2.14.2](https://crates.io/crates/indexmap/2.14.2) | `Apache-2.0 OR MIT` | GH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [ipnet 2.12.2](https://crates.io/crates/ipnet/2.12.2) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [itertools 0.14.0](https://crates.io/crates/itertools/0.14.0) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [itoa 1.0.18](https://crates.io/crates/itoa/1.0.18) | `MIT OR Apache-2.0` | DGH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [jobserver 0.1.35](https://crates.io/crates/jobserver/0.1.35) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [kurbo 0.13.1](https://crates.io/crates/kurbo/0.13.1) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [leb128fmt 0.1.0](https://crates.io/crates/leb128fmt/0.1.0) | `MIT OR Apache-2.0` | GH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [libc 0.2.190](https://crates.io/crates/libc/0.2.190) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [libc 0.2.191](https://crates.io/crates/libc/0.2.191) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [libm 0.2.16](https://crates.io/crates/libm/0.2.16) | `MIT` | H | `LICENSE.txt` |
| [linebender_resource_handle 0.1.1](https://crates.io/crates/linebender_resource_handle/0.1.1) | `Apache-2.0 OR MIT` | DH | `AUTHORS`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [litemap 0.8.3](https://crates.io/crates/litemap/0.8.3) | `Unicode-3.0` | DH | `LICENSE` |
| [log 0.4.34](https://crates.io/crates/log/0.4.34) | `MIT OR Apache-2.0` | DGH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [lru-slab 0.1.3](https://crates.io/crates/lru-slab/0.1.3) | `MIT OR Apache-2.0 OR Zlib` | DH | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-ZLIB` |
| [memchr 2.8.3](https://crates.io/crates/memchr/2.8.3) | `Unlicense OR MIT` | DGH | `COPYING`, `LICENSE-MIT` |
| [memmap2 0.9.11](https://crates.io/crates/memmap2/0.9.11) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [miniz_oxide 0.8.9](https://crates.io/crates/miniz_oxide/0.8.9) | `MIT OR Zlib OR Apache-2.0` | DH | `LICENSE`, `LICENSE-APACHE.md`, `LICENSE-MIT.md`, `LICENSE-ZLIB.md` |
| [miniz_oxide 0.9.1](https://crates.io/crates/miniz_oxide/0.9.1) | `MIT OR Zlib OR Apache-2.0` | DH | `LICENSE`, `LICENSE-APACHE.md`, `LICENSE-MIT.md`, `LICENSE-ZLIB.md` |
| [mio 1.2.4](https://crates.io/crates/mio/1.2.4) | `MIT` | DH | `LICENSE` |
| [moxcms 0.8.1](https://crates.io/crates/moxcms/0.8.1) | `BSD-3-Clause OR Apache-2.0` | DH | `LICENSE-APACHE.md`, `LICENSE.md` |
| [multiversion_no_op 1.0.0](https://crates.io/crates/multiversion_no_op/1.0.0) | `Apache-2.0 OR MIT` | H | `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [num-traits 0.2.19](https://crates.io/crates/num-traits/0.2.19) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [object 0.40.0](https://crates.io/crates/object/0.40.0) | `Apache-2.0 OR MIT` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [once_cell 1.21.4](https://crates.io/crates/once_cell/1.21.4) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [open 5.4.5](https://crates.io/crates/open/5.4.5) | `MIT` | DH | `LICENSE.md` |
| [parlance 0.1.1](https://crates.io/crates/parlance/0.1.1) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [parley 0.12.0](https://crates.io/crates/parley/0.12.0) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [parley_data 0.12.0](https://crates.io/crates/parley_data/0.12.0) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [parley_emoji 0.12.0](https://crates.io/crates/parley_emoji/0.12.0) | `MIT` | DH | `LICENSE-MIT` |
| [parley_engine 0.12.0](https://crates.io/crates/parley_engine/0.12.0) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [peniko 0.6.1](https://crates.io/crates/peniko/0.6.1) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [percent-encoding 2.3.2](https://crates.io/crates/percent-encoding/2.3.2) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [pico-args 0.5.0](https://crates.io/crates/pico-args/0.5.0) | `MIT` | DH | `LICENSE` |
| [pin-project-lite 0.2.17](https://crates.io/crates/pin-project-lite/0.2.17) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [png 0.18.1](https://crates.io/crates/png/0.18.1) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [polycool 0.4.0](https://crates.io/crates/polycool/0.4.0) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [postcard 1.1.3](https://crates.io/crates/postcard/1.1.3) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [potential_utf 0.1.6](https://crates.io/crates/potential_utf/0.1.6) | `Unicode-3.0` | DH | `LICENSE` |
| [prettyplease 0.3.0](https://crates.io/crates/prettyplease/0.3.0) | `MIT OR Apache-2.0` | G | `LICENSE-APACHE`, `LICENSE-MIT` |
| [proc-macro2 1.0.107](https://crates.io/crates/proc-macro2/1.0.107) | `MIT OR Apache-2.0` | DGH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [pulley-interpreter 49.0.3](https://crates.io/crates/pulley-interpreter/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** ([published source](https://github.com/bytecodealliance/wasmtime/tree/f96eabaa11a06086e4fb779ed1c1688481067ab9)) |
| [pulley-macros 49.0.3](https://crates.io/crates/pulley-macros/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** ([published source](https://github.com/bytecodealliance/wasmtime/tree/f96eabaa11a06086e4fb779ed1c1688481067ab9)) |
| [pxfm 0.1.30](https://crates.io/crates/pxfm/0.1.30) | `BSD-3-Clause OR Apache-2.0` | DH | `LICENSE-APACHE.md`, `LICENSE.md` |
| [quick-error 2.0.1](https://crates.io/crates/quick-error/2.0.1) | `MIT/Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [quinn 0.11.12](https://crates.io/crates/quinn/0.11.12) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [quinn-proto 0.11.19](https://crates.io/crates/quinn-proto/0.11.19) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [quinn-udp 0.5.16](https://crates.io/crates/quinn-udp/0.5.16) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [quote 1.0.47](https://crates.io/crates/quote/1.0.47) | `MIT OR Apache-2.0` | DGH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [rand 0.10.3](https://crates.io/crates/rand/0.10.3) | `MIT OR Apache-2.0` | DH | `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [rand_core 0.10.1](https://crates.io/crates/rand_core/0.10.1) | `MIT OR Apache-2.0` | DH | `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [rand_pcg 0.10.2](https://crates.io/crates/rand_pcg/0.10.2) | `MIT OR Apache-2.0` | DH | `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [raw-window-handle 0.6.2](https://crates.io/crates/raw-window-handle/0.6.2) | `MIT OR Apache-2.0 OR Zlib` | DH | `LICENSE-APACHE.md`, `LICENSE-MIT.md`, `LICENSE-ZLIB.md` |
| [read-fonts 0.41.0](https://crates.io/crates/read-fonts/0.41.0) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [regalloc2 0.15.2](https://crates.io/crates/regalloc2/0.15.2) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE` |
| [reqwest 0.12.28](https://crates.io/crates/reqwest/0.12.28) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [rfd 0.17.2](https://crates.io/crates/rfd/0.17.2) | `MIT` | DH | `LICENSE`, `src/backend/xdg_desktop_portal/window_identifier/LICENSE` |
| [ring 0.17.14](https://crates.io/crates/ring/0.17.14) | `Apache-2.0 AND ISC` | DH | `LICENSE`, `LICENSE-BoringSSL`, `LICENSE-other-bits`, `src/polyfill/once_cell/LICENSE-APACHE`, `src/polyfill/once_cell/LICENSE-MIT`, `third_party/fiat/LICENSE` |
| [roxmltree 0.21.1](https://crates.io/crates/roxmltree/0.21.1) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [rustc-demangle 0.1.28](https://crates.io/crates/rustc-demangle/0.1.28) | `MIT/Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [rustc-hash 2.1.3](https://crates.io/crates/rustc-hash/2.1.3) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [rustls 0.23.45](https://crates.io/crates/rustls/0.23.45) | `Apache-2.0 OR ISC OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-ISC`, `LICENSE-MIT` |
| [rustls-pki-types 1.15.1](https://crates.io/crates/rustls-pki-types/1.15.1) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [rustls-webpki 0.103.15](https://crates.io/crates/rustls-webpki/0.103.15) | `ISC` | DH | `LICENSE` |
| [rustversion 1.0.23](https://crates.io/crates/rustversion/1.0.23) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [ryu 1.0.23](https://crates.io/crates/ryu/1.0.23) | `Apache-2.0 OR BSL-1.0` | DH | `LICENSE-APACHE`, `LICENSE-BOOST` |
| [scopeguard 1.2.0](https://crates.io/crates/scopeguard/1.2.0) | `MIT OR Apache-2.0` | H | `LICENSE-APACHE`, `LICENSE-MIT` |
| [semver 1.0.28](https://crates.io/crates/semver/1.0.28) | `MIT OR Apache-2.0` | GH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [serde 1.0.229](https://crates.io/crates/serde/1.0.229) | `MIT OR Apache-2.0` | DGH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [serde_core 1.0.229](https://crates.io/crates/serde_core/1.0.229) | `MIT OR Apache-2.0` | DGH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [serde_derive 1.0.229](https://crates.io/crates/serde_derive/1.0.229) | `MIT OR Apache-2.0` | DGH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [serde_json 1.0.154](https://crates.io/crates/serde_json/1.0.154) | `MIT OR Apache-2.0` | DGH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [serde_path_to_error 0.1.20](https://crates.io/crates/serde_path_to_error/0.1.20) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [serde_urlencoded 0.7.1](https://crates.io/crates/serde_urlencoded/0.7.1) | `MIT/Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [sha2 0.10.9](https://crates.io/crates/sha2/0.10.9) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [shlex 2.0.1](https://crates.io/crates/shlex/2.0.1) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [simd-adler32 0.3.10](https://crates.io/crates/simd-adler32/0.3.10) | `MIT` | DH | `LICENSE.md` |
| [simdutf8 0.1.5](https://crates.io/crates/simdutf8/0.1.5) | `MIT OR Apache-2.0` | H | `LICENSE-Apache`, `LICENSE-MIT` |
| [simplecss 0.2.2](https://crates.io/crates/simplecss/0.2.2) | `Apache-2.0 OR MIT` | DH | `AUTHORS`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [siphasher 1.0.4](https://crates.io/crates/siphasher/1.0.4) | `MIT OR Apache-2.0` | DH | `COPYING`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [skrifa 0.44.0](https://crates.io/crates/skrifa/0.44.0) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [slab 0.4.12](https://crates.io/crates/slab/0.4.12) | `MIT` | DH | `LICENSE` |
| [slotmap 1.1.1](https://crates.io/crates/slotmap/1.1.1) | `Zlib` | DH | `LICENSE` |
| [smallvec 1.16.3](https://crates.io/crates/smallvec/1.16.3) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [smol_str 0.2.2](https://crates.io/crates/smol_str/0.2.2) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [socket2 0.6.5](https://crates.io/crates/socket2/0.6.5) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [softbuffer 0.4.8](https://crates.io/crates/softbuffer/0.4.8) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [stable_deref_trait 1.2.1](https://crates.io/crates/stable_deref_trait/1.2.1) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [static_assertions 1.1.0](https://crates.io/crates/static_assertions/1.1.0) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [strict-num 0.1.1](https://crates.io/crates/strict-num/0.1.1) | `MIT` | DH | `LICENSE` |
| [subtle 2.6.1](https://crates.io/crates/subtle/2.6.1) | `BSD-3-Clause` | DH | `LICENSE` |
| [svgtypes 0.16.2](https://crates.io/crates/svgtypes/0.16.2) | `Apache-2.0 OR MIT` | DH | `AUTHORS`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [syn 2.0.119](https://crates.io/crates/syn/2.0.119) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [syn 3.0.9](https://crates.io/crates/syn/3.0.9) | `MIT OR Apache-2.0` | DGH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [sync_wrapper 1.0.2](https://crates.io/crates/sync_wrapper/1.0.2) | `Apache-2.0` | DH | `LICENSE` |
| [synstructure 0.14.0](https://crates.io/crates/synstructure/0.14.0) | `MIT` | DH | `LICENSE` |
| [taffy 0.11.0](https://crates.io/crates/taffy/0.11.0) | `MIT` | DH | **upstream text needed** ([published source](https://github.com/DioxusLabs/taffy/tree/2ddc66405b14cd6696d0a8391d91c0cdba611133)) |
| [target-lexicon 0.13.5](https://crates.io/crates/target-lexicon/0.13.5) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE` |
| [termcolor 1.4.1](https://crates.io/crates/termcolor/1.4.1) | `Unlicense OR MIT` | H | `COPYING`, `LICENSE-MIT` |
| [thiserror 2.0.21](https://crates.io/crates/thiserror/2.0.21) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [thiserror-impl 2.0.21](https://crates.io/crates/thiserror-impl/2.0.21) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [tiny-skia-path 0.12.0](https://crates.io/crates/tiny-skia-path/0.12.0) | `BSD-3-Clause` | DH | `LICENSE` |
| [tinystr 0.8.4](https://crates.io/crates/tinystr/0.8.4) | `Unicode-3.0` | DH | `LICENSE` |
| [tinyvec 1.13.3](https://crates.io/crates/tinyvec/1.13.3) | `Zlib OR Apache-2.0 OR MIT` | DH | `LICENSE-APACHE.md`, `LICENSE-MIT.md`, `LICENSE-ZLIB.md` |
| [tokio 1.53.2](https://crates.io/crates/tokio/1.53.2) | `MIT` | DH | `LICENSE` |
| [tokio-rustls 0.26.6](https://crates.io/crates/tokio-rustls/0.26.6) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [tower 0.5.3](https://crates.io/crates/tower/0.5.3) | `MIT` | DH | `LICENSE` |
| [tower-http 0.6.11](https://crates.io/crates/tower-http/0.6.11) | `MIT` | DH | `LICENSE` |
| [tower-layer 0.3.3](https://crates.io/crates/tower-layer/0.3.3) | `MIT` | DH | `LICENSE` |
| [tower-service 0.3.3](https://crates.io/crates/tower-service/0.3.3) | `MIT` | DH | `LICENSE` |
| [tracing 0.1.44](https://crates.io/crates/tracing/0.1.44) | `MIT` | DH | `LICENSE` |
| [tracing-attributes 0.1.31](https://crates.io/crates/tracing-attributes/0.1.31) | `MIT` | DH | `LICENSE` |
| [tracing-core 0.1.36](https://crates.io/crates/tracing-core/0.1.36) | `MIT` | DH | `LICENSE`, `src/spin/LICENSE` |
| [try-lock 0.2.5](https://crates.io/crates/try-lock/0.2.5) | `MIT` | DH | `LICENSE` |
| [typenum 1.20.1](https://crates.io/crates/typenum/1.20.1) | `MIT OR Apache-2.0` | DH | `LICENSE`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [unicode-ident 1.0.27](https://crates.io/crates/unicode-ident/1.0.27) | `(MIT OR Apache-2.0) AND Unicode-3.0` | DGH | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-UNICODE` |
| [unicode-segmentation 1.13.3](https://crates.io/crates/unicode-segmentation/1.13.3) | `MIT OR Apache-2.0` | DH | `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [unicode-width 0.2.2](https://crates.io/crates/unicode-width/0.2.2) | `MIT OR Apache-2.0` | H | `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [untrusted 0.9.0](https://crates.io/crates/untrusted/0.9.0) | `ISC` | DH | `LICENSE.txt` |
| [url 2.5.8](https://crates.io/crates/url/2.5.8) | `MIT OR Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [usvg 0.50.0](https://crates.io/crates/usvg/0.50.0) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [utf8_iter 1.0.4](https://crates.io/crates/utf8_iter/1.0.4) | `Apache-2.0 OR MIT` | DH | `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT` |
| [uuid 1.28.0](https://crates.io/crates/uuid/1.28.0) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [vello_common 0.3.0](https://crates.io/crates/vello_common/0.3.0) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [vello_cpu 0.3.0](https://crates.io/crates/vello_cpu/0.3.0) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [version_check 0.9.5](https://crates.io/crates/version_check/0.9.5) | `MIT/Apache-2.0` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [want 0.3.2](https://crates.io/crates/want/0.3.2) | `MIT` | DH | `LICENSE` |
| [wasm-encoder 0.258.3](https://crates.io/crates/wasm-encoder/0.258.3) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | H | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wasm-encoder 0.262.0](https://crates.io/crates/wasm-encoder/0.262.0) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | GH | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wasm-metadata 0.258.3](https://crates.io/crates/wasm-metadata/0.258.3) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | H | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT`, `src/oci_annotations/authors.rs`, `src/oci_annotations/licenses.rs` |
| [wasm-metadata 0.262.0](https://crates.io/crates/wasm-metadata/0.262.0) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | GH | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT`, `src/oci_annotations/authors.rs`, `src/oci_annotations/licenses.rs` |
| [wasmparser 0.258.3](https://crates.io/crates/wasmparser/0.258.3) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | H | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wasmparser 0.262.0](https://crates.io/crates/wasmparser/0.262.0) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | GH | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wasmprinter 0.258.3](https://crates.io/crates/wasmprinter/0.258.3) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | H | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wasmtime 49.0.3](https://crates.io/crates/wasmtime/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE`, `src/runtime/vm/gc/enabled/copying.rs` |
| [wasmtime-environ 49.0.3](https://crates.io/crates/wasmtime-environ/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE`, `src/gc/copying.rs` |
| [wasmtime-internal-component-macro 49.0.3](https://crates.io/crates/wasmtime-internal-component-macro/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** ([published source](https://github.com/bytecodealliance/wasmtime/tree/f96eabaa11a06086e4fb779ed1c1688481067ab9)) |
| [wasmtime-internal-component-util 49.0.3](https://crates.io/crates/wasmtime-internal-component-util/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** ([published source](https://github.com/bytecodealliance/wasmtime/tree/f96eabaa11a06086e4fb779ed1c1688481067ab9)) |
| [wasmtime-internal-core 49.0.3](https://crates.io/crates/wasmtime-internal-core/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** |
| [wasmtime-internal-cranelift 49.0.3](https://crates.io/crates/wasmtime-internal-cranelift/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE`, `src/func_environ/gc/copying.rs` |
| [wasmtime-internal-fiber 49.0.3](https://crates.io/crates/wasmtime-internal-fiber/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE` |
| [wasmtime-internal-jit-debug 49.0.3](https://crates.io/crates/wasmtime-internal-jit-debug/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** ([published source](https://github.com/bytecodealliance/wasmtime/tree/f96eabaa11a06086e4fb779ed1c1688481067ab9)) |
| [wasmtime-internal-jit-icache-coherence 49.0.3](https://crates.io/crates/wasmtime-internal-jit-icache-coherence/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** ([published source](https://github.com/bytecodealliance/wasmtime/tree/f96eabaa11a06086e4fb779ed1c1688481067ab9)) |
| [wasmtime-internal-unwinder 49.0.3](https://crates.io/crates/wasmtime-internal-unwinder/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | `LICENSE` |
| [wasmtime-internal-versioned-export-macros 49.0.3](https://crates.io/crates/wasmtime-internal-versioned-export-macros/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** ([published source](https://github.com/bytecodealliance/wasmtime/tree/f96eabaa11a06086e4fb779ed1c1688481067ab9)) |
| [wasmtime-internal-wit-bindgen 49.0.3](https://crates.io/crates/wasmtime-internal-wit-bindgen/49.0.3) | `Apache-2.0 WITH LLVM-exception` | H | **upstream text needed** ([published source](https://github.com/bytecodealliance/wasmtime/tree/f96eabaa11a06086e4fb779ed1c1688481067ab9)) |
| [wast 262.0.0](https://crates.io/crates/wast/262.0.0) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | H | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wat 1.262.0](https://crates.io/crates/wat/1.262.0) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | H | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [webpki-roots 1.0.9](https://crates.io/crates/webpki-roots/1.0.9) | `CDLA-Permissive-2.0` | DH | `LICENSE` |
| [winapi-util 0.1.11](https://crates.io/crates/winapi-util/0.1.11) | `Unlicense OR MIT` | H | `COPYING`, `LICENSE-MIT` |
| [windows 0.62.2](https://crates.io/crates/windows/0.62.2) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-collections 0.3.2](https://crates.io/crates/windows-collections/0.3.2) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-core 0.62.2](https://crates.io/crates/windows-core/0.62.2) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-future 0.3.2](https://crates.io/crates/windows-future/0.3.2) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-implement 0.60.2](https://crates.io/crates/windows-implement/0.60.2) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-interface 0.59.3](https://crates.io/crates/windows-interface/0.59.3) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-link 0.2.1](https://crates.io/crates/windows-link/0.2.1) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-numerics 0.3.1](https://crates.io/crates/windows-numerics/0.3.1) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-result 0.4.1](https://crates.io/crates/windows-result/0.4.1) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-strings 0.5.1](https://crates.io/crates/windows-strings/0.5.1) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-sys 0.52.0](https://crates.io/crates/windows-sys/0.52.0) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-sys 0.61.2](https://crates.io/crates/windows-sys/0.61.2) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-targets 0.52.6](https://crates.io/crates/windows-targets/0.52.6) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows-threading 0.2.1](https://crates.io/crates/windows-threading/0.2.1) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [windows_x86_64_msvc 0.52.6](https://crates.io/crates/windows_x86_64_msvc/0.52.6) | `MIT OR Apache-2.0` | DH | `license-apache-2.0`, `license-mit` |
| [winit 0.30.13](https://crates.io/crates/winit/0.30.13) | `Apache-2.0` | DH | `LICENSE` |
| [wit-bindgen 0.63.0](https://crates.io/crates/wit-bindgen/0.63.0) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | G | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wit-bindgen-core 0.63.0](https://crates.io/crates/wit-bindgen-core/0.63.0) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | G | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wit-bindgen-rust 0.63.0](https://crates.io/crates/wit-bindgen-rust/0.63.0) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | G | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wit-bindgen-rust-macro 0.63.0](https://crates.io/crates/wit-bindgen-rust-macro/0.63.0) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | G | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wit-component 0.258.3](https://crates.io/crates/wit-component/0.258.3) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | H | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wit-component 0.262.0](https://crates.io/crates/wit-component/0.262.0) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | GH | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wit-parser 0.258.3](https://crates.io/crates/wit-parser/0.258.3) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | H | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [wit-parser 0.262.0](https://crates.io/crates/wit-parser/0.262.0) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | GH | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` |
| [writeable 0.6.4](https://crates.io/crates/writeable/0.6.4) | `Unicode-3.0` | DH | `LICENSE` |
| [yoke 0.8.3](https://crates.io/crates/yoke/0.8.3) | `Unicode-3.0` | DH | `LICENSE` |
| [yoke-derive 0.8.4](https://crates.io/crates/yoke-derive/0.8.4) | `Unicode-3.0` | DH | `LICENSE` |
| [zerofrom 0.1.8](https://crates.io/crates/zerofrom/0.1.8) | `Unicode-3.0` | DH | `LICENSE` |
| [zerofrom-derive 0.1.8](https://crates.io/crates/zerofrom-derive/0.1.8) | `Unicode-3.0` | DH | `LICENSE` |
| [zeroize 1.9.1](https://crates.io/crates/zeroize/1.9.1) | `Apache-2.0 OR MIT` | DH | `LICENSE-APACHE`, `LICENSE-MIT` |
| [zerotrie 0.2.5](https://crates.io/crates/zerotrie/0.2.5) | `Unicode-3.0` | DH | `LICENSE` |
| [zerovec 0.11.8](https://crates.io/crates/zerovec/0.11.8) | `Unicode-3.0` | DH | `LICENSE` |
| [zerovec-derive 0.11.6](https://crates.io/crates/zerovec-derive/0.11.6) | `Unicode-3.0` | DH | `LICENSE` |
| [zlib-rs 0.6.8](https://crates.io/crates/zlib-rs/0.6.8) | `Zlib` | DH | `LICENSE` |
| [zmij 1.0.23](https://crates.io/crates/zmij/1.0.23) | `MIT` | DGH | `LICENSE-MIT` |
| [zune-core 0.5.3](https://crates.io/crates/zune-core/0.5.3) | `MIT OR Apache-2.0 OR Zlib` | DH | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-ZLIB` |
| [zune-jpeg 0.5.15](https://crates.io/crates/zune-jpeg/0.5.15) | `MIT OR Apache-2.0 OR Zlib` | DH | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-ZLIB` |
<!-- END GENERATED -->
