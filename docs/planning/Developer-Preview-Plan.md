# P1 - Open-source developer preview

**Created:** 20 October 2026, following Branko's request to turn the project review into a plan.

**Reviewed:** 20 October 2026 against source/loading policy, build features and planning rules. Clarified dependencies, loopback authority, build profiles and acceptance prerequisites; no implementation or acceptance was performed by this review.

**Finished on 5 December 2026.** The [acceptance register](#acceptance-register-and-manual-handoff) and linked batch records cover all nine items. A1-A3, B2, B3, C1 and D1 passed. B1 and B4 were accepted under the recorded scope revisions. Hosted CI remains deferred. Public distribution is a separate decision.

**Authority:** The [main roadmap](JSON-Browser-Main-Plan-and-Roadmap.md) remains authoritative. This is a separate workstream from the completed M0-EX13 foundation; its [evidence and limits](README.md) remain unchanged.

**Completed batch:** [P1.1 document scrolling and manual repeat](finished/p1-developer-preview/P1.1-Document-Scrolling.md). Implement one selected batch at a time; do not automatically continue through the table.

**Completed batch:** [P1.2 Open a local file and manual repeat](finished/p1-developer-preview/P1.2-Open-Local-File.md).

**Completed batch:** [P1.3 visible loading/errors and manual repeat](finished/p1-developer-preview/P1.3-Load-Feedback.md).

**Completed batch:** [P1.4 contributor foundation, local evidence and hosted-CI deferral](finished/p1-developer-preview/P1.4-Contributor-Foundation.md).

**Completed batch:** [P1.5 application authoring/validation and optional repeat](finished/p1-developer-preview/P1.5-Application-Authoring.md).

**Completed batch:** [P1.6 local API development, B3 evidence and optional repeat](finished/p1-developer-preview/P1.6-Local-API.md). P1.7/B4 closed on 5 December 2026.

**Completed batch:** The [independent-agent trial](finished/p1-developer-preview/P1.8-Independent-Author.md) passed on 5 December 2026, completing P1.8/C1 on Windows.

**Latest completed batch:** [P1.9 Linux desktop verification](finished/p1-developer-preview/P1.9-Linux-Verification.md). D1 passed on 5 December 2026.

## Goal and finish line

Give other people a practical native JSON browser they can run, write applications for, contribute to and extend. Support three distinct paths:

| Audience | Outcome |
| --- | --- |
| Application author | Build and debug a small JSON application from public instructions. |
| Extension author | Build different reusable components against a documented experimental interface without modifying the browser. |
| Browser contributor or fork author | Build the project reproducibly, understand its layers and modify them under an explicit license. |

P1 finishes when its browser essentials, contributor/author workflow, Windows preview artifact, reusable component pilot and one declared Linux environment have the evidence specified below. A Windows preview checkpoint can be accepted before the component and Linux phases; that checkpoint does not close P1.

This is a developer preview, not a stable SDK, production release, plugin marketplace or claim of support for arbitrary untrusted extensions. No deadline or performance promise is inferred from the plan.

## Starting point and reasons for this order

The review used clean revision `4719971`. The [architecture](../ARCHITECTURE.md), [format](../JSON_FORMAT.md) and [verification record](../VERIFICATION.md) describe the current implementation.

- Protocol and engine are separate libraries. Persistent runtime/Taffy IDs, actual-read subscriptions, equal-write no-ops and transactional replacement are established behavior worth preserving.
- The browser already supports local/HTTPS documents, stateful controls, images, API requests, persistence and native accessibility. Windows application acceptance is recorded; other platforms remain unverified.
- Document scrolling exists, but there is no visible scrollbar, file picker or in-window load-error presentation. History is session-only; bookmarks and tabs are absent.
- EX1-EX4 demonstrate independent modules. EX2 currently binds `label` and `completed` and emits a completion event; EX4 adds bounded drawing to that model. EX3 services remain standalone. These are proofs, not a general public component interface.
- The reviewed checkout has no tracked license, contributor guide or CI configuration. The ordinary browser cannot use the loopback reference API. Human developer usability is not established by EX5b's independent-agent reproduction.
- The review ran 65 protocol/engine tests successfully. It did not rerun browser/extension suites or observe the GUI. These results are background evidence, not acceptance for P1.

Make existing functionality approachable first. Then broaden one extension boundary using concrete components. Do not resume the package/signature sequence or rewrite the engine simply because this is a new phase.

## Phase and dependency map

| Phase | Recommended sequence | Checkpoint |
| --- | --- | --- |
| A - Browser essentials | P1.1 scrolling; P1.2 open file; P1.3 feedback | A newcomer can open, navigate and recover from a rejected document. |
| B - Developer workflow | P1.4 contributor foundation; P1.5 authoring; P1.6 local API; P1.7 Windows preview | Reproducible preview and documented application-author workflow. |
| C - Reusable components | P1.8 contract, implementation and independent reproduction | Two different component examples on one unchanged extension-enabled browser. |
| D - Linux verification | P1.9 one declared native Linux environment | Reproducible default-browser build and bounded native acceptance. |

The table is a recommended priority order, not a requirement to finish every preceding acceptance item before independent work can be selected. P1.7 requires P1.1-P1.6 acceptance. P1.8 needs P1.4/P1.5's build and authoring/versioning conventions, but does not depend on the P1.7 human trial. P1.9 needs the default-browser changes in P1.1-P1.6, but does not depend on P1.8's optional extensions or the Windows human trial. An unavailable external check stays pending without blocking separately selected work that does not depend on it.

P1.4 retains a prepared manual Linux protocol/engine job. Hosted execution is deferred until the maintainer resumes it. Such headless coverage would not establish P1.9 native acceptance. P1.9 verifies the default browser; Linux extension execution is outside its initial scope.

P1.1-P1.6 are **finished within their recorded scopes**, including P1.4's explicit local-scope revision; P1.7 is **accepted with the documented limits**. P1.8's **contract and runtime implementation are complete within recorded local Windows scope**, and **C1 passed with an independent agent**; P1.9/D1 **passed on Ubuntu X11**. Neither priority order nor a satisfied dependency authorizes starting another batch.

## P1.1 - Document scrollbar and page navigation

**Status:** Finished within scope; [implementation, A1 evidence and optional repeat](finished/p1-developer-preview/P1.1-Document-Scrolling.md). The scope below is retained as the accepted requirement.

**Outcome:** Long documents have discoverable pointer and keyboard scrolling.

**Included:**

- One visible vertical document scrollbar with a proportional thumb, minimum usable thumb size, drag interaction and track clicks. Hide it when content fits.
- Reuse `View` scroll offset, range, clipping and hit testing. Keep it outside application state and document JSON. Decide overlay versus reserved space once, document it and avoid obscuring interactive content.
- Add PageUp/PageDown and document Home/End navigation where the focused control does not consume the key. Preserve existing editor and select behavior; document the precedence.
- Clamp after resize, text growth/shrinkage, append/removal and document replacement. Cancel a drag on focus loss, close or replacement; never activate underlying content when using the scrollbar.
- Expose appropriate accessible scrolling information/actions and preserve focus reveal, wheel input and DPI coordinate handling.

**Excluded:** Nested/horizontal scrolling, smooth animations, virtualization and changes to textarea sizing.

**Acceptance:** A1 below plus focused regressions for range/geometry, input precedence and cancellation. Scrolling itself must not allocate/remove runtime nodes, reevaluate application bindings or reshape unchanged text; distinguish resize-induced layout from scrolling.

## P1.2 - Open a local file

**Status:** Finished within scope; [implementation, Windows A2 evidence and optional repeat](finished/p1-developer-preview/P1.2-Open-Local-File.md). The scope below is retained as the accepted requirement.

**Outcome:** Launch the browser and choose an application without typing its path.

- Add an accessible browser-owned Open control and Ctrl+O using a native file picker. Keep platform integration in the browser crate; choose a maintained integration compatible with the declared preview platforms during implementation.
- Route a chosen path through existing source validation and transactional navigation. Commit history/source only after successful loading.
- Cancellation leaves the document, edits, focus/source and history unchanged apart from the normal native dialog focus transition. Failure preserves the current application and reports through existing diagnostics, then P1.3's presentation.
- A user gesture may open a local file while viewing HTTPS content. JSON documents cannot invoke the picker or gain filesystem authority.

**Excluded:** Saving/exporting application documents, drag-and-drop opening, file associations and an installer.

**Acceptance:** A2 below, including paths with spaces/non-ASCII characters, cancellation, malformed files and successful Back navigation. Dialog results arriving after shutdown or a superseding operation must not commit stale navigation.

## P1.3 - Visible loading and errors

**Status:** Finished within scope; [implementation, Windows A3 evidence and optional repeat](finished/p1-developer-preview/P1.3-Load-Feedback.md). The scope below is retained as the accepted requirement.

**Outcome:** A person using a launched executable can understand a load failure without a terminal.

- Add a compact browser-owned status area with loading feedback and readable error details plus an explicit keyboard-accessible Copy details action. Preserve useful parser source/property paths; keep detailed stderr output for developers. General text selection and a new read-only editor control are not prerequisites.
- Distinguish the live source from a failed attempted source. Keep the valid application interactive; dismissing feedback must not change its data.
- Scope this batch to document load/validation/navigation feedback after the window has opened. Keep current invalid local CLI startup behavior (stderr and a nonzero exit) unchanged. Storage, clipboard and extension diagnostics remain outside this batch; do not expand it into a diagnostics framework.
- Bound displayed details, expose them to accessibility and provide keyboard access without stealing editor focus whenever status changes. New requests own their status; late results cannot replace newer feedback.

**Acceptance:** A3 below, including invalid JSON, a rejected source and a controlled request failure. Automated stale-response checks remain separate from observed native checks.

## P1.4 - Contributor foundation and CI

**Status:** Finished within revised local scope; [B1 evidence and explicit hosted-CI deferral](finished/p1-developer-preview/P1.4-Contributor-Foundation.md). On 20 October 2026 Branko chose local checks for now and deferred hosted jobs/clean hosted runner reproduction. Those checks are unperformed, not passed. The prepared workflow is manual-only; public security-form enablement remains a prerequisite for public distribution.

**Outcome:** A contributor can understand the rules, reproduce checks and know what can be reused.

- Branko selects an explicit open-source license before public redistribution. Add its text and consistent Cargo metadata after that decision; do not infer permissive or copyleft terms from the Linux analogy. Inventory required dependency/asset notices for the preview artifact. See [GitHub's licensing guidance](https://docs.github.com/articles/licensing-a-repository).
- Add concise contributor instructions: ordinary setup, the three crate responsibilities, required checks, focused regressions, native evidence, issue/PR expectations and the experimental compatibility policy. Include a simple security-reporting route chosen by the maintainer, without inventing contact details or response guarantees.
- Document application authoring, guest extensions and source-level forks as different paths. Point to the actual engine API and host code; do not promise a stable embeddable browser library or replaceable renderer API that does not exist.
- Retain a prepared manual CI workflow for workspace format, all-target Clippy, tests and build on a declared Windows toolchain, with relevant optional browser features and excluded hosts covered explicitly. Hosted execution and reproduction on fresh hosted runners are deferred; local equivalent checks and workflow review form the current B1 evidence.
- Retain the prepared Linux protocol/engine job and documented prerequisites. Activate it, and add browser build coverage when reproducible, only after hosted CI is resumed. Native usability still belongs to P1.9.
- Use checked-in lockfiles and a recorded toolchain. CI and newcomer setup must not depend on the maintainer's ignored local tool cache. Keep default builds free of optional Wasmtime hosts.

**Acceptance:** Revised B1 below accepts local checks, contributor/compatibility/license guidance, dependency/asset inventory review and validation of the prepared workflow. Hosted CI and clean hosted runner reproduction are deferred, not acceptance gates while deferred. No hosted MSVC/Linux or fresh-user result is claimed from local GNU checks. See the final B4 and D1 records below for the Windows trial scope and native Linux evidence.

## P1.5 - Application authoring and validation

**Status:** Finished within scope; [implementation, Windows B2 evidence and optional repeat](finished/p1-developer-preview/P1.5-Application-Authoring.md). The scope below is retained as the accepted requirement.

**Outcome:** An author can change a small application and diagnose a mistake using public instructions.

- Add a short first-application tutorial with one minimal copyable example, state binding, an action, running, editing, explicit reload and error recovery. Explain existing persistence/reload semantics; do not add hot reload.
- Add a local headless document-validation command using the existing protocol parser/validator, with clear diagnostic paths and documented success/rejection/usage exit codes. It must not create a window, send requests or execute guests. Distinguish grammar validation from authorization and runtime behavior; module-bearing documents still require separate host/package checks.
- Document format version 1 separately from experimental WIT/package versions. State what compatibility is supported and how future breaking changes will be announced. Existing `version: 1` is not a promise that all interfaces are stable.
- Add one small second application, such as a reading journal, built from existing supported behavior. Keep it bounded to editable records, a status/filter and selected local persistence. Record genuine authoring obstacles; do not add nested state, a new action language or layout machinery merely to make a showcase larger.
- Keep reference docs navigable by task, with milestone evidence linked separately. Editor schema/autocompletion can follow after this workflow is proven; a second hand-maintained validator is not required.

**Acceptance:** B2 below, including a successful run from a fresh author directory and a deliberate invalid field/value with an actionable diagnostic. The application example must work without an extension feature build.

## P1.6 - Explicit local API development

**Status:** Finished within scope; [implementation, Windows B3 evidence and optional repeat](finished/p1-developer-preview/P1.6-Local-API.md).

**Outcome:** Test a JSON document and its API locally without deploying a public HTTPS origin.

This is a new host-selected development mode, not a relaxation silently applied to ordinary browsing. Final CLI spelling must be recorded with implementation; no new flag shown in this plan is an existing command.

- Select a starting document and one literal loopback origin (scheme, address and port) explicitly at launch. The origin is the development authority boundary, allowing sibling documents such as the existing help page. Start with HTTP loopback; do not add self-signed TLS exceptions, private-network access or a general allowlist.
- A pending launch grant permits fetching and validating only the explicitly selected starting document. Activate ongoing document/image/API authority when that candidate commits successfully; an initial failure must not authorize the fallback page. Reload and successful same-origin navigation retain active authority; failed navigation preserves the live document and its existing authority. Successful navigation to a local file or permitted public HTTPS origin revokes it. Returning through history after revocation must not restore permission; explicitly relaunch the development session. Documents and remote navigation cannot opt themselves in.
- Use relative document/image/API references in the initial profile, retaining the existing shared JSON grammar. Resolve them against the selected source and check the resolved destination before each request. Images and API requests stay on the exact authorized origin. A document navigation may leave only through ordinary browser policy, with revocation on successful commit; another loopback address/port or private-network destination remains rejected.
- Apply the development policy consistently through source resolution, document/image/API workers and their HTTP clients. The current `Source::Https`, HTTPS-only client and fetch-time checks make this a coordinated host change, not a single validation bypass. Retain existing byte/time/type limits, no proxies, no redirects and stale-result isolation. Use no arbitrary hostnames/DNS in the first loopback profile.
- Keep ordinary HTTPS/TLS/public-destination behavior unchanged. The explicit starting HTTP URL is a host launch argument, not newly allowed absolute HTTP syntax inside arbitrary JSON. Never make an ordinary browser client globally accept HTTP because a separate development request exists.
- Show visible development-mode status. Use a distinct development storage identity including scheme, literal address, port and normalized document path; match existing query handling explicitly and never persist the grant. No direct document filesystem access, authentication, cookies or module authority is added; ordinary browser-managed application persistence remains supported.
- Document use with the existing Python reference API and provide precise launch commands after the mode is implemented.

**Acceptance:** B3 below. Controlled tests cover ordinary-mode rejection, initial-load failure without leaked authority, same-origin reload/help/Back, failed navigation preserving authority, forbidden resource destinations/redirects, revocation on successful departure, restart/storage isolation and stale-result rejection. This must exercise the ordinary executable with its declared mode, not rely solely on a test-only network client.

## P1.7 - Windows preview and newcomer checkpoint

**Status:** Finished within revised scope on 5 December 2026. See the [Windows trial and acceptance limits](finished/p1-developer-preview/P1.7-Windows-Preview.md).

**Outcome:** A reviewable Windows preview can be reproduced and used outside the maintainer's checkout.

- Prepare a portable default-browser release artifact with examples/assets, the Python reference API script, the authoring/validation/local-API instructions, version/revision identification, license/notices, checksums and exact build commands. Include supported/unsupported behavior. An installer, updater and code signing are not prerequisites for this bounded preview. Reproducible means a repeatable documented build here; bit-identical artifacts are not an acceptance requirement.
The original trial design below is preserved for context. The accepted B4 scope is recorded under Acceptance.

- Verify it in a declared clean user environment without Rust, Cargo or the workspace-local tool cache. Confirm any native runtime prerequisites rather than assuming independence from the build machine.
- Run the basic browser/tutorial/validator checks without Python. Separately install or declare the tested Python 3 prerequisite for the loopback API exercise on that machine. Ship commands and relative paths that work from the extracted archive; do not require the source checkout or expect a clean machine to have the API server already running.
- Record one human developer trying the application-author tutorial, validator, local API and error recovery from the supplied instructions. Capture questions, fix concrete documentation gaps and repeat only affected steps. AI reproduction may supplement this, but cannot be labeled human usability evidence.
- Public upload, release tagging and announcement are separate publication actions. This batch prepares and verifies the artifact; publication is not required to demonstrate the internal preview checkpoint.

**Acceptance:** B4 below plus completed P1.1-P1.6 acceptance. Branko explicitly accepted the observed second-PC checks and isolated agent counter/API exercises on 5 December 2026. Human counter/API usability and clean-machine details remain unverified.

## P1.8 - Reusable component pilot

**Status:** Contract sub-batch finished on 22 October 2026; see the
[contract/WIT](../COMPONENT_PILOT.md) and [checkpoint](finished/p1-developer-preview/P1.8-Component-Contract.md).
The [runtime implementation](finished/p1-developer-preview/P1.8-Component-Implementation.md)
finished within local Windows scope on 23 October 2026. The [independent-agent trial](finished/p1-developer-preview/P1.8-Independent-Author.md) passed on 5 December 2026, completing C1 and P1.8 within local Windows scope.

**Outcome:** A documented experimental interface supports different components and multiple instances on one unchanged browser.

Use a separately documented optional feature build for this pilot. The default P1.7 preview remains free of Wasmtime and is not expected to load these components. Implement the common host contract first, then freeze the extension-enabled executable for the A/B and independent-author checks. No component-specific browser modification is allowed after that freeze. Document the exact feature, guest build and mount commands; do not assume current EX launch flags already support the new interface.

Deliver three finite sub-batches, each selected separately:

1. **Contract:** Define declared typed properties, instance identity, semantic events and permitted host effects for two cases: a numeric rating control and a read-only progress indicator. Specify supported scalar types/ranges, rejection behavior, state ownership, lifecycle, keyboard/focus/accessibility and bounded presentation updates. Define how a changed property produces new composition/drawing data; EX4's existing static named frames alone do not establish arbitrary numeric visualization. Record concrete limits before implementing; do not design a universal component system.
2. **Implementation:** Build both components independently from host internals. Demonstrate at least two instances of the interactive control with separate bindings and the indicator updating from one selected value. Permit the required composition/drawing updates through the existing renderer, without paint-time guest callbacks or wholesale tree replacement. Guest effects remain checked host commits, never direct state access.
3. **Independent reproduction:** Supply the interface, build instructions and small conformance fixtures to an author outside the implementation work. Build compatible A/B variants and replace them on a fixed browser binary. Record author type, assistance, questions and artifact hashes. A human run establishes human extension-author usability; an agent run must retain the narrower technical-reproduction label and disclosed context.

Keep host-owned cleanup, explicit local authorization, finite execution/resource budgets, invalid-candidate recovery, exact subscriptions and stale-event rejection. Shared properties may be explicit; private instance data and ownership must not leak between mounts. Remove/remount must clean bindings, presentation data, pending effects and accessibility entries.

Version the new contract explicitly. Preserve existing EX proofs as dated evidence and retain their supported launch paths unless a separately recorded migration decision changes them. Define local packaging/checker compatibility only as needed for this pilot; do not silently reinterpret existing signed manifests or claim old signatures authorize a new interface.

**Excluded:** Converting all built-ins to registries, general host-state access, arbitrary reactive guest reads, remote distribution, EX3 browser integration, automatic service discovery, replacing the renderer and a stable public SDK.

**Acceptance:** C1 below. Both examples must work through the common contract without task-specific `completed` behavior or rating/progress-specific host dispatch. Property changes preserve surviving runtime/Taffy IDs. Explicit replacement may create new identities for the replaced component, but must preserve unrelated instances, application edits and their IDs; reloading the whole document is not a substitute. A successful reference build alone does not establish independent authorship.

## P1.9 - One verified native Linux environment

**Finished 5 December 2026.** The default browser passed D1 on the [declared Linux desktop](finished/p1-developer-preview/P1.9-Linux-Verification.md).

**Outcome:** The default browser can be built and used on a precisely declared Linux setup.

- Select and record one distribution/version, architecture, desktop/display protocol, font configuration and screen reader before implementation. Do not promise every distribution, both X11/Wayland or every accessibility stack.
- Document exact system prerequisites and build commands from a clean checkout. Reuse the protocol/engine and rendering architecture; isolate necessary platform adjustments in host/platform code.
- Verify local opening, scrollbar/keyboard navigation, editing/clipboard/undo, persistence, visible failures, local API mode and accessible control names/values/focus. Include basic observed screen-reader output in the selected environment.
- Check a normal HTTPS document using a declared public test origin; retain deterministic network-policy tests separately. This is a required D1 case. If the origin is unavailable, record that case as pending rather than treating a loopback run as public HTTPS evidence.
- Record native behavior separately from Linux CI, headless rendering and WSLg. WSLg-only evidence must be labeled accordingly and does not establish a native Linux desktop claim.

**Acceptance:** D1 below and the required default-browser code checks on the declared Linux environment. Add verified default-browser build/headless coverage to hosted Linux CI if the maintainer has resumed it; hosted execution is not an acceptance gate while deferred. GUI/reader evidence remains a separate required native run. If Linux fixes change shared browser code after the Windows preview checkpoint, rerun the affected Windows regressions and relevant native scenarios on the final revision; do not claim an earlier artifact tested those changes. Optional Wasm hosts, Linux distribution packages, macOS and broader desktop matrices remain outside P1.9.

## Acceptance register and manual handoff

**A1-A3 and B2 passed** on Windows on 20 October 2026; see [P1.1](finished/p1-developer-preview/P1.1-Document-Scrolling.md), [P1.2](finished/p1-developer-preview/P1.2-Open-Local-File.md), [P1.3](finished/p1-developer-preview/P1.3-Load-Feedback.md) and [P1.5 evidence/manual repeat](finished/p1-developer-preview/P1.5-Application-Authoring.md). **B1 is accepted within revised local scope**, with hosted CI explicitly deferred; see [P1.4 evidence/scope revision](finished/p1-developer-preview/P1.4-Contributor-Foundation.md). **B3 passed** on Windows on 21 October 2026; see [P1.6 evidence/manual repeat](finished/p1-developer-preview/P1.6-Local-API.md). **B4 is accepted within revised scope** in the [Windows trial record](finished/p1-developer-preview/P1.7-Windows-Preview.md); **C1 passed with an independent agent on Windows on 5 December 2026**, and **D1 passed on Ubuntu 24.04.5 with Xfce, Xorg and Orca**. Each completed batch records its revision, artifact/configuration, exact commands, observed results and remaining limits. Maintain the batch status and this register together.

### Setup for browser checks

From the repository root with the documented Rust prerequisites:

```powershell
cargo build --workspace
cargo run -p json-browser -- examples/scrolling.json
```

The optional local Rust helper in the developer README is for an already provisioned checkout. It must not be a prerequisite for clean-user acceptance. Use a disposable directory for edited/invalid JSON fixtures. For persistence checks, set `JSON_BROWSER_DATA_DIR` to a dedicated test directory so personal application data is unaffected.

For local API acceptance, install or declare the tested Python 3 version and start the existing server separately. These paths are from the repository root; P1.7 must supply equivalent commands for its extracted archive:

```powershell
python examples/serve_task_api.py --bind 127.0.0.1 --port 8080
```

In a second terminal, run `cargo run --locked -p json-browser -- --dev-loopback http://127.0.0.1:8080/task-manager.json`; the [B3 handoff](finished/p1-developer-preview/P1.6-Local-API.md#optional-manual-repeat) includes isolated state and expected results. Ordinary launches without this mode still reject loopback HTTP. P1.5 implemented `json-browser --validate FILE.json` for local grammar checking; see the [tutorial](../FIRST_APPLICATION.md). P1.8 guest build, explicit grant/mount commands, function-key operations and expected manual results are documented in the [component pilot guide](../../experiments/component-pilot/README.md).

| ID | Steps after implementation | Expected result | Required evidence |
| --- | --- | --- | --- |
| A1 - passed, Windows 20 October 2026 | Open `scrolling.json` in a short window; use wheel, thumb, track and page keys; resize; remove the tail. Repeat keyboard precedence with `textarea.json` and `controls.json`. | Correct range/clamping and hit targeting; no click-through; editor/select keys retain their meanings; unchanged application state and identities during pure scrolling. | [Headless tests, native pointer/keyboard, inspector and Narrator reveal/announcement evidence](finished/p1-developer-preview/P1.1-Document-Scrolling.md). Numeric accessibility dispatch is headless; direct helper numeric setting is unavailable. |
| A2 - passed, Windows 20 October 2026 | Launch the embedded demo; use Open/Ctrl+O for a valid file, cancel another selection, then choose invalid JSON; use Back after a successful navigation. | Valid file opens and history commits once; cancellation/rejection preserves the live app; no document-triggered picker authority. | [Source/navigation/stale-result regressions and observed native dialog/focus evidence](finished/p1-developer-preview/P1.2-Open-Local-File.md). |
| A3 - passed, Windows 20 October 2026 | Edit a live application; attempt malformed JSON and a controlled failed load through the open window; read/copy/dismiss details; load a repaired file. | Error is readable and accessible, identifies the failed attempt, preserves live edits and clears/replaces correctly on recovery. Existing CLI startup failures still exit with stderr. | [Headless status/stale-result regressions; native display, clipboard/keyboard and Narrator Speech recap evidence](finished/p1-developer-preview/P1.3-Load-Feedback.md). |
| B1 - accepted, revised local scope 20 October 2026 | Run local workspace/feature/host/guest checks; review contributor setup, compatibility/license guidance, workflow and dependency/asset inventory. | Local checks pass; instructions use ordinary tooling and checked-in locks; hosted execution remains manual and deferred. | [Recorded local GNU checks and review; hosted MSVC/Linux and clean hosted runner reproduction are unverified](finished/p1-developer-preview/P1.4-Contributor-Foundation.md). See B4 for its final scope. |
| B2 - passed, Windows 20 October 2026 | Copy the tutorial into a fresh directory; validate/run it; change state/action/text; introduce an unsupported field and then fix it; run the second example. | Successful authoring with existing format; actionable rejection and recovery; validation has no window/network/guest execution. | [Executable CLI/journal regressions and observed native tutorial/recovery/journal persistence](finished/p1-developer-preview/P1.5-Application-Authoring.md). See B4 for the limits of human observations. |
| B3 - passed, Windows 21 October 2026 | Start the reference API; confirm ordinary-mode rejection; explicitly launch the selected loopback app; load images and Load/Save tasks; use same-origin help/Back/reload; stop/restart API; test a failed navigation, then commit a departure and attempt to return. | Same-origin navigation retains authority; failed navigation preserves it; successful departure revokes it. Forbidden resources and implicit reauthorization fail. Requests recover and production policy stays unchanged. | [Controlled policy/identity/storage/executable tests and observed default-browser B3 scenarios](finished/p1-developer-preview/P1.6-Local-API.md). Initial failure, alternate identities and stale races are headless; native transport used IPv4. |
| B4 - accepted with limits, 5 December 2026 | Human second-PC launch, journal persistence and scrolling. Agent counter and local API exercises. | Branko accepted the observed scope. Human tutorial/API usability and clean-machine particulars remain unverified. | [Archive identity, results and closure decision](finished/p1-developer-preview/P1.7-Windows-Preview.md) |
| C1 - passed, independent agent on Windows | Freeze the extension-enabled host; independently build the two components; mount multiple instances; change one binding; replace one A instance with B; reject an incompatible candidate; remove/remount. | One common contract works without host changes after freeze. Property updates preserve IDs; explicit replacement affects only its target; invalid candidates preserve the live app; no stale-effect/resource leaks. | Conformance/failure tests, feature/build commands and fixed-host hashes, disclosed [independent-agent trial](finished/p1-developer-preview/P1.8-Independent-Author.md) and observed Windows interaction/accessibility. |
| D1 - passed, Ubuntu X11, 5 December 2026 | Build on the declared Linux desktop; repeat A1-A3, editing/clipboard/undo, restart persistence, B3 and the required public HTTPS case; inspect semantics and use the chosen screen reader. | Default browser works within the named environment; failures recover; application data stays isolated; accessible roles/values/focus and basic speech agree. | [Build, native desktop and Orca evidence](finished/p1-developer-preview/P1.9-Linux-Verification.md). Shared code was unchanged. |

B4 closed by explicit scope revision. Human counter authoring and API usability remain unobserved. C1 requires independent technical reproduction; its author may be human or an explicitly disclosed independent agent. Do not broaden either claim beyond the evidence obtained.

### Automated checks and completion rules

For each code batch, run the repository's required checks:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

Add equivalent explicit checks for changed excluded experiment crates and relevant feature combinations. Test real invariants and failure paths; do not mirror implementation or rerun unchanged matrices without a concrete reason. Browser tests without a window are headless evidence, not observed GUI acceptance.

For documentation-only batches, check Markdown, local links and `git diff --check`; do not rerun application checks. Update implementation docs when behavior actually changes, and provide exact manual setup/steps/expected results with performed/pending labels after every applicable implementation.

Keep this umbrella directly at `docs/planning/Developer-Preview-Plan.md`, as Branko requested on 20 October 2026. Its location does not indicate completion: maintain its explicit status and acceptance register here. When implementation is selected, group batch plans/evidence under `active/p1-developer-preview/`, then `verification/p1-developer-preview/` or `finished/p1-developer-preview/` according to the planning index. Mark the umbrella verification pending when implementation is complete but required acceptance remains, and finished only after A1-D1 and the stated batch checks have evidence, or an explicit recorded scope revision changes the boundary. Update indexes and links when moving batch records. A finished sub-batch or Windows preview never automatically closes the parent.

## Decisions and dependencies before affected work

| Decision or prerequisite | Needed by | Handling |
| --- | --- | --- |
| Next implementation batch | Future work | [Browser bookmarks](finished/b1-browser-bookmarks/Bookmarks.md) was selected separately after P1. |
| License choice and security-report contact | P1.4/P1.7 | Branko selected MIT OR Apache-2.0 and GitHub private vulnerability reporting on 20 October 2026. The repository was private during P1. The [OS1 release record](verification/os1-public-preview/Release-Plan.md) tracks verification of the reporting form on the public repository. |
| Hosted CI availability and declared Windows toolchain | Deferred | Branko deferred hosted execution on 20 October 2026. Keep the prepared workflow manual-only; record actual runners/results if execution is later resumed. Local checks remain required. |
| Loopback implementation across source/client/workers/storage | P1.6 | Implement the explicit origin/lifecycle rules above without relaxing ordinary clients or shared document syntax. |
| Clean Windows environment, Python for API exercises and human application author | P1.7 | B4 accepted within its revised scope. The trial record distinguishes human observations and agent checks. |
| Typed component contract, explicit limits and optional host build | P1.8 | See the [contract](../COMPONENT_PILOT.md), [build/mount guide](../../experiments/component-pilot/README.md) and [October runtime evidence](finished/p1-developer-preview/P1.8-Component-Implementation.md). The independent author trial used the frozen executable below. |
| Linux desktop, reader and HTTPS fixture | P1.9 | Ubuntu 24.04.5 x86_64, Xfce/Xorg, Orca and a public HTTPS fixture were verified in D1. |

**Frozen Windows executable for C1 (5 December 2026).** The October binary could not be located. The locked offline debug build at `074af7a` used Rust 1.99.0 with the `component-pilot` feature. Its SHA-256 differs from October's. The build output and retained copy at `artifacts/component-pilot/json-browser-pilot.exe` both hashed to `5d147e9726044de08fcdc24739639d39e1f9ae021b1bf9877e33dd2dfeb3d6db`. The retained executable validated the pilot document and recognized the pilot launch option. The [independent-agent trial](finished/p1-developer-preview/P1.8-Independent-Author.md) records the December native run on this executable.

## Later options, outside P1 acceptance

These ideas are retained from the review, not an automatic second backlog. Select a concrete outcome before creating another workstream.

| Option | Smallest useful next boundary or reason to defer |
| --- | --- |
| Bookmarks | Selected after P1 for save, open, rename and remove. See [browser bookmarks](finished/b1-browser-bookmarks/Bookmarks.md). |
| Tabs and session restoration | [Browser tabs](finished/b5-browser-tabs/Browser-Tabs.md) and [session restore](finished/b6-session-restore/Session-Restore.md) finished after P1. |
| Theme and visual polish | Improve specific readability/contrast issues encountered in acceptance. Defer extensive skinning, animation and a general theme API. |
| Drag selection, IME and additional inputs | [Mouse drag selection](finished/b2-text-selection/Mouse-Drag-Selection.md) and [whole-number input](finished/b3-numeric-input/Numeric-Input.md) finished after P1. IME and further input types remain optional. |
| Richer layout or nested scrolling | Choose one concrete application requirement before expanding the protocol/layout surface. |
| Nested data, richer actions or authentication | Use obstacles from the second application or external authors as evidence; do not add a scripting language or universal data model speculatively. |
| Schema/autocompletion or developer inspector | Start with validator/tutorial feedback; derive tooling from the authoritative format where feasible and avoid divergent validation rules. |
| Performance and rendering changes | Measure native layout, shaping, frame time and memory on a representative workload first. Engine-only 10,000-node tests do not prove native frame performance. No GPU/backend rewrite, virtualization or incremental rasterization without an observed need. |
| Alternative hosts and distributions | Preserve separable layers and document source-level adaptation. Extract a public host library only for an actual second host; no universal runtime/backend abstraction now. |
| Services, packages and distribution | Browser EX3 integration, signed consumers, remote package delivery, registries, updates and key lifecycle remain separately scoped optional work. Existing local signatures do not imply remote-distribution readiness. |
| Stable SDK, more languages and more platforms | Revisit after component authorship and declared platform evidence. Rust/C proofs do not establish every language; one Linux setup does not establish all desktops. |

Stop after each selected batch's outcome and checks are complete. Record useful discoveries here or as future proposals without silently adding requirements or reopening finished M0-EX13 plans.
