# Verification record

These are dated records of individual runs. Test counts, next-step statements, paths to disposable artifacts and uncommitted-work notes describe the revision tested at that time. They do not report current work or imply that old checks were repeated. The [planning index](planning/README.md) and [main roadmap](planning/JSON-Browser-Main-Plan-and-Roadmap.md) record the closed foundation through EX13 and the separate P1 preview workstream.

## Refreshed internal Windows preview - 2026-12-05

Built `json-browser-0.1.0-preview-54c5da1-windows-x86_64-gnu.zip` from clean commit `54c5da1540b19b7d36ff3ca6263a02ae4bad2e68` with `python scripts/build-windows-preview.py --offline`. The default Windows GNU release archive is 12,707,039 bytes. ZIP SHA-256 `3562a0e189475f0beb111bc7cf874cc2122b0d212c80a8b111fd3f2b4c2f9b8e`. Executable SHA-256 `46f867d9e31717d185f5370e8602f0826d4b33d19a2aaf258a577d63e0be91fb`.

The ZIP matched its companion checksum. All 424 entries in SHA256SUMS matched the extracted files, and the executable matched both BUILD-INFO and the release build output. The extracted CLI validated all nine bundled example documents. All 25 local documentation links resolved.

The extracted release saved and renamed a journal bookmark, reopened it from Hello after a process restart, and removed it. In the packaged textarea example, forward and backward mouse drags selected the same multiline range. Typing replaced that range and Ctrl+Z restored the text and selection. These native checks used a disposable profile on the development PC. Copy retains its earlier isolated clipboard evidence. [Archive guide and optional repeat](preview/README.md)

## P1 developer preview closure - 2026-12-05

