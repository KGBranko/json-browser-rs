# M11 — Server communication

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Date:** 17 October 2026.  
**Status:** Complete at the bounded reference-API checkpoint. M12 remains unstarted. Changes are uncommitted.

## Delivered

- Strict declarative `request` actions support GET/POST, a literal URL, optional JSON body with state snapshots, named top-level response mappings and existing loading/error state keys. Unknown fields, GET bodies, missing references and invalid feedback/destinations reject before node allocation.
- The engine produces one outbound snapshot and receives completion through a validated atomic state batch. Scalars retain their types; collections retain complete declared schemas. Bad responses preserve every data destination. Existing keyed runtime/Taffy nodes, exact actual-read subscriptions, same-value no-ops and EX1 output-conflict guards are retained.
- The browser admits one background application request with no backlog. It applies same-origin HTTPS and existing M8 public DNS/TLS/source/redirect/proxy restrictions, 10-second total network timeout and 2 MiB streamed response limit. Serialized bodies also stop at 2 MiB. Application-client retries are explicitly disabled, including POST; cookies, custom headers and authentication are absent.
- Loading/error feedback uses ordinary state bindings. All mapped values and feedback commit together; an existing binding reading several changed destinations evaluates once against final values. New keyed rows initialize against that final state. Body expansion failures report feedback without dispatch.
- Document generation and request identity reject obsolete results. Successful navigation/reload starts a new engine; failed navigation retains the live request. Old work retains the browser worker slot until completion/timeout, even across document replacement. Closing does not join the worker. A discarded/lost response cannot undo a POST already applied by a server.
- The [task manager](../../../../examples/task-manager.json) has explicit load/save buttons and inline feedback. Its [Python reference API](../../../../examples/serve_task_api.py), using only the standard library, serves examples and keeps validated tasks in memory until process exit. No automatic load/save, authentication service, durable store or M12 implementation was added.

The [format](../../../JSON_FORMAT.md) describes the full action contract and editing semantics. The [architecture](../../../ARCHITECTURE.md) records ownership and batch-notification details.

## Verification

The workspace-local Windows GNU Rust 1.99.0 toolchain passed:

```powershell
. .\scripts\use-local-rust.ps1
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
cargo clippy --workspace --all-targets --features ex1 -- -D warnings
cargo test --workspace --features ex1
cargo build --workspace --features ex1
python -m unittest discover -s examples -p test_task_api.py
```

Default tests: **110 passed, one manual native fixture ignored**. Opt-in EX1 tests: **125 passed, two manual native fixtures ignored**. The Python reference-API integration test passed. Cargo used `--offline`; no new package download was needed. `base64` is an existing locked package added only as a direct development dependency to generate PEM for the native TLS fixture. Required TLS/socket tests ran with loopback access outside the restricted sandbox. Incremental compilation was disabled to avoid the existing sandbox hard-link limitation. Markdown/local links and `git diff --check` passed.

Seven new headless regressions cover strict action/template validation, keyed response application, atomic multi-destination failure, final-batch binding evaluation, unchanged unrelated bindings, same-value no-ops, collection snapshots and body bounds, one-time dispatch/busy and stale IDs, source restrictions, actual GET/POST bytes, cookie/header absence, HTTP/MIME/compression/JSON/declared and streamed size/timeout failures, background completion-only state application and old-document worker capacity. Existing collection/layout/input/image/navigation and EX1 tests passed through the shared mutation/event paths. The Python test separately verifies serving the document, saving/loading tasks, and preserving server data after malformed/duplicate-key records.

### Observed native Windows session

The ignored `native_reference_api_acceptance` fixture was run manually and closed successfully after these observed flows:

