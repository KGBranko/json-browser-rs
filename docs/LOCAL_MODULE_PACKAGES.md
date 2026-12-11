# Versioned local module packages

This opt-in local format packages the existing EX1 calculation, EX2 native composition and EX4 custom drawing interfaces. The host authorizes one selected local JSON document, logical module ID and manifest path. JSON documents cannot choose executable paths or grant authority. Ordinary builds still reject experimental actions and do not compile Wasmtime.

| Build feature | Explicit launch configuration | Exact required interface |
| --- | --- | --- |
| `ex1` | `--ex1-package DOCUMENT MODULE_ID MANIFEST.json` | `json-browser:ex1/calculation@0.1.0` |
| `ex2` | `--ex2-package DOCUMENT MODULE_ID MANIFEST.json PARENT_ID LABEL_KEY COMPLETED_KEY` | `json-browser:ex2/composition@0.2.0` |
| `ex4` | `--ex4-package DOCUMENT MODULE_ID MANIFEST.json PARENT_ID LABEL_KEY COMPLETED_KEY` | `json-browser:ex4/drawing@0.1.0`, whose host contract additionally requires `json-browser:ex2/composition@0.2.0` |

The standalone EX3 host reuses this manifest format for [signed service providers](SIGNED_EX3_PROVIDERS.md), requiring `json-browser:ex3/task-service@0.1.0`. It has its own CLI and is not a browser launch mode.

EX2's mount parent and two existing scalar keys are host-selected; the manifest cannot change that mapping. EX2-only builds use the shared manifest validator without enabling the EX1 host/runtime dependency.

EX4 uses the same mappings and includes EX2 without enabling EX1. Its `required_interface` field is exactly the single drawing interface named above, with the exact composition contract implied by the host mode. No schema change or interface-version resolution is introduced. Both actual interfaces must be present with the expected signatures and no imports; declaring the drawing interface cannot bypass composition validation.

## Manifest version 1

The manifest is a UTF-8 JSON object without a byte order mark, at most 16 KiB. All six fields are required. Unknown and duplicate fields are rejected.

| Field | Contract |
| --- | --- |
| `schema_version` | Integer `1`. Unsupported schemas fail. |
| `module` | Exactly the logical module ID supplied in host launch configuration. The existing module-ID validation applies. |
| `version` | Release version `MAJOR.MINOR.PATCH`, three unsigned decimal `u64` components without leading zeros. Prerelease/build suffixes are outside this first format. |
| `required_interface` | Exactly the interface selected by the browser mode above or the standalone EX3 signed-provider contract. No version ranges or inferred compatibility. |
| `component` | A sibling filename ending in `.wasm`, using ASCII letters, digits, dots, underscores and hyphens, without an initial dot. No directory separators, absolute/network paths, URLs or alternate data streams. |
| `component_sha256` | Exactly 64 lowercase hexadecimal characters, the SHA-256 of the ordinary binary component bytes. |

For example, the following metadata is valid only after replacing the illustrative zero digest with the hash of `summary.wasm`:

```json
{
  "schema_version": 1,
  "module": "task-summary",
  "version": "1.0.0",
  "required_interface": "json-browser:ex1/calculation@0.1.0",
  "component": "summary.wasm",
  "component_sha256": "0000000000000000000000000000000000000000000000000000000000000000"
}
```

Package versions identify releases; they do not select dependencies, change permission or enforce upgrades. Compatible older versions can also be selected explicitly. WIT compatibility is an exact version plus actual component signature/import validation. A claimed interface string alone cannot make incompatible bytes executable.

## Headless package compatibility check

Package authors can run the same preflight without selecting an application or starting a browser window:

```powershell
. .\scripts\use-local-rust.ps1 # only for this checkout's optional local toolchain
cargo build --locked -p json-browser --all-features
& .\target\debug\json-browser.exe --check-package ex1 task-summary C:\path\package\module.json
$LASTEXITCODE
```