Reviewed the evidence for P1.1 through P1.9 against the [acceptance register](planning/Developer-Preview-Plan.md#acceptance-register-and-manual-handoff). All nine items were covered, including the accepted scope revisions for B1 and B4. The developer preview closed on that basis.

## Windows preview and native Linux verification - 2026-12-05

The [Windows trial](planning/finished/p1-developer-preview/P1.7-Windows-Preview.md) closed with the recorded second-PC observations and agent-run checks. The [Linux D1 record](planning/finished/p1-developer-preview/P1.9-Linux-Verification.md) covers the default build, 185 passing tests and native Xfce/Xorg and Orca checks on Ubuntu 24.04.5.

## P1.8 component runtime implementation - 2026-10-23

The [runtime evidence and manual handoff](planning/finished/p1-developer-preview/P1.8-Component-Implementation.md)
record the selected optional-feature implementation on baseline `7c3fa5a` plus
uncommitted changes: a common typed host, trusted mounts and effects, independent
ratings, generated numeric progress, explicit targeted replacement and cleanup.
Default dependency isolation and existing EX interfaces remain intact.

Workspace format, default/all-feature all-target Clippy and builds passed;
default tests passed 185 with one existing ignored, all-feature tests passed 239
with three existing ignored. Excluded hosts, actual isolated guest builds and
execution, dependency notices and example grammar validation passed. A final
UTF-8 diagnostic byte-limit repair received focused host checks, actual guest
proof and browser build/native follow-up; full suites were not repeated for it.

Observed Windows interaction covered pointer/keyboard state, retained edits,
property-driven drawing, rejected/valid replacement, generic remove/remount,
narrow clipping, disabled replacement and grant revocation through navigation.
Narrator speech recap supplied actual rating text; UI Automation/headless range
checks are separate and physical audio was not audited. Final executable/guest
hashes and exact limits are in the linked record. Local runtime acceptance is
complete; independent-author reproduction and C1 remain pending. P1.7's separate
Windows/human trial remains pending, P1.9 unstarted and parent P1 open. No further
batch was started and the existing P1.7 archive was not rebuilt.

## P1.8 component contract checkpoint - 2026-10-22

The [contract checkpoint](planning/finished/p1-developer-preview/P1.8-Component-Contract.md)
records the documentation-only first P1.8 sub-batch on baseline `536f7c9`. The
[specification and WIT](COMPONENT_PILOT.md) define typed properties/events, two
independent ratings and property-driven progress drawing, stable mounted topology,
checked effects, targeted replacement/cleanup and concrete resource limits. The
pilot runtime, feature and commands are unimplemented; C1, independent authorship
and parent P1 remain pending. P1.7's separate Windows/human trial is unaffected.

The installed wit-bindgen 0.63.0 parsed/type-checked the actual WIT by generating
C bindings and component-type metadata into ignored target output. Markdown,
embedded JSON, local links/anchors and diff checks passed. No application checks
or native GUI observations were repeated and no existing preview was rebuilt.
No manual tests are needed for this contract-only change.

## P1.7 Windows preview preparation - 2026-10-22

The [P1.7 record and required B4 handoff](planning/finished/p1-developer-preview/P1.7-Windows-Preview.md) records a locally verified internal default Windows x64 GNU release archive on baseline `f7d2629` plus uncommitted packaging changes. It includes nine examples, task assets, the reference API, portable instructions, build/source/executable identity, ZIP/per-file hashes, 203 dependency notice inventories and separate runtime notices. Missing upstream texts are pinned and hash/revision checked; direct native imports are reviewed Windows system DLL/API-set names. The shared source inventory remains unchanged at 289 package/version pairs. The archive is unsigned and unuploaded; separate Windows/human acceptance is pending.

Required workspace formatting, all-target Clippy, 178 tests (one existing ignored fixture), build, notice-generator check, release build and archive checks passed. An exposed Windows HTTP-test race was fixed by setting the accepted fixture socket to blocking mode before its bounded read; no production engine/protocol/browser behavior changed. The final ZIP has 424 verified file hashes and 25 valid shipped local links/anchors. Nine actual-executable JSON validations and malformed/remote rejection cases passed without Cargo/Rust tools in child PATH or storage creation. Python syntax and documentation/local links/diff checks passed.

Native observation of the extracted release outside the checkout covered counter actions/edit/reload, invalid-property diagnostics preserving live Count 12, repaired reload, journal title editing/scrolling/restart persistence, packaged images and actual API GET/POST acknowledgements. Children used only System32 in PATH and dedicated state; the existing build machine is not labeled clean. The final executable SHA-256 matches that observed release exactly. Test processes were closed and the owned Temp extraction removed. The ZIP hash and precise remaining human/OS observations are in the linked record. P1.7 is verification pending, P1 stays open, P1.8/P1.9 are unstarted and hosted CI remains deferred.

## P1.6 explicit local API development - 2026-10-21

The [P1.6 evidence and optional manual repeat](planning/finished/p1-developer-preview/P1.6-Local-API.md) records implementation and Windows B3 acceptance on baseline `640edd5` plus uncommitted changes. The ordinary default browser accepts an explicit `--dev-loopback URL` launch for one literal HTTP loopback origin, activating only after the starting candidate commits. Relative document/image/API requests retain existing limits and exact-origin checks through separate clients. Failure preserves active authority; successful departure revokes it, including for history. Development status uses the existing browser JSON Engine/View. Storage isolates development scheme/address/port/path and never saves a grant; query handling matches HTTPS. No protocol, engine, dependency, lockfile or extension-contract change was needed.

Workspace format, default/all-feature all-target Clippy, 178 default tests (one existing ignored native fixture), 230 all-feature tests (three existing ignored native fixtures) and both builds passed on Windows GNU Rust 1.99.0. Six regressions add lifecycle/source/storage-policy, real production-client HTTP bounds and actual-executable launch rejection. Restricted socket error 10013 was resolved by repeating with normal local access. Native default-browser observation against the existing Python 3.11.4 reference API covered images, GET/POST, edits, help/Back/refresh, outage/recovery, failed navigation preserving the app, local departure/revoked Back and restart persistence with an identical executable hash. Initial failure, alternate-origin isolation and stale races remain controlled headless evidence; live IPv6, other platforms and reader speech were not checked. Documentation/local links and example validation passed. B3 has no required task remaining; P1 stays open, P1.7-P1.9 are unstarted and hosted CI stays deferred.

## P1.5 application authoring and validation - 2026-10-20

The [P1.5 evidence and optional manual repeat](planning/finished/p1-developer-preview/P1.5-Application-Authoring.md) records implementation and Windows B2 acceptance on baseline `004285c` plus these uncommitted changes. `--validate FILE` reuses local protocol parsing before Engine, window, storage, worker or guest startup, with documented 0/1/2 exits. The first-application tutorial covers fresh-directory copy, state/action edits, explicit reload and error recovery. A self-contained reading journal uses existing keyed records, editable titles/notes, finished/filter controls and selected books persistence. No dependency, lockfile, engine/protocol or extension contract changed.

Workspace format, default/all-feature all-target Clippy, 172 default tests (one existing ignored native fixture), 224 all-feature tests (three existing ignored native fixtures) and both builds passed on Windows GNU Rust 1.99.0. Five new executable CLI/example tests cover source/argument/content failures, no startup/storage, unauthorized-module grammar boundaries, the actual tutorial JSON and journal edits/filter/identity/selected persistence. After adding visible journal text captions during native review, those five tests were repeated under both feature configurations and passed.

The unchanged default executable was observed from a fresh author directory: counter creation, Add one, saved count/action changes, explicit reload to Add two, exit-1 root/child diagnostic and failed-reload preservation, repaired recovery, then journal creation/title/note/finished/filter and a real process restart. Selected books survived; session draft/filter reset. Keyed removal and multiline LF assertions are headless; reset reuses the existing M12 path. No new reader, other-platform, release or human usability acceptance is claimed. B2 is complete; manual repeats are optional, P1.7's human trial remains separate, hosted CI stays deferred and P1.6-P1.9 remain unstarted.

## P1.4 hosted CI deferral and local-scope closure - 2026-10-20

Branko explicitly requested deferring hosted CI and updating the plan. The [P1.4 record](planning/finished/p1-developer-preview/P1.4-Contributor-Foundation.md) now records B1 acceptance within revised local scope, using the previously passed local checks and review. Hosted MSVC/Linux execution and clean hosted runner reproduction remain unperformed; they are deferred rather than reported as passed. The prepared workflow now has only `workflow_dispatch`, so pushes and pull requests do not start hosted runs. P1.7's clean Windows newcomer trial, public security-form enablement and archive inspection, and P1.9's native Linux acceptance remain separate requirements. P1.1-P1.4 are finished within their recorded scopes; parent P1 stays open and no next batch is selected.

This follow-up changes planning/contributor documentation and workflow triggers only. Markdown/local links, diff checks and workflow linting were checked; unchanged application tests/builds and native GUI checks were not repeated. No manual tests are needed for this change because it changes no runtime behavior and hosted execution is explicitly deferred. The original local-check results below remain dated evidence.

## P1.4 contributor foundation and local CI validation - 2026-10-20

The [P1.4 record](planning/finished/p1-developer-preview/P1.4-Contributor-Foundation.md) covers baseline `094e52c` plus these uncommitted changes. Branko selected MIT OR Apache-2.0 and private GitHub vulnerability reporting. Both license texts and all 13 package declarations agree. Rust is pinned to 1.99.0. Contributor/security guidance distinguishes application authors, experimental guests and source forks. Four read-only CI jobs cover Windows default/optional browser, excluded hosts/Rust guests and Linux protocol/engine. No runtime source, dependency version or lockfile changed.

On local Windows GNU Rust 1.99.0, format/default/all-feature Clippy/tests/build passed (167/219 workspace tests; 1/3 existing native fixtures ignored), as did individual browser feature checks, five excluded host workspaces (33 tests) and five Rust guest workspaces (3 native unit tests and 15 Wasm build/lint configurations). Actionlint 1.7.12 and Windows shell syntax checks passed. The deterministic 289-package notice inventory separates the 203-package default Windows graph from optional additions, names packaged/custom notices and flags 20 packages needing upstream texts for P1.7 packaging. Its check mode rejected a stale temporary inventory without rewriting it. Runtime GUI tests were not repeated because no runtime behavior changed.

B1 remains verification pending: the private GitHub repository had zero Actions runs, and this local workflow has not been pushed. Local GNU results do not prove hosted MSVC/Linux or clean-user setup. The chosen security form requires enablement when the repository is public, before P1.7 public distribution; visibility was not changed. Parent P1 remains open and P1.5-P1.9 are unstarted.

## P1.3 visible loading and errors - 2026-10-20

The [P1.3 evidence and optional manual repeat](planning/finished/p1-developer-preview/P1.3-Load-Feedback.md) records implementation and Windows A3 acceptance on baseline `2ec851b` plus these uncommitted changes. A bounded browser-owned status area reuses persistent JSON controls, distinguishes attempted/live sources, explicitly copies details and dismisses without changing application data. Polite accessible status retains focus, and current load IDs reject obsolete feedback, including after a newer rejected source. Invalid local CLI startup and unrelated diagnostic channels retain their boundaries. No dependency, protocol or engine change was added.

Final-source formatting, default/all-feature all-target Clippy, 167 default tests (one existing ignored native fixture), 219 all-feature tests (three existing ignored native fixtures) and both builds passed on Windows GNU with normal local sockets. Five new tests cover preservation, copy/failure, stale ownership, recovery, Unicode/width bounds and accessible focus/cleanup. Native observation covered malformed JSON, policy rejection, controlled DNS failure, visible Loading, preserved Grace edits, keyboard Copy details verified through native paste, Dismiss, repaired-file recovery and Narrator Speech recap. A final redraw fix was followed by the full checks and a targeted final-artifact native error/dismiss/recovery repeat; the record distinguishes artifact hashes and reader/clipboard evidence. Documentation/309 local links and diff checks passed. Stale-result and narrow-width invariants remain headless; other platforms/readers and physical audio output are unverified. A3 has no remaining required task; manual repeats are optional. Parent P1 remains open; P1.4-P1.9 remain unstarted.

## P1.2 native file opening - 2026-10-20

The [P1.2 evidence and optional manual repeat](planning/finished/p1-developer-preview/P1.2-Open-Local-File.md) records implementation and Windows A2 acceptance on baseline `024a938` plus these uncommitted changes. Open/Ctrl+O uses pinned `rfd` 0.17.2, one parented native picker thread and the existing event-loop/source/navigation path. Matching dialog/load/document identity gates reject stale results after newer loads, committed replacement or shutdown. Cancellation and rejected files preserve the live app and history. No document capability, protocol/engine change or extension authority is added.

Workspace format, default/all-feature all-target Clippy, 162 default tests (one existing ignored native fixture), 214 all-feature tests (three existing ignored native fixtures) and both builds passed on Windows GNU with normal local socket access. Five new tests cover preservation, real Unicode/space paths, history, duplicate/stale/shutdown results, shortcut handling, narrow geometry and HTTPS/local authority. Native default-browser observation covered Open and Ctrl+O from an editor, a Unicode/space path, Grace edits surviving cancellation/rejection, existing error diagnostics and Back/Forward recovery. Stale-result and remote-source authority checks remain headless evidence; other platforms and native concurrent close races are unverified. `rfd` does not distinguish backend failure from cancellation in its Option result. A2 has no remaining acceptance task; the linked manual repeats are optional. Parent P1 remains open and P1.3-P1.9 are unstarted.

## P1.1 document scrolling - 2026-10-20

The [P1.1 evidence and optional manual repeat](planning/finished/p1-developer-preview/P1.1-Document-Scrolling.md) records implementation and Windows A1 acceptance on baseline `0975259` plus these uncommitted changes. A fixed 16 logical pixel gutter contains a proportional draggable scrollbar. Track/page keys move 90% of the viewport; editor/select Home/End and open-popup input retain precedence. Scrolling reuses View offsets and cached geometry through the existing renderer, cancels held activation and exposes accessible range/actions. Protocol and engine are unchanged.

Workspace format, default/all-feature all-target Clippy, 157 default tests (one existing ignored fixture), 209 all-feature tests (three existing ignored fixtures), and both builds passed on Rust 1.99.0 Windows GNU. The existing loopback tests required normal local socket access. Headless tests cover identity/evaluation/layout/shaping invariants, DPI geometry/painting, cancellation and numeric accessibility actions. Native default-browser observation covered drag/track/wheel/page/boundary keys, maximize/restore, tail-removal clamping, editor/select precedence, inspector values/hiding and Narrator-driven scroll-to-view with an actual Speech recap announcement. Direct numeric setting through the helper was unavailable; numeric dispatch remains headless evidence. Other platforms/readers and physical audio output are unverified. Manual repeat steps are linked above and optional; no P1.1 acceptance remains pending. Parent P1 remains open and no subsequent batch is selected.

## Documentation reconciliation - 2026-10-20

Reviewed clean baseline `e7276a5` against the current planning tree, milestone completion/acceptance records, workspace/feature manifests and relevant protocol, browser and shared package-verifier source. All selected plans already reside in `planning/finished/`; none required moving. Empty workstream directories left under `active/` and `verification/` were removed. Archived EX records now carry the same historical-status notice as the earlier milestones, without changing their recorded results.

The architecture guide now starts with crate boundaries and the core runtime, followed by application features and extension/package contracts. Current descriptions of editing, navigation/persistence, module execution and shared signature verification were reconciled with source; EX12 has its own section. The format guide names document version 1, experiment guidance no longer presents completed stages as unselected, and README distinguishes the recorded temporary public HTTPS acceptance from production deployment. The planning index uses one workstream evidence table instead of repeating its details in prose.

Validation passed: UTF-8 and fenced Markdown across 67 files; heading/table structure in the 26 changed documents; 637 local links including 90 heading anchors; unchanged evidence bodies in all 18 relabeled records and the historical verification log; and `git diff --check`. This is a documentation/source review, not a fresh runtime audit. No application tests, builds or native GUI checks were rerun; their earlier results remain dated below. No implementation or acceptance scope was reopened. No manual tests are needed for this documentation-only change.

## EX13 signed local EX3 providers - 2026-10-20

The [EX13 evidence and optional CLI repeat](planning/finished/ex13-signed-services/EX13-Signed-EX3-Providers.md) closes the selected standalone local headless Windows slice on baseline `8e7fd96` plus these uncommitted changes. A small excluded library shares the existing exact-manifest/SHA256/Ed25519 verifier with browser EX1/EX2/EX4. EX3 pins local provider paths/module/key, authenticates before compilation, checks exact service WIT/imports and commits only compatible candidates. Its standalone checker and synchronous signed reload session preserve EX3's authority/resource contracts; browser service integration remains separate.

Workspace formatting, default/all-feature all-target Clippy, 150 default tests (one ignored native fixture), 202 all-feature tests (three ignored native fixtures), default/all-feature builds and individual browser EX1/EX2/EX4 Clippy passed. Shared-library fmt/Clippy/test/build and EX3 fmt/Clippy/eight tests/build passed. The original isolated EX3 guest driver passed; final-host raw A/B and provider/consumer fault/recovery commands passed again. The signed verifier passed 26 checker and 47 live-session assertions on one unchanged EX3 host/consumer, including B preservation after every rejected reload, typed errors, runtime faults and repair. Browser regressions passed 19 signed EX1, 16 signed EX2, 17 signed EX4 and 27 unsigned checker cases. Shared verifier extraction preserves the original code logic exactly; default browser dependency trees exclude it and extension hosts, while EX3 excludes browser/engine/protocol. Existing storage/loopback/MSYS checks ran with normal access. PowerShell syntax, Markdown/local links and diff checks passed. No native GUI was required or claimed; no manual tests remain necessary for this headless scope. Changes remain uncommitted.

## EX12 signed local EX4 packages - 2026-10-20

The [EX12 evidence and optional manual repeat](planning/finished/ex12-signed-drawing/EX12-Signed-EX4-Packages.md) closes the selected local opt-in EX4/Windows slice on baseline `4ddfe39` plus these uncommitted changes. Signed drawing launch/checker modes reuse exact-manifest Ed25519 authentication and host-pinned keys before compilation, both actual contracts and bounded descriptions, followed by existing transactional attachment. No engine/protocol/renderer/schema/dependency changes were required.

Formatting, default/all-feature all-target Clippy, 150 default tests (one existing ignored native fixture), 202 all-feature tests (three existing ignored native fixtures), default/all-feature builds and individual EX1/EX2/EX4 Clippy/builds passed. Three new signed EX4 tests also passed EX4-only. One unchanged EX4-only executable passed 17 OpenSSL-signed checker assertions and observed native seal/diamond replacement, keyboard/focus/disabled semantics, rejection preserving edits/counter/events, repair and removal/remount. The all-feature checker passed 16 signed EX2, 19 signed EX1 and 27 unsigned regressions. Full tests/OpenSSL required normal access to existing storage/loopback/MSYS fixtures after sandbox failures; all reruns passed. EX4 excludes EX1; Cargo.lock is unchanged. Markdown/local links, PowerShell syntax and diff checks passed. No new Narrator/other-platform, remote distribution, key lifecycle or hostile-code guarantee is claimed. The native window was closed; changes remain uncommitted.

## EX11 signed local EX2 packages - 2026-10-20

The [EX11 evidence and optional manual repeat](planning/finished/ex11-signed-native/EX11-Signed-EX2-Packages.md) closes the selected local opt-in EX2/Windows slice on baseline `14f363d` plus these uncommitted changes. `--ex2-signed-package` and `--check-signed-package ex2` share EX10 authentication through `verified_signed_bytes`, validating exact manifest/signature/component bytes before actual WIT and bounded guest descriptions. The key/module/mappings remain host-selected. Existing candidate commit, properties/events/focus/semantics, local authorization and execution limits remain unchanged; signed EX4 stays unselected.

Formatting, default/all-feature all-target Clippy, 150 default tests (one existing ignored native fixture), 199 all-feature tests (three existing ignored native fixtures), default/all-feature builds and individual EX1/EX2/EX4 Clippy/builds passed. Four new EX2 signed tests passed in EX2-only and all-feature configurations. The unchanged EX2-only production checker/browser passed 16 OpenSSL-signed CLI cases and native A/B/properties/keyboard/semantics, unsigned/wrong-signer/altered-manifest/changed-component rejection preserving edits/counter/events, repair and removal/remount. The final all-feature executable passed 19 signed EX1 and 27 unsigned checker regression cases. EX2/EX4 dependency trees exclude EX1; Cargo.lock has no changes. PowerShell syntax, Markdown/local links and diff checks passed. No new Narrator/other-platform or broader distribution claim is made. The native test window was closed; changes remain uncommitted.

## EX10 signed local EX1 packages - 2026-10-20

The [EX10 evidence and optional manual repeat](planning/finished/ex10-signed-packages/EX10-Signed-EX1-Packages.md) closes the selected local opt-in EX1/Windows slice on baseline `96cd05f` plus these uncommitted changes. `--ex1-signed-package` and `--check-signed-package ex1` pin a host-selected public key and share bounded exact-manifest Ed25519 authentication before existing metadata/digest/actual WIT preparation. Authenticated manifest/component buffers are not reopened between verification and use. Existing unsigned modes, local grants, transactional replacement and execution limits remain in force.

Formatting, default/all-feature all-target Clippy, 150 default tests (one existing ignored native fixture), 195 all-feature tests (three existing ignored native fixtures), default/all-feature builds and individual EX1/EX2/EX4 Clippy/builds passed. Four focused signed tests and existing regressions passed. The OpenSSL-signed production checker verifier passed 19 cases; all 27 unsigned checker regression cases passed. Native signed A/B, missing/another-signer/altered-manifest/changed-component rejection preserving note/counts/summary, continued B execution and signed A repair passed on one unchanged hashed EX1-only browser. The test window was closed afterward. PowerShell syntax, Markdown/local links and diff checks passed. No new Narrator/other-platform, key lifecycle, remote/public distribution or hostile-resource-isolation claim is made. Changes remain uncommitted and no later slice was started.

## EX9 local package compatibility checker - 2026-10-20

The [EX9 evidence and optional CLI repeat](planning/finished/ex9-package-checker/EX9-Package-Compatibility-Checker.md) closes the selected local headless Windows slice on baseline `6074add` plus these uncommitted changes. `--check-package ex1|ex2|ex4 MODULE_ID MANIFEST.json` runs shared manifest/digest/actual WIT and applicable bounded description preflight before browser startup. Exit codes 0/1/2 distinguish success, package rejection and command/feature errors. EX2/EX4 browser preparation uses the same extracted function; application mount/drawing attachment and native acceptance remain separate.

Formatting, default/all-feature all-target Clippy, 150 default tests (one existing ignored native fixture), 191 all-feature tests (three existing ignored native fixtures), default/all-feature builds and individual EX1/EX2/EX4 Clippy/builds passed. Full suites passed outside the sandbox after storage/loopback restrictions affected the initial run. Five focused checker tests and existing package/browser regressions passed. Individual feature/default executables gave expected success/unavailable exits; EX2/EX4 dependency trees exclude EX1. The retained verifier passed 27 CLI assertions on one unchanged hashed production checker using independently compiled Rust/C/EX2/EX4 artifacts, including invalid manifests/interfaces/bytes/actual contracts and repaired recovery. PowerShell syntax, Markdown/local links and diff checks passed. No new native GUI observation was needed or performed; no untrusted distribution, full application conformance or human authoring-usability claim is made.

## EX8 packaged custom drawing - 2026-10-20

The [EX8 evidence and optional manual repeat](planning/finished/ex8-drawing-packages/EX8-Custom-Drawing-Packages.md) closes the selected local opt-in EX4/Windows package slice on baseline `36bf399` plus these uncommitted changes. `--ex4-package` uses the existing manifest/local grant/SHA-256 checks and EX4 runtime. Both actual composition/drawing contracts are checked before initialization or descriptions. Complete candidate drawing attachment precedes transactional replacement; failed candidates preserve live paint, state, authority and valid events. Raw modes, renderer and execution limits remain unchanged.

Formatting, default/all-feature all-target Clippy, 148 default tests (one existing ignored fixture), 186 all-feature tests (three existing ignored fixtures), default/all-feature builds and EX2-only/EX4-only Clippy/builds passed. The EX4-only normal dependency tree excludes EX1. Five new package/paint cases cover contract-before-initialization, verified-byte replacement, rejection/pending-event/pixel preservation, 2x clipping/hit targeting, stable Taffy IDs and cleanup. Native seal/diamond replacement, pointer/Space/Tab/focus/disabled semantics, scrolled viewport clipping, incompatible interface/changed bytes/matching-digest invalid target, preserved edits/counter, continued B interaction and repair/removal/remount passed on one unchanged hashed EX4-only browser. No new Narrator/physical-DPI/other-platform observations are claimed. Markdown/local links and diff checks passed. Excluded host/guest sources were unchanged; no later implementation or commit was started.

## EX7 packaged native components - 2026-10-20

The [EX7 evidence and optional manual repeat](planning/finished/ex7-native-packages/EX7-Native-Component-Packages.md) closes the selected local opt-in EX2/Windows package slice on baseline `ad66ad1` plus these uncommitted changes. The shared manifest validator checks exact identity/interface/SHA-256 and returns owned bytes. EX2 preflights the actual no-import contract and bounded description, then uses its existing transactional Engine/View/mount commit. Failed candidates preserve live state, mount, edits, authority and valid pending events. Raw EX1/EX2/EX4 snapshot behavior and existing worker limits/cleanup remain.

Formatting, default/all-feature all-target Clippy, 148 default tests (one existing ignored fixture), 181 all-feature tests (three existing ignored fixtures), default/all-feature builds, EX2-only Clippy/build and five focused EX2 package/view tests passed. The EX2-only dependency tree excludes the EX1 host. Native A/B replacement, label/disabled properties, pointer/Space/Tab interaction, native Button roles/names/states, incompatible-interface/SHA256 rejection preserving edits/counter, continued B events, repair and removal/remount passed on one unchanged hashed EX2-only browser. Actual Narrator output and other platforms were not observed for this slice. Markdown/local links and diff checks passed. Excluded host/guest sources were unchanged; no broad distribution, subsequent implementation or commit was started.

## EX6 versioned local packages - 2026-10-20

The [EX6 evidence and optional manual repeat](planning/finished/ex6-local-packages/EX6-Versioned-Local-Packages.md) closes the selected local opt-in EX1/Windows package slice on baseline `9c5e415` plus these uncommitted changes. A strict bounded manifest declares module/release/interface/component/digest. Preflight validates actual WIT/imports and compiles the same bytes hashed before execution. Explicit package reload commits document/module together; rejected candidates preserve the running application, edits, grant and valid pending work. Existing local authorization and execution budgets remain in use.

Formatting, default/all-feature all-target Clippy, 148 default tests (one existing ignored fixture), 176 all-feature tests (three existing ignored fixtures), default/opt-in builds and the changed excluded EX1 host's checks (nine tests) passed. Full tests passed outside the sandbox after initial storage/loopback fixture failures. Five focused package tests cover conformance, integrity, actual contract checks, immutable bytes, A/B replacement and rejection/recovery. Observed native A/B reload, incompatible manifest, SHA256 mismatch, preserved edits, continued B execution and repaired A recovery passed on one unchanged hashed browser/process. Markdown/local links and diff checks passed. Broader distribution, other interfaces and platforms remain outside this bounded proof.

## EX5b independent-agent acceptance - 2026-10-20

The [EX5b record](planning/finished/ex5-language-interop/EX5b-Acceptance.md) accepts the selected technical agent scope on baseline `51c26ec` plus these additions. A fresh-context author implemented A/B guests from the handoff/WIT/generated header; 26 executable cases passed on the unchanged host. Reviewer rebuild from retained source produced identical component hashes and another 26 passing cases. Raw outputs, exits, source hashes and provenance are retained. Automatically supplied high-level project context was disclosed; no memory-file or reference-source reads were reported. This is not a memory-free/OS-isolated run or human developer usability evidence.

Required workspace formatting, all-target Clippy, 148 tests (one existing manual fixture ignored) and build passed. C builds deny warnings; no native GUI change/check was required. The [retained guest README](../experiments/ex5/independent-guest/README.md) provides optional repeats. Human usability and distribution remain deferred; no further user acceptance task is required for EX5b. Earlier EX5a entries below retain their dated pre-EX5b status.

## EX5a C guest interoperability - 2026-10-20

The [EX5a evidence](planning/finished/ex5-language-interop/EX5a-C-Guest.md) records 35 real headless assertions on baseline `9c003f6` plus the uncommitted additions. Generated C bindings implement the unchanged EX1 interface: zero imports, Rust/C parity for edge values and typed errors, compatible C replacement on one hashed unchanged host, 100 fresh stores, trap/fuel/memory/output failures and an isolated guest-only build passed. No native GUI check was required or performed; independent-author reproduction remains unperformed.

Workspace formatting, all-target Clippy with warnings denied, 148 default tests (one existing manual fixture ignored) and build passed. Existing loopback TLS tests stalled in the network sandbox; the interrupted run was replaced by a passing run outside it. C variants compile with warnings denied. The [README](../experiments/ex5/README.md) provides pinned setup and optional repeat instructions. Broader interoperability and distribution remain deferred.

## EX4 bounded custom drawing and Windows acceptance - 2026-10-18

The [EX4 acceptance record and manual repeats](planning/finished/ex4-custom-drawing/EX4-Acceptance.md) records the selected proof on HEAD `298b71e` plus uncommitted changes. Independent guests supply bounded rectangle/circle/polygon frames for one host-owned semantic button. The optional `ex4` feature reuses EX2 composition/events/grants/snapshots/workers, validates both interfaces before guest initialization and prepares drawing attachment/dimensions before candidate commit. Painting uses the existing Vello CPU context with mandatory surface/viewport clips and restored transforms, without guest calls, hidden state reads or runtime-tree replacement. Cleanup releases the attachment with focus/presentation/semantics.

Formatting, default/all-feature all-target Clippy with warnings denied, **148 default tests (one manual fixture ignored)**, **171 all-feature tests (three manual fixtures ignored)**, default/all-feature/EX4 native builds and EX2-only compile passed offline. EX2 host formatting/Clippy/**twelve tests**, EX4 host formatting/Clippy/**four tests**/build, guest formatting/all-target/all-feature Wasm Clippy/native test command (zero unit cases) and the isolated real A/B driver passed. Two new browser regressions verify frame pixels/stable IDs/no-ops/scaled hits/cleanup/atomic target rejection. Pixel tests verify surface and viewport clipping at scale 1/2 and disabled/focus/fallback behavior; an initially clipped focus ring was corrected before acceptance.

Observed Windows A/B used one unchanged hashed EX4-only browser. Pointer/Enter/Space, Tab/Shift+Tab/inside focus outline, hidden/disabled controls, 473-pixel narrow layout/scroll targeting/outside-surface rejection, semantic Button names/states, failed navigation/malformed reload/recovery, removal/remount/counter survival and help/Back revocation passed. The ignored native fixture, configured for EX4, removed the control while it owned focus, asserted cleared focus/released drawing data, republished semantics and exited successfully. Inspector evidence is distinct from actual reader output, which was not exercised for EX4. The local EX4 plan is complete within its declared boundary; distribution/interoperability and production/release readiness remain separate. No commit or later work was started.

## EX3 independently replaceable services - 2026-10-18

The [EX3 evidence and optional CLI repeat instructions](planning/finished/ex3-replaceable-services/EX3-Service-Replacement-Evidence.md) records the selected synchronous headless proof on HEAD `6c975e8` plus uncommitted EX3 changes. An independently built consumer imports the exact versioned single-function task service from a separately loaded provider. The typed host adapter forwards only two counts and a bounded string/typed error through separate fresh stores; the summary algorithm remains in provider Wasm. One process reloaded compatible provider A/B with unchanged hashed host and consumer artifacts. Exact interface/signature/import checks prevent implicit administrative/host capability delegation; provider imports are forbidden. Failed preflight preserves the selected provider. One delegated call per consumer invocation bounds combined guest fuel; real traps, fuel exhaustion, oversized results and quota failures recover through fresh stores.

Workspace formatting, default all-target Clippy with warnings denied, **148 tests (one existing manual fixture ignored)** and build passed offline. EX3 host formatting/Clippy/**four tests**/build, consumer/provider formatting and all-target/all-feature Wasm Clippy, native unit commands (zero consumer cases; one provider case), isolated release component builds, emitted interface inspection and full A/B/failure driver passed. The default normal dependency tree excludes optional Wasmtime hosts; the root lockfile and all browser/protocol/engine sources are unchanged. Existing EX1/EX2 feature matrices were not rerun. No manual tests are needed for this headless-only change; the experiment guide supplies optional exact repeat commands and expected results. EX3 is complete within its standalone local boundary and moved to `finished/`; EX4 remains planned and unselected. Native GUI, actual privileged providers, browser integration, distribution/hardening and stable SDK compatibility are not claimed. No commit was made.

## EX2c native integration and acceptance - 2026-10-18

The [EX2c evidence and manual checklist](planning/finished/ex2-native-components/EX2c-Native-Integration.md) records the selected local opt-in browser integration on HEAD `18daf64aba2df0ce772f899be1200713ea70fb45` plus the uncommitted EX2c diff. Explicit source/module/property grants, immutable snapshots, background transactional mounting, one occupied worker with fuel/epoch cancellation/deadline and navigation revocation preserve the existing engine/native paths. Failed candidates preserve live state and requests; successful replacement/removal rejects old effects. Default normal dependencies exclude the optional EX2 host/Wasmtime; the root lock adds only the local package/edge, with existing third-party versions unchanged.

Formatting, default/all-feature Clippy with warnings denied, **148 default tests (one manual fixture ignored)**, **169 all-feature tests (three manual fixtures ignored)**, default/all-feature/EX2 builds, excluded host formatting/Clippy/**twelve tests**/build, guest formatting/Wasm Clippy/native test command (zero cases), isolated real A/B driver and default dependency isolation passed. Six new browser regressions and one host interruption regression cover authorization/atomicity, snapshot/stale/worker/cleanup and epoch phases. One ignored EX2 native focused-removal fixture was explicitly exercised and passed.

Observed Windows production A/B sessions used one unchanged hashed EX2-only browser. Property updates, repeated pointer/Enter/Space activation, Tab/Shift+Tab, hidden/disabled behavior, narrow resize/scroll targeting and focus reveal, failed navigation/malformed reload/recovery, removal/remount and help/Back grant revocation passed. UI Automation exposed the guest Button/current names; actual Narrator phrases copied through its own command were `Complete task, button,` and `Reopen task, button,`. The separate native fixture removed the guest while it owned focus, asserted cleared focus and republished semantics, and visibly removed its controls/accessibility entries. The parent plan and indexes now close EX2 within the local opt-in Windows boundary. User repetition is optional; user acceptance is not separately reported. Physical audio, other platforms/readers, deliberately long-guest native responsiveness, distribution/hardening and release readiness remain outside scope. No EX3/EX4 work or commit was started.

## EX2b headless interactive event contract - 2026-10-18

The [EX2b completion evidence](planning/finished/ex2-native-components/EX2b-Interactive-Events.md) records the explicitly selected headless event contract on HEAD `949651496629a0756567b2133d89268a1e12e34d` plus uncommitted changes. Experimental WIT `json-browser:ex2@0.2.0` adds an explicit boolean completion-request function. Guest descriptions may supply native buttons emitting only `toggle-completed`; ordinary documents/appends/templates and direct action execution cannot authorize event emission. The engine captures a scoped request without state/evaluation work and commits only a matching live, currently interactive source's validated effect through the ordinary write path. Opaque document/instance identity, generational sources, request serials and a pending output guard reject stale/duplicate/cancelled/removed/conflicting results, including A-B-A. Equal effects and unrelated/label changes preserve no-op/exact-read behavior. Recursive removal cleans event ownership and pending work independently of guest callbacks.

Workspace formatting, default/EX1 Clippy with warnings denied, **148 default tests (one existing manual fixture ignored)**, **163 EX1 tests (two existing manual fixtures ignored)** and both builds passed offline. Full suites used the known temporary-file/loopback permission. Six new core engine regressions and three new EX2 host regressions cover event authority, identities, conflicts, interactivity, failures and cleanup. All eleven standalone host tests passed; guest formatting/Wasm-target Clippy/native test command passed (zero guest unit cases). The independent A/B driver rebuilt real `@0.2.0` guests and completed/reopened tasks on one unchanged hashed host, preserving IDs, exact subscriptions and cleanup. No dependency/lockfile/browser-source change. No manual tests are needed for this change because the selected contract is headless; [optional repeat instructions and expected output](../experiments/ex2/README.md) are documented. EX2a's dated record remains unchanged. EX2b is complete within scope; the EX2 parent remains active and EX2c native integration/acceptance is unselected. No commit or native GUI acceptance was performed.

## EX2a independent headless composition - 2026-10-18

The [EX2a completion evidence](planning/finished/ex2-native-components/EX2a-Composition-Feasibility.md) records the explicitly selected standalone composition proof on HEAD `2becd0e7265e45cb07c2eb54218716f6ab487c12` plus uncommitted additions. An independently built, no-import WIT guest supplies bounded read-only native JSON subtrees; the host maps two property slots, scopes IDs and uses the existing engine insertion/update/removal paths. Eight new host regressions passed, including exact actual reads after unchanged-text branch switches, stable IDs, no-op/isolation behavior, validated rejection, removal/remount and fresh-store recovery after guest initialization/call/cleanup/fuel/memory/stack/output failures. Isolated guest A and compatible B produced different compositions on one unchanged hashed host executable. The driver built both release Wasm artifacts; host/guest formatting, Clippy with warnings denied, explicit tests/builds and default dependency isolation passed. Guest native tests contain zero cases; actual Wasm and host tests provide behavioral evidence.

Workspace formatting, Clippy, **142 tests passed (one existing manual native fixture ignored)** and build passed offline. The first restricted suite was interrupted after persistence failures and stalled loopback HTTPS fixtures; the identical full suite passed with the required temporary-file/loopback permission. Protocol/engine/browser source, default dependency graph and root lockfile are unchanged; no application acceptance or EX1 feature rerun is claimed. EX2a is complete within its headless scope; the parent EX2 plan remains active, and EX2b/EX2c are planned and unselected. No manual tests are needed for this change because its acceptance is fully headless; [optional repeat commands/expected output](../experiments/ex2/README.md) are documented. Native rendering/Taffy identity, events, keyboard/focus/accessibility, browser grants and distribution remain outside this slice.

## M8-M13 combined Windows application acceptance - 2026-10-18

The [C1-C4 acceptance record and optional repeat instructions](planning/finished/m8-m13-application-features/Acceptance.md) closes the existing application plan on clean application revision `8b0fb27090015a97ba1011e35bc9fa2afd5bb069`, using one unchanged ordinary default binary (SHA-256 recorded there). Fresh formatting, Clippy with warnings denied, **142 default tests (one existing manual fixture ignored)** and workspace build passed. Observed Windows 11 runs covered multiline note/title editing, clipboard and independent undo/redo, priority cancellation/commit, completion/disabled fields, local reload/normal restart/reset/post-reset restart, stacked narrow layout, focus reveal and failed/help/Back/Refresh navigation. Native UI Automation and actual Narrator phrases copied with Narrator+Ctrl+X verified the reference controls, checked state, candidate/committed priority and current notes after undo/reload. Speech recap was not used for this run; physical audio was not audited.

The user-authorized temporary Cloudflare HTTPS origin served only the synthetic reference documents, two images and real Python API. The production browser fetched document/images, performed successful GET/POST and server-version restoration, retained local-only multiline task edits across restart/help/Back/Refresh, preserved them through API-down HTTP 502 feedback and recovered to fresh valid server defaults after API restart. No trust/DNS overrides or special native fixture were used. The API, tunnel, native apps and Narrator were closed afterward. The umbrella plan/checklist moved to `planning/finished/m8-m13-application-features/`, with planning indexes, incoming links and README reconciled. UTF-8/fenced Markdown in 35 documents, 339 local links, 42 anchors and `git diff --check` passed. Application source/dependencies/examples are unchanged; EX1 checks were not repeated and no later roadmap stage or commit was started. Other platforms, readers, production/release readiness, slow-storage/network performance and crash recovery remain outside this completed boundary.

## Planning organization and application acceptance reconciliation - 2026-10-18

Documentation-only reconciliation grouped historical records under `planning/finished/` in `core-browser-foundation`, `ex1-local-calculations`, and `m8-m13-application-features` (with `m13-native-controls` inside), repaired incoming/relative links and added the [planning index](planning/README.md). Folder names now include short descriptions; the index, root AGENTS.md and AI guidance require identifiers plus descriptions of at most three words for future planning folders. M8-M13 implementation and individual feature checkpoints are complete; the umbrella plan remains under `planning/verification/m8-m13-application-features` because [C1-C4 combined application acceptance](planning/finished/m8-m13-application-features/Acceptance.md) has not been recorded. Earlier milestone completion statements below retain their dated, bounded meaning. No application tests, build or native checks were rerun for this documentation change, and no acceptance result was inferred from moving files. Markdown/fences/UTF-8, 336 local links, 42 anchors and `git diff --check` passed; all 17 historical records retain their content apart from link updates and archive context. Full ordinary-browser HTTPS document/images/API/restart proof requires a selected public test origin; alternate platforms and production/release readiness remain separate.

## M13.3 native accessibility - 2026-10-18

The [completion record and manual checklist](planning/finished/m8-m13-application-features/m13-native-controls/M13.3-Native-Accessibility.md) records the AccessKit/Winit bridge, native roles/names/values/state/focus/actions, optional editor labels/image alt, text ranges and selection, stable semantic IDs/deltas and cleanup without runtime/Taffy reconstruction or binding evaluation. Formatting, default/EX1 Clippy, **142 default tests (one existing ignored)**, **157 EX1 tests (two existing ignored)** and both builds passed. Five browser regressions and one protocol regression cover semantics/deltas, consumer validation, Unicode/selection/edit/undo, empty editor placeholders, eligibility/stale/generation guards, popup cancellation/commit/visible bounds, physical scale/scroll, reference labels/images, address isolation and navigation effects without a property delta. Native Windows UI Automation exposed the supported controls; accessible text SetValue and keyboard undo worked. Narrator speech recap showed named editors and values, checkbox unchecked/checked announcements, combo-box value/expansion, candidate position/selection and committed High/collapse. Final-build inspector/reference checks and the handoff checklist are recorded in the completion document. Other platforms/readers, alternate native DPI and physical audio output remain unverified; the transcript is observed screen-reader evidence. No unrelated roadmap work was started. Markdown/local links and diff whitespace passed. M13.3 is complete.

## M13.2c undo/redo — 2026-10-18

The [completion record and manual checklist](planning/finished/m8-m13-application-features/m13-native-controls/M13.2c-Undo-Redo.md) records bounded per-runtime-field text deltas, caret/selection restoration, checked replay, redo branching, focus retention, external-write invalidation and cleanup. Formatting, default/EX1 Clippy, 136 default tests (one existing ignored), 151 EX1 tests (two existing ignored) and both builds passed. Five new headless regressions cover Unicode/selection/deletion restoration, clipboard/no-op/failure behavior, exact subscribers and stable IDs/shaping/pixels, external/shared A-B-A changes, rejected-replay recovery, task/persistence/address/reload isolation, and history byte/entry limits. Native Windows checks observed replacement undo/redo with restored selection, separate newline/text steps, both redo shortcuts, cut/paste history, independent title history and retained notes redo across focus changes, address undo/redo without navigation, Escape restoration, fresh history after F5 and clean close. Histories retain at most 128 changes/4 MiB of delta text per View and are not serialized. No dependency/lockfile change. Documentation links/whitespace passed. Native budget/conflict/combined task-persistence and alternate-platform checks remain unperformed as detailed in the checklist. M13.2c is complete; M13.3 native accessibility remains unstarted.

## M13.2b clipboard editing — 2026-10-18

The [completion record and manual checklist](planning/finished/m8-m13-application-features/m13-native-controls/M13.2b-Clipboard-Support.md) records explicit text-only copy/cut/paste gestures for focused document/address editors, safe failures, normalized/bounded clipboard ingress, checked state edits and identity/selectivity preservation. Formatting, default/EX1 Clippy, 131 default tests (one existing ignored), 146 EX1 tests (two existing ignored) and both builds passed. Four new deterministic tests cover eligibility/access counts, release/repeat/modifier gating, shortcut variants, Unicode selection/cut/paste, failure preservation/recovery, equal writes, normalization/bounds, task-note selectivity/persistence revision and address isolation. Native Windows checks observed multiline copy into single-line input, cut and restore, external Notepad Unicode/CRLF paste, disabled-field rejection, address paste without navigation/Escape restoration and clean close. Arboard 3.7.0 is browser-only with image features disabled; seven new platform/support packages are locked. Documentation links/changed JSON/whitespace passed. Calls are synchronous and incoming allocation precedes admission checks. Optional native task persistence, busy/non-text OS failures and alternate platforms remain unobserved as detailed in the checklist. M13.2b is complete; M13.2c undo/redo remains unstarted.

## M13.2a multiline editing — 2026-10-18

The [completion record and manual checklist](planning/finished/m8-m13-application-features/m13-native-controls/M13.2a-Multiline-Editing.md) records strict textarea state/item bindings, LF-only multiline values, preserved single-line inputs/keys, checked writes/restore/API mapping, persistent native layout and Parley caret/selection/line navigation. Formatting, default/EX1 Clippy, 127 default tests (one existing ignored), 142 EX1 tests (two existing ignored), both builds and the Python API multiline round-trip/invalid-save preservation test passed. Four new headless regressions cover validation/atomicity, exact subscriptions/no-ops/stable IDs, wrapping/caret reveal, Unicode deletion and pixels, DPI pointer placement, lifecycle cleanup and actual App Tab/Enter dispatch for a tall field. Observed native Windows checks verified authored multiline rendering, pointer caret placement, Enter/newline text, Up/Home/Shift selection and replacement, Tab/Shift+Tab, unchanged single-line Enter behavior, Ctrl+Home and clean close. A second long-note session verified App Tab revealing the end caret and Ctrl+Home revealing its start after the final dispatch correction. Combined native long-text resize, task-manager persistence, alternate platforms/DPI and public HTTPS remain unobserved where the checklist says so. No dependency/lockfile change; documentation links/examples/whitespace passed. M13.2a is complete; clipboard and undo/redo are next separate increments.

## M13.1 checkbox/select controls — 2026-10-18

The [M13.1 completion record and manual checklist](planning/finished/m8-m13-application-features/m13-native-controls/M13.1-Checkbox-and-Select.md) records strict labeled state/item controls, bounded literal select options, exact subscriptions and checked membership across mutation/restore paths, native popup candidate/commit behavior and task completion/priority integration. Formatting, default/opt-in Clippy with warnings denied, 123 default tests (one existing ignored), 138 opt-in tests (two existing ignored), both workspace builds and the Python reference-API round-trip/invalid-priority test passed. Five new headless tests cover validation/atomicity, keyed identity/selectivity/no-ops, disabled/focus/keyboard behavior, bounded popup navigation/cancellation/cleanup, unchanged checkbox shaping and App pointer dispatch. Observed native Windows sessions verified checkbox label activation, Tab, select candidate cancellation/commit, pointer choice, disabled controls, task priority/completion, disabled-field Tab skipping and selected-data restoration on Refresh. Markdown/local links/examples/whitespace passed. The task schema now includes priority; incompatible older snapshots fall back without migration. Long-list/native DPI/alternate-platform and public HTTPS checks are not claimed; native accessibility remains M13.3. M13.1 is complete; M13.2 remains unstarted.

## M12 persistent application state — 2026-10-18

The [M12 completion record and manual checklist](planning/finished/m8-m13-application-features/M12-Persistent-Application-State.md) records explicit selected keys, source-isolated bounded local files, validated restore, coalesced atomic saves, transition/exit flushing and reset. Formatting, default/opt-in Clippy with warnings denied, 118 default tests (one existing ignored), 133 opt-in tests (two existing ignored) and both workspace builds passed offline. Eight new headless regressions cover strict declarations, atomic/selective restore and stable IDs, identity/bounds/fallback, debounce/reload/restart/reset, save failure and replacement preservation/recovery. The ordinary native Windows executable used an isolated workspace data folder: task completion autosaved, normal restart restored 1/2, reset returned to 0/2 and deleted the snapshot, and another restart retained defaults. The app closed normally. Markdown/local links, example JSON and whitespace checks passed. Filesystem operations are bounded but synchronous; slow storage may pause UI. Public HTTPS persistence, alternate platforms and crash/power-loss durability remain unverified or outside scope. M12 is complete; M13.1 remains unstarted.

## M11 server communication — 2026-10-17

The [M11 completion record and manual checklist](planning/finished/m8-m13-application-features/M11-Server-Communication.md) records explicit same-origin HTTPS GET/POST actions, bounded body snapshots/response transport, loading/error state, one background request, atomic validated response mapping and stale-result rejection. Formatting, default/opt-in Clippy with warnings denied, 110 default tests (one ignored), 125 opt-in tests (two ignored), both workspace builds and the Python reference-API integration test passed. Seven new headless regressions cover contract, snapshots/bounds, atomicity/selectivity/IDs, transport/source failures and request lifetime. A separate observed Windows native fixture used the exact reference Python API over controlled TLS: load, task completion, save, unsaved reopen, saved-state restoration, missing-field/HTTP failure preservation, recovery and close passed. The fixture preloads JSON and uses a test-only CA/resolver; production network policy is unchanged and public deployment remains unverified. M11 is complete at this bounded checkpoint; M12 remains unstarted.

## M10 static native images/icons — 2026-10-17

The [M10 completion record and manual checklist](planning/finished/m8-m13-application-features/M10-Static-Native-Images.md) records literal-source images, explicit contain/cover sizing, background PNG/JPEG/WebP decoding, local/same-origin HTTPS restrictions, bounded source/pixel/cache admission, shared decoding and stale/removal cleanup. Formatting, default/opt-in Clippy with warnings denied, 103 default tests, 118 opt-in tests (one existing native fixture ignored), and both workspace builds passed. Headless regressions cover protocol validation, codec/alpha and failure cases, pixel geometry, stable runtime/Taffy IDs, selective bindings, cache bounds, background completion and controlled HTTPS limits. Observed Windows native PNG checks covered the icon, contain/cover, placeholders, counter interaction, maximize/restore, refresh and close; the task manager visibly showed its icon/banner and retained working controls. Repeated banner nodes shared one decode; image completions added no layout/shaping work. Public HTTPS deployment, JPEG/WebP native observation, alternate platforms/DPI and narrow native layout remain unobserved. M10 is complete; M11 remains unstarted.

## EX1b B5 acceptance/checkpoint — 2026-10-17

The [B5 evidence and manual checklist](planning/finished/ex1-local-calculations/EX1b-B5-Acceptance-and-Checkpoint.md) closes the local EX1 proof. Fresh formatting, default/opt-in Clippy/tests/builds passed: 95 default tests and 110 opt-in tests, plus one ignored native acceptance fixture exercised manually in three successful sessions. Host formatting/Clippy/nine tests/build, guest formatting/Wasm-target Clippy/two unit tests, and the complete EX1 A/B/fault driver passed. The default normal dependency graph excludes the optional runtime; its executable rejects the actual experimental task-manager document with exit 1. Native gated checks observed editing, scroll, maximize/restore, Busy before/after reload, cancellation release/recovery, navigation/late-result preservation/history rejection, and close without releasing the worker. Separate production native A/B runs produced their expected task-manager summaries on one unchanged browser binary. The gate pauses before real guest execution; it does not establish sustained native interaction during a long-running real guest. Real interruption has separate host/worker evidence. Markdown/local links/whitespace passed. The checkpoint retains EX1 as a local opt-in experiment; M10 remains unstarted.

## EX1b B4 verification — 2026-10-17

The [B4 evidence/manual checklist](planning/finished/ex1-local-calculations/EX1b-B4-Task-Manager-and-Diagnostics.md) records the separate task-manager variant, last-successful-calculation presentation and single-line EX1 diagnostics bounded during formatting. Formatting, default/opt-in Clippy with warnings denied, 95 default tests, 110 opt-in tests and both workspace builds passed. New regressions cover the actual collection workflow, stable IDs, snapshot/failure/equal-result behavior and early-stop diagnostic formatting. Native checks observed 0%, 50% and 33% results, hidden-task inclusion, creation, snapshot retention, maximize/restore, scrolling, reload, help/history revocation, loop-fixture fuel failure and clean close. Final explanatory wording was reloaded and observed natively; focused tests were repeated. Unchanged standalone host/guest checks were not repeated. Markdown/local links/whitespace passed. B5's sustained native pending-work acceptance and EX1 checkpoint remain separate.

## EX1b B3 verification — 2026-10-17

The [B3 evidence/manual checklist](planning/finished/ex1-local-calculations/EX1b-B3-Calculation-Worker.md) records worker admission, interruption, event-loop completion and limits. Formatting, default/opt-in Clippy with warnings denied, 95 default tests, 108 opt-in tests and both workspace builds passed. The standalone host's formatting/Clippy/nine tests/build passed. Native checks observed result updates, keyboard equal-result no-op, typed error preservation/recovery, scrolling/editing, reload, navigation/history rejection and clean close. A subsequent manual-only pass verified narrowing/maximizing/restoring with preserved edits/results, A/B guests on the unchanged executable, and repeat native fuel exhaustion without losing editor/reload/close behavior. Sustained native pending work remains unobserved; deterministic gated tests and runtime epoch probes cover separate behaviors. No application code changed or application checks were rerun during that follow-up. Documentation links/whitespace passed.

## EX1b B2 verification — 2026-10-17

The [B2 completion record](planning/finished/ex1-local-calculations/EX1b-B2-Local-Authorization-and-Preflight.md) records explicit local grant/module preflight and transactional lifetime checks. Formatting, default/opt-in Clippy with warnings denied, 95 default tests, 102 opt-in tests and both workspace builds passed. The extracted host's formatting/Clippy/eight tests/build and standalone A/B smoke passed. Observed native checks passed for authorized launch, failed reload preserving an edit, snapshot reuse after module-file replacement, unavailable-calculation feedback, navigation revocation/history rejection and clean close. Pending calculation execution/responsiveness remains B3–B5 work. Markdown/local links and whitespace checks passed.

## EX1b B1 verification — 2026-10-17

The [B1 completion record](planning/finished/ex1-local-calculations/EX1b-B1-Headless-Calculation-Boundary.md) records the new headless protocol/request/completion checks and remaining browser boundaries. Formatting, Clippy, all 95 workspace tests (17 protocol, 32 engine, 46 browser) and the workspace build passed. Markdown/local links and whitespace checks passed. The HTTPS loopback fixtures required local network access after a restricted run stalled. No native GUI check was performed; browser implementation, Wasm harness and dependencies are unchanged.

## M0–M2 verification — 2026-10-13

Environment: Windows 11 desktop, stable Rust 1.99.0, x86_64-pc-windows-gnu. Rust and portable w64devkit are workspace-local under ignored `.tools/`; `scripts/use-local-rust.ps1` enables them for one PowerShell session.

### Automated checks

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass, no warning suppressions |
| `cargo test --workspace` | Pass: 16 tests (5 protocol, 6 engine, 5 browser), 0 failures |
| `cargo build --workspace` | Pass; native `target/debug/json-browser.exe` generated |

M0's initial workspace had 11 passing protocol/engine tests before native integration. The final browser tests additionally verify actual Vello glyph pixels, pixel changes after an action, selective Parley shaping, resized text geometry, DPI hit conversion at 1/1.25/2, press/release cancellation, zero viewport hits, nested row offsets, a non-demo increment of two and explicit-file selection.

The engine click test asserts all six runtime IDs survive, unrelated strings retain their allocations, exactly one binding reevaluates, only the counter's computed text changes, and only the counter plus its ancestor receive layout invalidation. Same-value writes cause no evaluations or dirty work. Other tests cover multiple subscribers, unsubscribed constants, unrelated bound values, subscription read sets, computed-value equality and exact integer/overflow behavior.

### Observed native GUI smoke

Executed and visually inspected the real winit window through the Windows computer-use runtime:

- `cargo run -p json-browser -- examples/hello.json` displayed the heading, paragraph, counter, button and static label in JSON order.
- One real button click changed `Count: 0` to `Count: 1`.
- Narrowing the native window from approximately 720 to 280 logical pixels wrapped the paragraph and moved the following controls correctly.
- Three more real clicks at the resized button raised the counter to 4.
- Restoring the window after a focus/minimize change retained the current contents and count.
- Closing through Alt+F4 exited with code 0, without panic.
- Launched `C:\projects\json-browser\target\debug\json-browser.exe` without arguments from `.tools/` rather than the repository root. The embedded demo appeared with count 0; closing again exited with code 0.
- Executable import inspection found only Windows system DLLs; no `.tools` DLL is required to run it.

The fourth click's actual debug output was:

```text
state_write_count: 4
binding_evaluation_count: 5
bindings_recomputed_for_last_change: [BindingId(1v1)]
nodes_created: 6
nodes_removed: 0
nodes_with_changed_computed_properties: [NodeId(4v1)]
```

The total of five evaluations includes the counter's one initial evaluation. No heading, intro, button or static-label binding was evaluated on those clicks.

Initial setup failures (absent Rust/binutils), protocol path diagnostics and two API compatibility mismatches were resolved. One build attempt while the smoke-test executable was running hit Windows' executable lock; the final build passed after closing it. These are resolved checks, not outstanding blockers.

### Boundaries

At the M0–M2 checkpoint, Linux/WSLg, physical monitor DPI changes, production packaging and specialist accessibility testing were not performed. Zero-size/DPI geometry was covered headlessly. M3 was not yet implemented at that checkpoint; its subsequent evidence follows below. Networking and scripting remain unimplemented.

Cargo.lock is present and ready for version control. The supplied directory was not a Git repository; no Git commit was created.

## M3 verification — 2026-10-13

Implemented `append`/`remove` JSON actions, candidate-subtree validation, atomic insertion errors, generational subtree deletion and complete subscription cleanup. Browser structural synchronization retains surviving Taffy IDs and paragraphs, clears removed text contexts/rectangles and handles multiple mutations before one redraw. Added `examples/dynamic.json`; the embedded hello demo is preserved.

Final checks on the same Windows toolchain:

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass: 24 tests (6 protocol, 10 engine, 8 browser), 0 failures |
| `cargo build --workspace` | Pass after closing the GUI smoke-test process |

New tests prove surviving runtime IDs/cached allocations and Taffy IDs remain unchanged, only new text is initially evaluated/shaped, subtree removal releases bound and constant bindings, every reverse edge disappears, root/stale-ID removal and invalid append fail atomically, old generational IDs remain invalid after reinsertion, anonymous siblings support repeated append and targeted removal, and dead nodes are removed from dirty/hit/paint work. Batched tests include nested append, append/remove/reappend, state changes before presentation and deleting an ancestor with newly inserted descendants. Vello pixel tests verify insertion changes the frame and removal restores the original frame.

Native GUI smoke executed through the Windows computer-use runtime:

1. Opened `cargo run -p json-browser -- examples/dynamic.json` and inspected the actual window.
2. Clicked Add card: its container, bound label and removal button appeared; the footer shifted below it.
3. Clicked Increase count: both the original label and inserted label showed count 1.
4. Clicked Remove this card: the subtree disappeared and the footer returned to its former position.
5. Increased count to 2 with the card absent: the log reported exactly one subscriber reevaluation.
6. Reinserted the card: its label immediately showed current count 2 and the log reported fresh generational IDs.
7. Maximized the native window: the card expanded with layout width. Removed the card using its resized hit geometry and inspected the completed redraw.
8. Closed with Alt+F4: exit code 0, without panic.

Observed counters: initial dynamic document had 8 nodes and 1 binding evaluation; first insertion allocated only 3 new nodes and evaluated 1 new binding. A counter update with the card present reevaluated 2 bindings. Removal deleted only 3 nodes and reevaluated none. After removal, the next counter update reevaluated only `BindingId(1v1)` targeting the original `NodeId(4v1)`. Reinsertion allocated `NodeId(11v3)`, `NodeId(10v3)`, `NodeId(9v3)` instead of the deleted generation-1 IDs. Two complete insert/remove cycles ended at 14 cumulative creations and 6 removals, retaining the 8 original nodes.

The dynamic demo intentionally uses named IDs and supports one live card at a time; duplicate live IDs are rejected before allocation. Linux/WSLg and physical monitor DPI changes remain unverified. No broader browser feature was added.

## Layout, mutation results and redraw stabilization — 2026-10-13

Completed the selected three changes without expanding the JSON action model:

- Containers sharing a row shrink horizontally; column containers keep content height. Row buttons retain minimum label width and padding.
- `write_state`, `execute` and `click` return `MutationResult { state_changed, view_changed }` instead of an ambiguous boolean. All workspace callers were updated; direct structural helpers retain their previous return types.
- Pointer events request redraw only for changed visual feedback or changed document presentation. Blank clicks do not request frames, while no-op/failed actions still clear pressed feedback.

Final automated checks on the existing Windows GNU toolchain:

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass: 28 tests (6 protocol, 11 engine, 11 browser), 0 failures |
| `cargo build --workspace` | Pass |

The new row fixture is tested at 720, 320 and 240 logical pixels, including returning to the wide size and changing bound text. Assertions cover button label fit, hit testing, paragraph wrapping, column/row/footer height, stable runtime-to-Taffy IDs and cached shaping. The initial regression run also exposed button-label compression, fixed by retaining minimum content width for row buttons.

Mutation tests distinguish visible state writes, unsubscribed writes, structural changes and no-ops, and verify that a no-op does not discard already queued work. Headless input tests exercise the production mouse-input handler and Vello pixels: blank clicks, duplicate input, hover/pressed feedback, zero increments, unsubscribed state changes, overflow errors, dragging off a button and focus/leave cancellation. The redraw claims come from these handler decisions; no native frame-count instrumentation was added.

Observed native GUI smoke through the Windows computer-use runtime:

1. Opened `crates/browser/tests/fixtures/wrapping-row.json` in the rebuilt executable. The paragraph and adjacent Add button were visible at the default width.
2. Narrowed the real window to approximately 310 logical pixels. The paragraph wrapped, the button stayed inside the viewport, and the note/footer remained below the full text/row.
3. Clicked Add at the narrow width: count changed from 0 to 1. Debug output showed exactly one binding reevaluation and eight unchanged runtime nodes (no creations/removals).
4. Dragged from the button into blank space and released: count stayed at 1 and pressed feedback cleared.
5. Closed with Alt+F4: exit code 0.
6. Opened `examples/dynamic.json`. Add card inserted the subtree; Increase count updated both labels to 1; Remove this card removed its own subtree and restored the footer position. Logs showed three inserted nodes, two reevaluated bindings on increment, then three removed nodes and no reevaluation on removal.
7. Closed the dynamic demo with Alt+F4: exit code 0.

At this checkpoint rows did not wrap into multiple rows; the subsequent row-wrapping change below supersedes that limitation. Scrolling remains unimplemented. Linux/WSLg and physical monitor DPI changes were not tested. No dependencies, networking or additional actions were introduced.

## Automatic row wrapping — 2026-10-13

Rows now wrap children in authored order using Taffy, with the authored gap between both items and lines. Flexible text/containers share remaining line width; oversized labels can break within words. Widths are constrained to their containing block, and column children keep complete content height. Text measurement now uses the available content width rather than the padded border-box width; this prevents clipped/overlapping multiline button text. No JSON fields, dependencies or custom layout passes were added.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass: 29 tests (6 protocol, 11 engine, 12 browser), 0 failures |
| `cargo build --workspace` | Pass |

Headless regressions cover the paragraph row down to 80 logical pixels and the padded three-button row down to 96 logical pixels, then widening back to 720. They assert line stacking, gap/order, label width/height, footer placement, DPI-aware hit testing, cached shaping, no resize-triggered binding evaluation, stable runtime/Taffy IDs, nested row insertion/removal and a changed long bound label. An initial narrow-width test exposed vertical shrinking of column text; removing that shrinking resolved the text-height mismatch. These tests require system fonts but no native window.

Observed native GUI smoke with `crates/browser/tests/fixtures/wrapping-buttons.json`:

1. At the default width, all three buttons appeared on one row.
2. Narrowed the real window to approximately 180 logical pixels. The buttons stacked in authored order, the long label wrapped inside its button, and the footer followed the complete row group without overlap.
3. Clicked the wrapped long-label button: count changed from 0 to 2. Clicked Add three on the following row: count changed to 5.
4. Maximized the window: all three buttons returned to one row with count 5 retained.
5. Closed with Alt+F4: exit code 0. Debug logs showed only the counter binding reevaluating and seven original nodes retained, with no allocations/removals during resize or clicks.

Authored padding and individual glyphs retain their physical size. Tests do not claim that a glyph can fit when the remaining content width is narrower than that glyph; the renderer does not scale fonts or discard authored padding. Vertical scrolling, Linux/WSLg and physical monitor DPI changes remain outside this verification.

## M4 vertical viewport scrolling — 2026-10-13

The clean committed M3 starting point `ef291fd` was tagged locally as `m3-baseline` before source changes. M4 adds a presentation-owned vertical offset, native wheel/pixel delta handling, viewport clipping of backgrounds/glyphs, offset-aware pointer input and clamping after viewport/content changes. No dependencies, protocol fields/actions, nested scroll regions, scroll animations or networking were added.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass: 38 tests (9 protocol, 12 engine, 17 browser), 0 failures |
| `cargo build --workspace` | Pass |

Five new headless presentation/input/render tests cover positive/negative/fractional deltas, line/pixel direction and scale conversion, boundary/zero/horizontal no-ops, zero-size viewports, offset-aware hits at 1/1.25/2x DPI, partial button clipping, refreshed hover, held-press cancellation, native handler redraw decisions, full scroll range, height-only resize without layout, width reflow, append/remove, shorter bound text and explicit Vello viewport clipping on an oversized target. Returning to offset zero restores the original pixels. Scroll-only sync retains runtime/Taffy IDs, cached rectangles, paint order, shaping counts, all engine metrics and layout/measurement counters.

The separate 10,000-node engine regression contains 9,999 bound labels plus the root. Changing the selected label reevaluates exactly one binding, retains all runtime IDs and unrelated text allocations, adds/removes no nodes and invalidates layout only for the selected label and root. A same-value repeat queues no work. This is engine evidence; it does not claim native performance or sublinear layout/painting at that size.

Observed native GUI smoke using the computer-use skill and `examples/scrolling.json`:

1. Launched the rebuilt native executable and inspected the real window, including the partially clipped trailing section.
2. Scrolled with injected wheel input. Offset moved from 0 to approximately 133.33 while cumulative layout passes stayed at 1 and text-measure callbacks stayed at 41. Vello painted another complete frame.
3. Clicked Increase after scrolling using the shifted native button location. The counter became 1; debug logs showed exactly one binding reevaluation, 13 original nodes and zero removals.
4. Scrolled to the bottom: offset clamped at 198. The trailing removal button was visible and the heading clipped above the viewport.
5. Maximized the window. The complete document fitted; offset/range became 0/0. Count 1 remained visible. Restored the window, retained count 1 and scrolled back to the bottom.
6. Removed the in-memory trailing section. Its five runtime nodes disappeared, no binding reevaluated, offset/range clamped from 198/198 to 0/0 and the remaining eight nodes rendered correctly with Count: 1 retained.
7. Closed through Alt+F4; the process terminated with no panic/error output. Its numeric exit code was not captured.

Native wheel scrolling, scrolled clicking, viewport resize and removal clamping were observed. Physical trackpad gestures, physical monitor DPI changes and Linux/WSLg were not exercised; pixel deltas/DPI are covered by headless tests. Debug rendering counters measure submitted work, including offscreen nodes, rather than visible pixels or timings. The renderer still traverses the paint order and redraws full frames.

Initial sandbox Rust formatting/canonicalization and incremental hard-link restrictions were resolved by running the local toolchain with approved filesystem access. The first regression run caught a test cursor-coordinate mismatch when switching DPI, and Clippy caught a test-only negation style issue; both were corrected. The final checks above passed without suppressions.

## M5 keyboard focus and editable text inputs — 2026-10-13

Implemented document-order Tab/Shift+Tab focus with viewport reveal, Enter/Space button activation on matching release, pointer focus/caret placement and single-line string input nodes with two-way state updates. The existing protocol/engine/browser crates remain separate, with no new dependencies or JSON action grammar. Input values use normal state-read bindings and existing selective state writes.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass: 47 tests (10 protocol, 13 engine, 24 browser), 0 failures |
| `cargo build --workspace` | Pass |

New protocol/engine regressions validate direct string state binding, reject invalid/multiline inputs before allocation, enforce input constraints on host writes, test shared-field/label updates, same-value no-ops, stale input rejection, complete subscription cleanup and stable runtime IDs/unrelated text allocations. A shared-name edit reevaluates exactly three bindings (two fields and one greeting); counter and unrelated bindings remain untouched. The existing 10,000-node incremental regression still passes.

Seven new browser tests cover focus order/reverse/wrap, viewport reveal without state/layout work, Enter/Space press/release/repeat handling, cancellation on blur/wheel/pointer focus changes, no-op/failed-action feedback, removal of focused/held nodes, Unicode/combining-cluster editing, arrows/Home/End/Shift/Ctrl+A, deletion boundaries, external state changes, stable Taffy IDs and selective shaping. Render tests assert visible focus/selection/caret pixels, including empty fields, long-value clipping, single-line height under resize, caret text offset and click placement at 1/1.25/2x DPI with viewport scrolling. Edits reveal a field again if a subscribed label above it grows. Optional `artifacts/m5-inputs.png` was rendered headlessly and visually inspected; it is not a native GUI screenshot.

Observed native GUI smoke with the rebuilt executable and `examples/inputs.json`:

1. Opened the native window. Tab focused the Name field and showed its caret/border; Ctrl+A selected Ada.
2. A native character key replaced the selected name with b. Both fields showed b and the greeting showed Hello, b!; logs recorded exactly three subscriber evaluations and all 15 original runtime nodes retained.
3. Tab moved to Increase count. Enter raised Count to 1 and Space raised it to 2; each action reevaluated only the counter binding.
4. Tab revealed the shared field below the fold. Typing c changed both fields/greeting to bc, then Backspace restored b. Shift+Tab returned to the preceding button.
5. Tab navigation revealed the initially empty Note field with a visible caret. Typing n reevaluated only the note binding.
6. Tab moved to Remove note section. Enter removed four nodes, reevaluated no bindings and clamped the viewport to the remaining document. Count 2 and both name fields remained intact.
7. Clicked at the beginning of the scrolled Name field and pressed Delete. Both name fields became empty with a visible caret, and the greeting updated accordingly; only the three name subscribers reevaluated.
8. Closed with Alt+F4: exit code 0, without panic.

After the final focus-outline contrast adjustment, reopened the rebuilt native demo, used Tab twice and visually confirmed a separate outline around the blue button. Closing this window also returned exit code 0.

The first activation attempts reported `failed to activate captured window` while a full-screen game on the second monitor appeared in captures. After the user closed the game, native window activation and input succeeded. The helper's `type_text` call produced no state change; actual character-key injection was used for text-entry verification. Clipboard is outside M5. Unicode cluster handling, physical DPI conversion, very long values, failed/no-op activation and cancellation are headless evidence; physical IME/trackpad/monitor changes and Linux were not exercised. IME composition, clipboard, undo/redo, drag selection and multiline/numeric controls remain future work.

## M6.1 set/toggle, lazy conditionals and task-manager starter — 2026-10-13

Completed the selected slice: expression-valued `set`, boolean `toggle`, lazy `["if", condition, then, else]` expressions and `examples/task-manager.json`. No new dependencies, dynamic state/collections, visibility/style bindings, navigation or networking were added. The task manager has two fixed tasks with editable titles/notes, completion controls/counter, a sidebar selected-task preview and draft copy/assignment controls. Its notes toggle changes text in one persistent node; it does not implement conditional sections.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass: 53 tests (11 protocol, 17 engine, 25 browser), 0 failures |
| `cargo build --workspace` | Pass |

Protocol regressions reject malformed conditionals, non-boolean conditions, invalid inactive references, invalid set targets/result types (including inactive branches), missing values and invalid toggle keys/fields. Append templates and live appended candidates validate inactive branches before allocation. Direct set calls share protocol assignment preflight; action reads produce no subscriptions. Exact u64 assignment, self-referencing assignments, pending dirty work, input string restrictions and same-value no-ops are covered.

Engine regressions assert active/nested read sets, unsubscribing inactive conditions/leaves, branch switches to equal text without text replacement or layout invalidation, complete binding cleanup after removal/reinsertion and stable nodes. In a 10,000-node conditional document, an inactive write reevaluates zero bindings and switching branches reevaluates exactly one with zero creations/removals and only the target/root queued for layout. The earlier 10,000-node single-label regression also passes.

The reference-app test runs selection, inactive/active title and notes edits, notes collapse/expand, draft copy/edit/apply/clear and completing both tasks. It checks stable Taffy IDs, exact subscriber counts, shaping only changed computed properties, no-op assignments without layout and Vello pixel changes. Resizes at 320/240/720 logical pixels retain IDs and evaluation counts, keep rectangles within the viewport and preserve scrolled hits at 1/1.25/2x DPI. Rendered `artifacts/tasks-before.png` and `tasks-after.png` were visually inspected as headless evidence.

The app exposed a single-line input min-content measurement bug: clipped values determined ancestor column sizing, and the initial document had approximately 1,843 logical pixels of excess scroll range. Returning zero input content width for Taffy `MinContent` fixed it; the final native range is approximately 391 pixels. Regressions assert that row height follows actual content and changing only an inactive field value preserves all rectangles. This targeted presentation correction adds no expression/state work or node reconstruction.

Observed native GUI smoke with the final build:

1. Opened `examples/task-manager.json`; inspected the sidebar, two-task layout and initial Completed: 0 / 2.
2. Selected task 2 through `set`. Its title/status appeared; exactly four bindings reevaluated, with only three computed text values changed because status remained In progress.
3. Show notes toggled to the selected task's notes. Marking task 1 complete changed the total to 1 / 2 and its button to Reopen task; the selected task-2 status stayed In progress. Only two bindings reevaluated.
4. Replaced inactive task 1's title with x using native key input. Only its input binding reevaluated, the selected preview stayed on task 2 and scroll range remained unchanged.
5. Scrolled to Copy selected title. The expression-valued set copied the current task-2 title into the draft and reevaluated only the draft input binding.
6. Edited the draft to z, then used task 2's Use draft title. Its field and the selected preview became z; exactly two bindings reevaluated.
7. Completed task 2. Its button/status updated and the total reached 2 / 2; exactly three bindings reevaluated.
8. Cleared the draft, then repeated Clear draft. The second assignment changed no state, reevaluated no bindings and left layout/measurement counters unchanged; pointer feedback could still repaint.
9. Returned to the top and selected task 1. Its x title and notes appeared, while Completed status remained equal. Five bindings reevaluated but only four text values changed; all 34 original runtime nodes remained, with zero allocations/removals throughout.
10. Closed through Alt+F4: exit code 0, without panic.

Native behavior and headless dependency/render assertions are separate evidence. Narrow-width/DPI checks are headless; the attempted native border drag did not resize the window. Linux, physical monitor/trackpad changes, IME/clipboard and native 10,000-node performance remain unverified. M6.1 is complete; M6.2 visibility/property bindings, M6.3 collections/dynamic tasks and M7 reload/navigation remain future increments.

## M6.2 dynamic visibility and property bindings — 2026-10-14

Completed the selected slice with optional `bindings.visible`, `enabled`, `color` and `background`. Boolean expressions control visibility/interaction; colors use validated literal or conditional palettes. No dependencies, collections, dynamic state keys, font/layout bindings, navigation or networking were added. The JSON task manager now filters completed cards, toggles real note sections, shows an empty section, disables completed-task editing and reflects completion/selection through colors.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass: 61 tests (12 protocol, 20 engine, 29 browser), 0 failures |
| `cargo build --workspace` | Pass |
| `git diff --check` | Pass |

Protocol tests reject unsupported properties, non-boolean visibility/enabled results, enabled on non-controls, invalid inactive palette leaves, invalid color conditions and arbitrary state/concat colors. Template and live subtree checks run before allocation. Engine tests verify actual-read subscriptions, equality without paint (including hex case), hidden cached values, blocked user edits/activation, unique changed-target metrics, same-value no-ops and complete property-binding cleanup. A 10,000-node color update reevaluates one binding, queues paint only and retains every node; unrelated bindings remain untouched.

Browser tests retain runtime/Taffy IDs and hidden text contexts across hide/show, update hidden values, clear focus and held keyboard/pointer presses, skip disabled controls in Tab/hit testing and remove hidden subtree contexts. Initial hidden roots paint no nodes; showing preserves shaping and hiding clamps a nonzero scroll offset/range to zero. Color/enabled updates change pixels while preserving geometry, shaping and layout/measure counters. The existing task workflow retains its exact selective-update assertions, narrow-width/DPI checks and unchanged-input geometry regression. These are headless input/layout/render checks, distinct from native observation.

Observed native GUI smoke with the rebuilt M6.2 executable and `examples/task-manager.json`:

1. Opened the two-task document with Completed: 0 / 2 and note sections collapsed.
2. Completed task 1. Its card became green, its label changed color, title/draft-assignment controls became muted and the total became 1 / 2. Clicking the disabled title and typing x changed no state.
3. Hid completed tasks. Task 1 disappeared from layout and task 2 moved into its space. Completing task 2 changed the total to 2 / 2 and showed No incomplete tasks.
4. Scrolled to Show notes and activated it. The selected-note caption/text appeared as a section and following draft controls moved down. Scrolling back retained the document state.
5. Show completed tasks restored the completed card and its disabled controls. Reopen task returned task 1 to its normal palette and enabled editing.
6. Clicked the reenabled title, selected all with Ctrl+A and typed z. Its field and selected preview both became z; exactly two bindings reevaluated.
7. Closed with Alt+F4: exit code 0, without panic. Throughout the workflow, logs reported 40 nodes created initially, zero removed and no subsequent node allocations. Hidden nodes remained in visit counts while drawing submissions decreased.

Native rendering/editing/filtering and headless cancellation/clamping/selectivity assertions are separate evidence. Native 10,000-node performance, Linux, physical monitor/trackpad changes and IME/clipboard remain unverified. Hidden bindings remain active and changed hidden text still shapes; full-frame rendering still visits all runtime nodes. M6.2 is complete for the four documented properties. M6.3 collections/dynamic tasks and M7 reload/navigation remain separate work.

## M6.3 collections, keyed repeats and dynamic tasks — 2026-10-14

Implemented declared arrays of flat scalar records, immutable unique string keys, one-level repeat templates, scoped item expressions/inputs, scalar equality, collection counts/key existence and insert/setitem/toggleitem/removeitem actions. The task manager now uses one state array with three repeated views (sidebar, preview and cards), and supports creating/removing tasks in JSON. No dependencies, nested collections/repeats, arbitrary array expressions, persistence, reload, navigation or networking were added. The M6.2 fixed-task document remains a browser regression fixture.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass: 70 tests (15 protocol, 24 engine, 31 browser), 0 failures |
| `cargo build --workspace` | Pass |
| `git diff --check` | Pass |

Protocol regressions validate empty arrays/templates, schema defaults, locally scoped template IDs and the reference app. They reject duplicate/non-string/empty keys, missing/extra/wrong-type fields, nested records, multiline strings, missing item scope/fields, immutable key writes/inputs, wrong/inactive action result types, nested repeats, ordinary structural actions inside repeats, invalid count filters and equality/key-existence operand types. Invalid initial or appended templates fail before runtime allocation.

Engine regressions cover selective item edits and lazy dependencies, same-value writes, surviving runtime IDs across reorder, aggregate notifications, insertion defaults, self-removal, empty/delete/reinsert, stale input IDs and complete removal of item bindings/subscriptions. Invalid replacement arrays, field writes and appended templates leave state/tree/allocation counts unchanged. Whole-array replacement notifies a binding reading several changed fields once, and newly instantiated bindings see final state with one initial evaluation. Typed dependency keys remain independent of literal top-level names such as tasks.a.title.

The scale test has 10,000 records and 30,001 runtime nodes (one repeat container plus a container/input/label per record). Changing key-0.title reevaluates exactly two bindings, retains every runtime ID and unrelated text allocation, marks only the two text nodes and their ancestors for layout, and queues no structural work. Keyed field lookup does not scan/reconcile rows. Insert/remove/whole-array replacement validate/reconcile the collection linearly; filtered counts explicitly read their boolean field across all records. Full-frame traversal/rasterization and layout are still separately measured costs.

Headless browser checks run task creation, inactive/selected title editing, notes editing, selection, copy/assignment, completion, filtering, removal and missing-selection/empty sections. One task adds exactly 17 nodes across the three views; existing runtime/Taffy IDs and unrelated shaping remain intact. Reordering retains focus/context/shaping and updates paint order and scrolled hits at 1.25x DPI. Removal cancels held activation and releases text contexts/geometry; batched insert/remove/reinsert presents only final live nodes. Widths 240/320/720 retain layout IDs and bounded rectangles. Vello frames before removal and after reaching empty state differ; artifacts/collections-before.png and collections-empty.png were visually inspected. The previous M6.2 workflow remains covered separately by its frozen fixture.

Observed native GUI smoke with the rebuilt executable and examples/task-manager.json:

1. Opened the initial two tasks, sidebar/selected preview and Completed: 0 / 2. Logs reported 55 live runtime nodes.
2. Scrolled to the draft field and entered n. Add task became enabled; activating it created a third task card/sidebar entry. Exactly 17 nodes were added (72 live), with no removals. Existing membership readers reevaluated and the scroll range grew.
3. Scrolled to the generated task, replaced its title with z using Ctrl+A and a native character key, and observed its updated label/input. Exactly three bindings reevaluated (menu label, card label and input); the selected original-task preview stayed unchanged. No nodes were allocated/removed by the edit.
4. Completed the new task. Its card became green and its editable controls became muted/disabled.
5. Removed the generated task through its JSON button. Exactly 17 nodes were released, the original two tasks remained, and the offset clamped from approximately 655 to 382 logical pixels.
6. Removed both remaining fixture tasks. No tasks yet and Select a task appeared; the live node count became 21, with 51 cumulative removals.
7. Added a task again from the empty array. It received a new generated key/fresh generational IDs, adding exactly 17 nodes. Selecting its sidebar button updated the preview; Show notes revealed its note section, and typing m updated the note input/selected preview with exactly two binding evaluations.
8. Closed with Alt+F4: exit code 0, without panic. No runtime reconstruction occurred during scalar/field edits; allocations/removals corresponded only to task membership changes.

Native observation and headless reorder, filtering, focus/cancellation, narrow-width/DPI, schema/error and scale assertions are separate evidence. Native 10,000-record performance, Linux, physical monitor/trackpad changes and IME/clipboard remain unverified. Collection schemas are fixed and record strings are single-line. M6.3 is complete for this bounded grammar; M7 reload/local navigation remains next, with HTTPS loading separate.

## M7.1 explicit document reload — 2026-10-14

Added browser-level F5 and Ctrl/Super+R shortcuts to reload the original CLI file, or restore the compiled-in demo for no-argument launches. The source is retained as a lexical absolute path. Read/parsing/protocol validation, Engine/View construction, shaping and layout finish on a candidate before replacing the live document. Failure reports a nonfatal stderr error; success starts a new document instance in the same window, resets session state/focus/scroll/held input and updates its title. No protocol action, dependencies, file watcher, state merge, navigation or networking was added.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass: 74 tests (15 protocol, 24 engine, 35 browser), 0 failures |
| `cargo build --workspace` | Pass |
| `git diff --check` | Pass |

Four new headless reload tests cover file changes to title/text/initial state, reset of session-created nodes in embedded reload, viewport retention, scroll/focus/held-input clearing and stale releases doing no action in the replacement. Normal mutation after reload reevaluates exactly one counter binding and retains that instance's node IDs. Shortcut tests reject repeats/releases, modified F5, Alt/Shift+Ctrl+R and preserve plain r typing; Control/Super+R are recognized while an input is focused, and modifier flags survive successful replacement.

Failure tests exercise malformed JSON, an invalid action target, an unsupported version, a missing file and a directory read error. They preserve modified state, node/binding IDs, text allocations/context addresses and shape counts, geometry/paint order, layout metrics, offset, focus/selection/caret offset, pointer press and existing dirty work. Cached rendered pixels remain identical through syntax/validation failures. Recreating a valid source file recovers without restarting the browser. Preparation uses the same candidate-only transaction; no artificial layout failure was injected. Existing engine, scrolling, editing, structural and collection regressions pass unchanged apart from adding the source field to App fixtures.

Observed native GUI smoke using an isolated artifacts/reload-native.json copy of hello.json:

1. Opened JSON Browser — Reload smoke with Count: 0; a native click changed it to Count: 1.
2. Changed the file's button action to reference a missing state key and pressed F5. Stderr identified the absolute filename and root.children[3].onClick.path. The existing title, UI and Count: 1 remained visible.
3. Clicked the original button again while the file was invalid. It still worked and reached Count: 2, with exactly one binding reevaluated and all six live nodes retained.
4. Repaired the file, changed its title/paragraph and initial count to 7, then pressed Ctrl+R. The same window showed JSON Browser — Reloaded smoke, Changed on disk and Count: 7. Logs showed a new engine instance (state writes 0, one initial binding evaluation, six initial nodes) and a new View layout counter, while cumulative rendered frames continued.
5. Clicked to reach Count: 8, then pressed F5. It returned to the authored Count: 7, confirming successful reload through both shortcuts.
6. Closed with Alt+F4: exit code 0, without panic.

Native validation-failure recovery and title/text/state replacement are observed GUI evidence. File-read failures, pending work/selection/cached-context preservation, stale-input cancellation, embedded reset, shortcut variants and large-document selectivity remain headless evidence. Linux and physical monitor/trackpad changes were not exercised. M7.1 reload is complete; M7.2 local navigation and later HTTPS loading remain separate increments.

## M7.2 local document navigation — 2026-10-14

Added literal local `navigate` actions, a headless engine host-request hook and browser consumption after pointer/keyboard activation. Relative paths use the current document directory; successful navigation commits the new source alongside the prepared document so reload and later links follow it. Failures preserve the current source/document. Task manager now links to task-manager-help.json, which links back. No dependencies, HTTP loading, history/cache, file picker, address bar or persistence were added.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass: 79 tests (16 protocol, 25 engine, 38 browser), 0 failures |
| `cargo build --workspace` | Pass |
| `git diff --check` | Pass |

Protocol tests accept literal relative/native absolute paths and reject missing/expression/extra action fields, empty/control strings, URL/file schemes, drive-relative and alternate-stream syntax, UNC/device/network-share prefixes and mixed slash forms. Appended templates validate navigation syntax before allocation. The engine test proves activation emits one consumable request without state writes, binding evaluation, runtime allocation/removal or dirty work, preserves previously queued work, ignores hidden/disabled controls and rejects invalid direct/appended actions. Requests perform no file I/O.

Three new headless browser tests cover pointer navigation, Enter/Space activation, returning through a JSON link, stale releases, destination title/state/pixels/source changes, viewport/scroll/focus reset and reload of the new destination. Relative-path tests use the current document directory (including parent paths), then navigate into a different fixture directory and follow another relative link there. Embedded sources reject relative navigation but accept an absolute destination. Validation/missing-file/rejected-path failures preserve modified state, source, node/text allocation identities, geometry, focus/offset, layout counters, rendered pixels and pending engine work. Failed button activations clear their feedback and consume requests; repairing the destination succeeds. The existing four transactional reload tests and all earlier selective-update regressions also pass.

Observed native GUI smoke using isolated task-manager/help copies under artifacts/navigation-smoke:

1. Opened the task manager and completed its first task. The document retained 56 initial nodes (55 from M6.3 plus the new help link).
2. Changed the help document version to 999 and clicked Task manager help. Navigation reported its absolute filename/version error to stderr; the current task-manager title, completed task and scrolled UI remained intact. No bindings reevaluated and no runtime nodes were added/removed by that navigation request.
3. Completed the second task through the still-live original controls, then repaired the help file and activated the same link. The existing window displayed Task manager help from its relative sibling file, with scroll offset zero and six freshly instantiated static nodes.
4. Changed the help file's heading on disk and pressed F5. Reloaded help document appeared; logs identified the help file as the reload source.
5. Used Tab to focus Back to tasks and Enter to activate it. The window returned to My tasks at Completed: 0 / 2, using a fresh task-manager instance and initial scroll offset. This is authored navigation, not history restoration.
6. Closed with Alt+F4: exit code 0, without panic. Native window/surface/backend persisted through the successful transitions; cumulative render-frame counts continued while engine/view metrics restarted per document.

Native evidence covers failed destination validation, continued interaction, sibling-file navigation, destination reload and keyboard return. Different-directory/absolute/embedded behavior, pending-work/identity/pixel preservation and URI/share rejection remain headless evidence. Linux and physical monitor/trackpad changes remain unverified. Path syntax checks are not a filesystem sandbox; file access uses OS permissions and symlink/mount behavior. M7.1/M7.2 are complete; HTTPS loading and its security boundaries were separate work, recorded below.

## M8 HTTPS document loading — 2026-10-14

Implemented HTTPS CLI sources, URL-relative navigation and refresh, with a background loader and candidate-only document replacement. Window-title/stderr feedback adds no document state or bindings. Files and URLs have explicit source variants; remote navigation cannot select a local file. No address bar, Refresh button or history was added.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass: 84 tests (16 protocol, 25 engine, 43 browser), 0 failures |
| `cargo build --workspace` | Pass |
| `git diff --check` | Pass |

Five new headless browser tests cover URL resolution/source isolation, IPv4/IPv6 and mixed DNS restrictions, asynchronous failure/stale-result preservation, controlled HTTPS transport and timeout/DNS failure. The local TLS fixture uses a generated certificate and an explicit test-only trust/DNS override; production still verifies public roots and connector destinations. It serves both the hello document and the complete task manager through the actual streaming fetch path, then prepares the task manager in the native view without opening a window. A draft edit retains all runtime IDs. Tests reject untrusted certificates, HTTP errors/redirects, non-JSON MIME types, compression, invalid UTF-8 and oversized bodies both with and without Content-Length. Timeout and production localhost DNS rejection require no public internet.

App-level failures preserve modified state, node IDs, geometry, engine metrics and rendered pixels. Stale responses cannot consume a newer request or overwrite edits; synchronous replacement invalidates queued remote results. A successful remote candidate commits source/document together and retains the normal selective update path. Existing deeper reload/collection/scroll/focus tests and 10,000-node/record selectivity tests also pass. Protocol/engine navigation tests now accept HTTPS syntax while retaining the host-only, no-state/no-allocation contract and invalid-template checks.

Observed Windows native smoke through the computer-use skill:

1. A newly authored, non-sensitive counter fixture served by the [public HTTPS test service](https://httpbingo.org/) rendered natively. A click changed Count: 0 to 1; logs showed exactly one binding reevaluation and seven stable runtime nodes.
2. A URL-relative link to a document with invalid protocol fields reported validation failure while preserving Count: 1. The original button still worked and reached Count: 2.
3. A URL-relative HTTP 404 and an attempted native file destination both reported errors and retained Count: 2. The latter was rejected by source-aware resolution without filesystem loading.
4. F5 reloaded the original committed HTTPS source, restored Count: 0 and cleared error status in the same window. Source/instance logs confirmed the successful reload.
5. A maintainer-supplied HTTPS test document loaded with HTTP 200 and application/json, displaying title Test 1 and Hello World. F5 and Ctrl+R fetched that same URL again; the native window and cumulative renderer counters persisted while engine/view counters restarted.

The first synthetic service request returned HTTP 402 without a User-Agent; adding the browser User-Agent resolved it. The fallback hello page remained interactive through that startup failure. Automatic approval review rejected exporting the local task-manager file in a test-service URL; that command was not executed. A separately approved synthetic fixture containing no local project data was used instead. Full task-manager HTTPS loading is controlled headless evidence; the user's hosted document and synthetic interaction/failure recovery are observed native evidence.

Bounds are fixed: one active/one replaceable pending fetch, 10-second fetch deadline and 2 MiB uncompressed UTF-8 JSON body. Public DNS addresses are passed directly to the connector; redirects and system proxies are disabled. A queued replacement can wait for the preceding bounded fetch, and an uncancellable OS DNS call can delay later DNS work without blocking the UI. Compression, private-network applications, custom certificate trust/proxies and Linux native behavior remain unsupported or unverified. M8 is complete; M9 was separate work, recorded below.

## M9 browser controls and navigation history — 2026-10-14

Added a fixed native bar with Back/Forward/Refresh and an editable address, using an isolated browser Engine/View and the existing native controls. Navigation intent travels with remote request IDs; history/source update only after successful candidate preparation. No dependencies or document grammar changed. Browser focus traversal and viewport-origin painting/hit/caret conversion keep chrome separate from scrollable application content.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Pass: 87 tests (16 protocol, 25 engine, 46 browser), 0 failures |
| `cargo build --workspace` | Pass |
| `git diff --check` | Pass |

Three new browser regressions cover successful/failed history moves, fresh authored state, refresh without entries, forward-branch removal, adjacent duplicate avoidance and stable browser IDs across document replacement. Remote-result tests prove failed/stale history targets preserve source/address/history and edits; only explicit address entry can select a local file from a remote document. Existing M8 tests carry the new navigation intent while keeping their TLS, limits and atomic replacement coverage.

Chrome tests exercise Ctrl+L/select-all, independent address editing, Escape restoration, combined Tab/Shift+Tab traversal, disabled-button skipping, viewport sizing at 240/320/720 logical pixels, 1.25x hit conversion, document presses released over chrome, wheel routing and composite Vello pixels. Address editing leaves application binding/runtime/layout metrics unchanged. The bar stays fixed while document scrolling changes; the render check distinguishes bar background pixels from translated/clipped document pixels. Earlier input/layout/collection/large-document tests remain passing. Keyboard button focus uses a contrasting outline.

Observed Windows native smoke through the computer-use skill:

1. Started hello.json with disabled Back/Forward, Refresh and its absolute local address. Clicking the document button below the bar reached Count: 1 with exactly one binding reevaluation, six document nodes and five persistent browser nodes.
2. Ctrl+L selected the address. Physical keyboard entry of examples/task-manager.json and Enter opened the task manager and enabled Back. Scrolling the task manager left the bar fixed and content clipped below it.
3. Clicking Back returned to a fresh hello instance at Count: 0. Tab skipped disabled Back and focused Forward; Enter returned to the task manager with initial state and scroll offset zero.
4. Started with the maintainer-supplied HTTPS test URL. The bar displayed that committed URL and the native page showed Test 1 / Hello World. Clicking Refresh fetched the same source without changing history availability.
5. Tab showed a visible Back focus outline; Space returned to the embedded demo with an empty address. Clicking Forward refetched the HTTPS page in the same window.
6. Ctrl+L, physical entry of absent.json and Enter reported the missing local file. Test 1 / Hello World, the committed HTTPS address and Back/Forward availability remained intact. Refresh recovered through the preserved HTTPS source and cleared the error status.

The automation helper's literal text injection did not reach Winit editing, and punctuation injection mistyped a full HTTPS URL. Those attempts were not treated as successful URL entry; the mistyped source failed without losing Count: 1. Physical local-path typing was observed, and HTTPS address loading used the supplied URL at startup. Arbitrary HTTPS address submission, source restrictions and asynchronous history failure/stale-result behavior are automated evidence. No owner-reported keyboard acceptance, Linux GUI check or physical monitor/trackpad test is claimed.

Engine/View logs describe application work; rendered visit/paint counts include the five browser nodes. History stores only sources for this session. Back/Forward do not restore edits or scroll positions; clipboard, saved history, tabs and file picker remain deferred. M9 is complete; M10 is the next separate milestone.

## EX1a independent module feasibility — 2026-10-17

The [main plan](planning/JSON-Browser-Main-Plan-and-Roadmap.md) inserts EX1a/EX1b before M10. EX1a is complete with a proceed decision; its [completion record](planning/finished/ex1-local-calculations/EX1a-Independent-Module-Feasibility.md) contains the reproducible commands, hashes, limits, measurements and remaining integration work.

Fresh checks passed: repository formatting, Clippy with warnings denied, all 87 workspace tests and workspace build; separate host formatting/Clippy/build and eight host tests; guest formatting, Wasm Clippy/release builds for all seven variants and two native calculation tests. The complete component verification script passed, as did an isolated-source guest build and execution against the unchanged host binary. The normal workspace dependency tree contains none of the experiment's Wasmtime/WIT packages. Markdown, local links and whitespace checks passed for the changed documentation and experiment files.

Headless evidence covers interface/import rejection before initialization, normal/typed-error results, initialization/call/post-return limits, memory and stack traps, oversized output, repeated fresh stores and recovery on the same engine after failures. Existing HTTPS loopback tests required a network-enabled test run because the restricted environment stalled their local connections; all 87 passed in that run. No new native GUI interaction or rendering check was performed: EX1a changes neither browser interaction nor rendering. Browser module execution and EX1b acceptance remain unimplemented.