1. Load tasks issued an actual HTTPS GET to the reference Python API and displayed **Tasks loaded from server**.
2. Marking the first task complete changed the counter from 0/2 to 1/2. Save tasks issued an actual HTTPS POST and displayed **Tasks saved to server**.
3. Reopening that task changed the local counter to 0/2; Load tasks restored the saved completed state and 1/2 counter.
4. The test-only invalid-response button requested the document JSON as an API response. Missing-field feedback appeared and tasks/counter stayed unchanged.
5. The test-only HTTP-error button requested a missing endpoint. HTTP 404 feedback appeared and tasks/counter stayed unchanged.
6. A subsequent Load tasks cleared the error and restored success feedback. The window closed and its reference-server process exited.

Debug records showed **64 runtime nodes created initially and none created/removed during these same-key loads/saves**. The completion that restored the changed `done` field evaluated the feedback/control/count/affected-task bindings once each. Same-value loading did not reevaluate unrelated task bindings. Existing headless identity tests supply the exact runtime/Taffy/subscription assertions; logs alone are not identity proof.

The native fixture preloads the example document and injects a temporary CA and loopback resolver **only into its application-request test client**. Production networking remains unchanged. Image loading/document fetch/navigation are not part of this fixture; image boxes remain placeholders. The real Python API, HTTP methods, TLS transport, native controls, worker, completion path and engine mapping remain in use. This is observed controlled-native evidence, not a public HTTPS deployment. Sustained slow-network interaction, alternate platforms/DPI and public hosting were not observed. Busy/loading, bounds, TLS/DNS policy and stale document behavior have separate headless coverage. M12 persistence remains separate; reference-server data disappears on process exit.

## Manual testing handoff

### Reproduce locally on Windows

**Setup:** Windows desktop, Python 3 on PATH and the README's Rust prerequisites. From the repository root, use `. .\scripts\use-local-rust.ps1` if using this checkout's provisioned toolchain, then run:

```powershell
cargo test -p json-browser native_reference_api_acceptance -- --ignored --nocapture
```

This opens **M11 TEST ONLY — reference HTTPS API**, starts the exact reference API on an ephemeral loopback port with a temporary certificate, and adds two failure-probe buttons. It does not install a certificate or change the production browser. Maximize the window to see task controls beneath the header. Close the window to stop the fixture/server.

| Steps | Expected result | Status |
| --- | --- | --- |
| Click Load tasks. | Success feedback appears; two initial tasks remain. | Observed natively; optional repeat. |
| Mark the first task complete, then click Save tasks. | Counter reads 1/2; success feedback confirms save. | Observed natively; optional repeat. |
| Reopen that task without saving, then click Load tasks. | The saved completed state and 1/2 counter return. | Observed natively; optional repeat. |
| Click Test invalid response and Test HTTP error in turn. | Each shows its failure; saved task data and counter stay intact. | Observed natively; optional repeat. |
| Click Load tasks again, then close. | Error clears, success returns, and browser/server exit. | Observed natively; optional repeat. |

### Ordinary browser and an existing HTTPS host

**Setup:** Python 3 and an existing public HTTPS origin with a certificate trusted by the browser. Start the reference API behind that origin's root:

```powershell
python examples/serve_task_api.py --bind 127.0.0.1 --port 8080
```

Forward the origin's root, including `/task-manager.json`, `/assets/` and `/api/tasks`, to that process using your existing TLS proxy. Alternatively, the script accepts `--cert CERT.pem --key KEY.pem --bind ADDRESS --port PORT` for direct TLS. Then run the ordinary browser with your actual `https://YOUR_HOST/task-manager.json` URL. Do not substitute localhost/private addresses; production source restrictions intentionally reject them. Hosting/certificate provisioning is outside this milestone.

Repeat the load/save/reopen/load sequence above. Expect the same round trip, with images loading from the same origin. Optional failure check: stop the API, change a task locally and choose Load tasks; expect visible request failure and preserved local data. Restarting the reference API resets its in-memory task array. **Status:** public hosting, direct-TLS script configuration and this ordinary-browser deployment sequence remain unperformed. The controlled native fixture and headless transport/server checks are the completed local acceptance evidence. No production deployment or authentication readiness is claimed.