Use `ex2 task-status` or `ex4 task-status` for native composition or custom drawing. The module argument must match the manifest. Relative manifest paths resolve from the launching directory. Only local paths are accepted; URLs and network paths reject. The checker does not download, change or install anything, open application storage or create a browser grant. EX2/EX4 descriptions execute guest code during preflight with the existing limits; EX1 calculations and completion events are not invoked.

The syntax is `--check-package ex1|ex2|ex4 MODULE_ID MANIFEST.json`. Each mode requires its corresponding build feature; `--all-features` builds all three into one executable. An EX2-only build remains independent of EX1. Ordinary builds recognize the command but report unavailable features without creating a window.

| Exit code | Meaning | Output |
| --- | --- | --- |
| `0` | Package preflight passed | stdout: `Package preflight passed. Application bindings and behavior require separate validation.` |
| `1` | Manifest/component read, metadata, digest, actual WIT or description rejected | stderr: `Package check: ...` with the rejected rule; diagnostic bounded to 2,048 characters |
| `2` | Invalid syntax/mode/module/local path or unavailable build feature | stderr: command/path error or required feature |

Every mode applies the version-1 manifest rules above, verifies exact owned bytes, then compiles that same buffer. Required exports are checked for actual synchronous function types, not just their declared manifest names; all host imports are forbidden:

| Mode | Actual contract and bounded preflight |
| --- | --- |
| `ex1` | [calculation WIT](../experiments/ex1/guest/wit/summary.wit): `calculation@0.1.0`, `summarize(total:u32, completed:u32) -> result<string, calculation-error>`, where the error enum contains `invalid-counts`. Preflight does not initialize or call the guest. |
| `ex2` | [composition WIT](../experiments/ex2/guest/wit/status.wit): `composition@0.2.0`, `describe() -> string`, `request-completion(completed:bool) -> bool`. Execute and validate composition JSON in a fresh limited store. |
| `ex4` | Both composition above and [drawing WIT](../experiments/ex4/guest/wit/drawing.wit): `drawing@0.1.0`, `describe() -> string`. Validate both actual contracts before any initialization; obtain drawing and composition in separate fresh limited stores. Validate bounded drawing JSON and composition. |

