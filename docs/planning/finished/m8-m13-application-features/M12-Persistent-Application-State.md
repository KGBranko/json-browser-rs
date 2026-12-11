# M12 — Persistent application state

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Date:** 18 October 2026.  
**Status:** Complete at the bounded local-data checkpoint. Changes are uncommitted. M13 remains unstarted.

## Delivered

- Explicit `persist` selects existing scalar/collection keys; strict validation rejects unknown/duplicate keys, malformed declarations and persisted API loading/error feedback. The [task manager](../../../../examples/task-manager.json) selects only `tasks` and exposes **Reset local data**; its help explains local/server behavior.
- Browser-owned local storage isolates normalized absolute local paths and HTTPS origin/path identities. Query variants intentionally share a snapshot. SHA-256 filenames and version/identity checks prevent document-selected storage locations. Default platform folders and `JSON_BROWSER_DATA_DIR` are documented in the [format](../../../JSON_FORMAT.md) and [README](../../../../README.md).
- Restore validates the exact selected keys, types, input constraints and complete keyed collection schema before mutation/allocation from saved values. Invalid, oversized, incompatible or missing files retain authored defaults with status. Merely opening/closing does not replace a rejected snapshot.
- Changed selected values schedule a save after 250 ms without another selected edit. Same-value and unrelated writes do nothing. Successful replacement flushes the old document before restoring the destination, including same-source reload. Normal exit attempts to flush the latest committed values. Only selected state is serialized; runtime IDs, presentation, feedback, pending work and extension grants remain session-owned.
- Each envelope is bounded to 2 MiB through streaming read/serialization limits. Save writes/syncs/closes a unique same-directory temporary file and atomically renames it over the old file; failures preserve the old target. Failed saves retain live edits, block replacement and report title/stderr status. A later edit/transition/close retries; the timer does not spin. Normal close still exits after a failed save.
- Reset prevalidates authored selected defaults, removes the snapshot and restores through existing atomic state updates. Unselected state remains intact; pending debounce cannot recreate the reset snapshot. Reset rejects while the current engine has pending API/calculation work. Surviving keyed runtime/Taffy IDs, actual-read subscriptions and equal-write no-ops are preserved.

## Verification

The existing workspace-local Windows GNU Rust 1.99.0 toolchain passed:

```powershell
. .\scripts\use-local-rust.ps1
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
cargo clippy --workspace --all-targets --features ex1 -- -D warnings
cargo test --workspace --features ex1
cargo build --workspace --features ex1
```

Cargo used `--offline` and disabled incremental compilation for the existing sandbox hard-link limitation. TLS/socket fixtures ran with loopback access outside the restricted sandbox. Default tests: **118 passed, one existing manual native fixture ignored**. Opt-in EX1 tests: **133 passed, two existing manual native fixtures ignored**. No package downloads or new package versions were needed; serde and SHA-256 become direct browser dependencies. Markdown/local links, example JSON and `git diff --check` passed.

Eight new headless tests cover selection/action validation, all-or-nothing incompatible restore, exact key/type/schema/input checks, selective revisions, stable keyed IDs/subscriptions, pending-work reset rejection, normalized/isolated identities, selected-only file round trips and replacement, bounds preserving the previous file, corrupt-file fallback without auto-write, debounce/reload/restart/reset, save failure and blocked document replacement/recovery. Save-only operations leave engine IDs and metrics unchanged. Existing native presentation and optional worker regressions run in their respective workspace suites. These are headless assertions, not observed native disk-failure or HTTPS deployment evidence.

### Observed native Windows check

The ordinary default executable ran against `examples/task-manager.json`, using the isolated `target/m12-native-store` folder rather than the user-profile store:

1. Initial title reported no saved state; the counter read **0 / 2**. Local icon/banner loaded.
2. Maximizing and marking the first task complete changed the counter to **1 / 2**. The title subsequently reported **Saved local state**; the JSON envelope contained only `tasks`.
3. Normal close and restart with the same source/folder reported **Restored local state** and showed **1 / 2**.
4. **Reset local data** reported reset to authored defaults, returned to **0 / 2** and removed the snapshot.
5. Normal close and another restart still showed **0 / 2** with no saved-state status. The snapshot was not recreated. The app closed normally.

This observes native local save/restart/reset in the production app path. Rapid-close timing, corrupt/incompatible files, filesystem failure, identity isolation and exact engine identity/subscription behavior have headless coverage. HTTPS restart persistence, alternate platforms/DPI and slow-storage responsiveness were not observed natively. Existing M11 server transport was not re-exercised manually; its unchanged automated regressions passed.

## Manual testing handoff

**Setup:** Windows desktop and README Rust prerequisites. From the repository root, use a fresh isolated folder to avoid existing task data:

```powershell
. .\scripts\use-local-rust.ps1
$env:JSON_BROWSER_DATA_DIR = Join-Path $PWD 'target\m12-manual-state'
cargo run -p json-browser -- examples/task-manager.json
```

Keep the same PowerShell session, source and environment for each restart. Maximize to see task controls; no API server is needed for local persistence. Use a new folder name if this one already contains an earlier run. The override applies only to processes launched from this session; `Remove-Item Env:JSON_BROWSER_DATA_DIR` restores the default for subsequent launches.

| Steps | Expected result | Status |
| --- | --- | --- |
| Open with a fresh directory. | Default two tasks, 0/2, title says no saved local state. | Observed natively; optional repeat. |
| Mark the first task complete; wait at least a second. | 1/2 and Saved local state title; one JSON file under the isolated folder with only selected tasks. | Observed natively; optional repeat. |
| Close normally and run the same command again. | Restored local state title and completed first task, 1/2. | Observed natively; optional repeat. |
| Choose Reset local data. | 0/2, authored tasks, reset status; saved JSON disappears. | Observed natively; optional repeat using synthetic data. |
| Close and restart again. | Defaults remain; no stale save recreates the reset snapshot. | Observed natively; optional repeat. |
| Optional: edit tasks and press Refresh or open help then Back. | Selected tasks return; drafts, filters and scroll return to authored defaults. | Headless transition/reload coverage; this native sequence remains unperformed. |

No required user-only acceptance check remains for this scoped implementation. Optional public HTTPS checks use existing M8 hosting/TLS restrictions and the same origin/path on restart; query variants share data. No hosting provisioning is part of M12.

## Limits

Serialization and bounded local file I/O run synchronously on the state owner, so slow storage can pause UI and optional epoch ticks. This implementation does not promise bounded disk latency, crash/power-loss recovery, migrations, global quota, encryption or multi-process coordination (last successful writer wins). Abrupt termination may lose the latest debounce or leave a temporary file. Local path normalization does not resolve symlinks or all Unicode case aliases. Saving local data does not provide server durability or persist module authority. M13 controls/accessibility remain separate work.