EX2/EX4 each description uses the existing 100,000-fuel budget for guest initialization and execution, 64 KiB stack, two memories of at most 16 MiB each, two tables of at most 4,096 elements and eight instances. Both returned descriptions must fit 16 KiB; composition additionally limits nodes/depth and accepted primitives/slots/actions, while drawing limits dimensions, frames, commands and vertices as defined in the [format](JSON_FORMAT.md#experimental-ex4-custom-paint). Canonical lifting can allocate before the text-size check; compilation time and total process memory are not bounded by guest fuel.

A pass is **package preflight**, not full application conformance. The checker does not mount an Engine/View, validate the application's chosen parent/property mappings or exercise calculations/events/native behavior. In EX4, finding the drawing target in the mounted component and matching its initial frame still happen before browser candidate commit. A package can pass this command and fail those document-dependent checks. Exact interface versions are supported; package release versions are labels, not inferred compatibility, version ranges or an upgrade policy.

### Repeat the checker cases

The retained [CLI verifier](../scripts/verify-package-checker.ps1) uses independently compiled components and the production executable; it does not build either. With existing cached artifacts, run:

```powershell
.\scripts\verify-package-checker.ps1
```

If components are absent, generate them using the existing [EX1](../experiments/ex1/README.md), [C EX5](../experiments/ex5/README.md), [EX2](../experiments/ex2/README.md) and [EX4](../experiments/ex4/README.md) build/verification instructions first. Their prerequisites include the Rust Wasm target and, for C, the pinned WASI SDK/bindgen tools. Build the all-feature checker **after** those drivers, since they may overwrite `target/debug/json-browser.exe`. External author packages can be checked directly with the command above; the verifier also accepts `-Checker`, `-RustCalculation`, `-CCalculation`, `-Composition` and `-Drawing` component paths (absolute or relative to this repository).

Expect valid Rust/C calculation, composition and drawing packages to pass. Each malformed manifest, incompatible interface, altered component and matching-digest wrong actual contract must exit 1 with a specific error; repaired packages pass again. Invalid command/mode/remote path must exit 2. Expect `PASS 27 assertions checker_sha256=...`; the verifier checks the executable hash is unchanged and retains manifests, component copies and outputs under ignored `target/ex9-package-checker/<run>/`. This is an optional repeat of headless checks, with no native GUI acceptance implied.

## Load, execution and replacement

The existing background loader reads the selected application and validates its applicable declarations. It reads and validates the manifest, reads at most 8 MiB of ordinary binary component bytes, verifies the digest, and compiles/checks that same owned buffer. There is no file reopen between hashing and compilation. EX1 preflight does not initialize or invoke guests. EX2 checks the actual interface/imports first, then executes `describe` in a fresh limited store and validates its returned JSON before allocating any candidate runtime nodes. Description traps, fuel exhaustion, excessive output or forbidden composition reject the candidate. Compiled code, checked bytes and validated composition remain immutable for invocation.

EX4 checks both actual interfaces before either description or guest initialization. It obtains drawing/composition descriptions in separate fresh limited stores, then validates the complete mount and drawing attachment before live commit. Invalid display geometry, excessive commands/vertices/description bytes, a missing scoped button target or no frame matching its initial name reject the candidate. The host retains immutable drawing data with the checked module and uses the existing Vello backend for clipping/scale/frames/input/focus/semantics. No guest code runs during painting or ordinary property evaluation.

F5/Ctrl+R rereads the explicitly authorized package path. Change the sibling component and manifest together, then request reload. A complete compatible candidate commits the document, module and new generation together. Successful explicit reload prepares a fresh document/component instance and invalidates/cancels old work; it is not an in-place migration of application state. Existing selected persistence restores as usual. State updates within an instance preserve surviving runtime/Taffy IDs and exact actual-read subscriptions.

Malformed/missing manifests or components, unauthorized module IDs, unsupported schemas, incompatible interfaces, forbidden imports and digest mismatches fail before candidate commit. Invalid EX2 descriptions, mount parents or property mappings also fail before commit. The current document, edits, node IDs, grant, checked module and still-valid pending work survive. Existing title and stderr diagnostics explain failure. Later calculations/component events continue using the last committed module. A repaired package can be reloaded in the same process.

Each interface's existing single worker, no-backlog rule, fuel, memory/table/instance/stack/output limits, epoch interruption and deadline target apply unchanged. Successful navigation away revokes authorization for the session; Back does not restore it. Raw `--ex1-local`, `--ex2-local` and `--ex4-local` continue to reuse their original snapshots until restart. EX2 property changes do not execute guest code; events write only the selected completion boolean. Removing the component performs host-owned cleanup without depending on a guest callback; reload can mount a fresh instance.

## Boundary

The unsigned modes are local developer-selected integrity/compatibility proofs. Changing both the manifest and its digest can select different bytes at the selected path. A hash does not identify an author, enforce freshness or prevent rollback. The separate [signed EX1](SIGNED_EX1_PACKAGES.md) and [signed EX2](SIGNED_EX2_PACKAGES.md) modes authenticate the exact manifest to a host-pinned key before these same checks. They retain explicit local authorization and add no broader distribution/trust infrastructure. Filename checks are lexical; there is no filesystem sandbox or symlink-containment guarantee. Guest imports remain forbidden, so packages gain no filesystem/network/WASI capabilities.

Compilation remains non-cancellable on the existing loader thread; compiler time and whole-process memory remain outside guest limits. Remote fetching, registries, automatic updates, permission delegation, browser service integration and data migrations remain outside scope. The standalone EX3 host separately supports [signed provider packages](SIGNED_EX3_PROVIDERS.md). See the [EX6 evidence/manual checklist](planning/finished/ex6-local-packages/EX6-Versioned-Local-Packages.md), [EX7 native package evidence/manual checklist](planning/finished/ex7-native-packages/EX7-Native-Component-Packages.md), [EX8 drawing package evidence/manual checklist](planning/finished/ex8-drawing-packages/EX8-Custom-Drawing-Packages.md), [architecture](ARCHITECTURE.md) and [launch instructions](../README.md#versioned-local-module-packages).
