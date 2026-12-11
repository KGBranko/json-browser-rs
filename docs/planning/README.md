# Planning index

The [main plan and roadmap](JSON-Browser-Main-Plan-and-Roadmap.md) remains the execution authority. This index explains where plans and evidence belong and makes outstanding verification visible.

## Current position

**Foundation phase: complete within scope through EX13, closed on 20 October 2026.** All implementation and acceptance batches in that phase are finished. This closure follows Branko's explicit decision to finish the phase and separate future work; its evidence and verification limits remain unchanged.

**P1 developer preview finished on 5 December 2026.** All nine acceptance items have recorded outcomes. The register identifies the revised scopes for hosted CI and the Windows trial, the independent-agent component trial, and the Linux desktop used for verification. [P1 acceptance register](Developer-Preview-Plan.md#acceptance-register-and-manual-handoff)

**OS1 public preview was published on 11 December 2026.** The [source pre-release](https://github.com/KGBranko/json-browser-rs/releases/tag/v0.1.0-preview.1) at `11f3408` passed an anonymous clone, Windows build, journal validation and a native journal restart check. The [release record](verification/os1-public-preview/Release-Plan.md) covers the tested revisions and the remaining private reporting check.

The [main roadmap's remaining optional directions](JSON-Browser-Main-Plan-and-Roadmap.md#optional-future-work-unselected) and P1's later-options table stay outside the planned preview acceptance. Signed EX3 consumers remain an optional proposal; no EX14 is selected. Existing verification limits do not create new acceptance tasks for the closed foundation phase.

**M8-M13 is complete within scope. C1-C4 combined Windows application acceptance passed on 18 October 2026.** The ordinary-browser public HTTPS document/images/API/restart workflow, local editing/clipboard/undo/persistence, narrow layout/navigation and reference-app accessibility now have observed evidence. See the [evidence index](finished/m8-m13-application-features/README.md) and [acceptance record with optional repeat instructions](finished/m8-m13-application-features/Acceptance.md). Other platforms and production/release readiness remain separate limits.

The workstream table below links the completed plans and their evidence. EX1-EX4 retain their local opt-in or standalone boundaries. EX5b records independent-agent reproduction with disclosed automatic context; human developer usability remains unverified by that completed scope. P1.7 records which parts of the Windows trial a human exercised. EX6-EX13 retain their package/checker/signature boundaries; EX13 does not integrate services into the browser.

## Folder layout

```text
docs/planning/
  README.md                               # navigation and status rules
  JSON-Browser-Main-Plan-and-Roadmap.md   # authoritative project roadmap
  Developer-Preview-Plan.md              # P1 umbrella and acceptance register
  active/
    vrt1-page-fidelity/                   # gaps from the VRT conversion
  verification/
    os1-public-preview/                   # private report form check
  finished/
    dx2-hosted-examples/                  # three reusable conference demos
    dx1-first-application/                # first application tutorial and checks
    b23-middle-click-autoscroll/          # scroll relative to the click point
    b22-viewport-culling/                 # skip offscreen drawing
    b21-removal-previews/                 # review matching rows before removal
    b20-basic-actions/                    # ten actions for forms and lists
    b19-document-confirmation/            # confirm before running a button action
    b18-document-alerts/                  # native alert button action
    b17-named-styles/                     # document-scoped reusable styles
    b16-document-text-selection/          # select and copy displayed text
    b15-history-scroll/                   # restore each visit's scroll position
    b14-document-links/                   # native links and background navigation
    b13-last-action/                      # inspect the most recent button action
    b12-inspect-element/                  # pick an element and inspect its reads
    b11-state-inspector/                  # inspect a live document's state
    b10-recent-documents/                 # reopen recently used local files
    b9-reopen-closed-tab/                 # recover the last closed tab in memory
    b8-file-drop/                         # open a document from Explorer
    b7-document-zoom/                     # per-tab zoom and native verification
    b6-session-restore/                   # reopen documents after a restart
    b5-browser-tabs/                      # session tabs and native verification
    b4-reload-on-save/                    # local authoring watch mode
    b3-numeric-input/                     # whole-number editor and journal verification
    b2-text-selection/                    # mouse drag selection and verification
    b1-browser-bookmarks/                 # browser bookmarks and native verification
    p1-developer-preview/                 # finished P1.1-P1.9 evidence
    core-browser-foundation/              # M0-M7.2 implementation record
    ex1-local-calculations/               # EX1a and EX1b B1-B5 evidence
    ex2-native-components/                # completed EX2 plan and EX2a/EX2b/EX2c evidence
    ex3-replaceable-services/             # completed local headless service proof
    ex4-custom-drawing/                   # completed local custom-paint/native proof
    ex5-language-interop/                 # EX5a and EX5b agent reproduction complete
    ex6-local-packages/                   # completed local package compatibility/integrity
    ex7-native-packages/                  # completed local native UI packages
    ex8-drawing-packages/                 # completed local custom drawing packages
    ex9-package-checker/                  # completed local headless package preflight
    ex10-signed-packages/                 # completed signed local EX1 packages
    ex11-signed-native/                   # completed signed local EX2 packages
    ex12-signed-drawing/                  # completed signed local EX4 packages
    ex13-signed-services/                 # completed signed standalone EX3 providers
    m8-m13-application-features/          # completed application plan and evidence
      M8-M13-Roadmap.md                   # completed umbrella plan
      Acceptance.md                       # passed C1-C4 and optional repeat steps
      m13-native-controls/                # controls, editing and accessibility
```

| Workstream | Current status | Entry point |
| --- | --- | --- |
| OS1 public preview | Published, signed-in reporter check pending | [Release and verification record](verification/os1-public-preview/Release-Plan.md) |
| DX1 first application | Tutorial and Windows checks finished on 11 December 2026. First-time developer trial deferred. | [Scope and verification](finished/dx1-first-application/README.md) |
| DX2 showcase examples | Published on 2doworx on 11 December 2026. All three live pages opened in JSON Browser on Windows. | [Scope and checks](finished/dx2-hosted-examples/README.md) |
| VRT page fidelity | Typography, responsive layout and section navigation checked on Windows. Display 2 checks cover external link handoffs, SVG, row grouping, a slow-connection comparison for visible images and Find in page on VRT and the task manager. Section-link Back and Forward passed at both zoom levels and preserved a field edit on a separate page. VRT and a second page matched their local typography over slow HTTPS at 100% and 200%. Receiving-app verification remains open. | [Gap plan, evidence and manual checks](active/vrt1-page-fidelity/Plan.md) |
| Named styles | Finished on 6 December 2026 | [Scope and verification](finished/b17-named-styles/Named-Styles.md) |
| Document alerts | Finished on 6 December 2026 | [Scope and verification](finished/b18-document-alerts/Document-Alerts.md) |
| Document confirmation | Finished on 6 December 2026 | [Scope and verification](finished/b19-document-confirmation/Document-Confirmation.md) |
| Basic form and list actions | Finished on 6 December 2026 | [Scope and verification](finished/b20-basic-actions/Basic-Actions.md) |
| Removal previews | Finished on 6 December 2026 | [Scope and verification](finished/b21-removal-previews/Removal-Previews.md) |
| Skip offscreen drawing | Finished on 6 December 2026 | [Benchmark and verification](finished/b22-viewport-culling/Viewport-Culling.md) |
| Middle-click autoscroll | Finished on 6 December 2026 | [Interaction checks and manual repeat](finished/b23-middle-click-autoscroll/Autoscroll.md) |
| Document text selection | Finished on 5 December 2026 | [Scope and verification](finished/b16-document-text-selection/Document-Text-Selection.md) |
| History scroll position | Finished on 5 December 2026 | [Scope and verification](finished/b15-history-scroll/History-Scroll.md) |
| Document links | Finished on 5 December 2026 | [Scope and verification](finished/b14-document-links/Document-Links.md) |
| Last action | Finished on 5 December 2026 | [Scope and verification](finished/b13-last-action/Last-Action.md) |
| Inspect element | Finished on 5 December 2026 | [Scope and verification](finished/b12-inspect-element/Inspect-Element.md) |
| Document state inspector | Finished on 5 December 2026 | [Scope and verification](finished/b11-state-inspector/State-Inspector.md) |
| Recent documents | Finished on 5 December 2026 | [Scope and verification](finished/b10-recent-documents/Recent-Documents.md) |
| Reopen closed tab | Finished on 5 December 2026 | [Scope and verification](finished/b9-reopen-closed-tab/Reopen-Closed-Tab.md) |
| File drop | Finished on 5 December 2026 | [Scope and verification](finished/b8-file-drop/File-Drop.md) |
| Document zoom | Finished on 5 December 2026 | [Scope and verification](finished/b7-document-zoom/Document-Zoom.md) |
| Session restore | Finished on 5 December 2026 | [Scope and verification](finished/b6-session-restore/Session-Restore.md) |
| Browser tabs | Finished on 5 December 2026 | [Scope and verification](finished/b5-browser-tabs/Browser-Tabs.md) |
| Reload on save | Finished on 5 December 2026 | [Scope and verification](finished/b4-reload-on-save/Reload-on-Save.md) |
| Numeric input | Finished on 5 December 2026 | [Scope and verification](finished/b3-numeric-input/Numeric-Input.md) |
| Mouse drag selection | Finished on 5 December 2026 | [Scope and verification](finished/b2-text-selection/Mouse-Drag-Selection.md) |
| Browser bookmarks | Finished on 5 December 2026 | [Scope and verification](finished/b1-browser-bookmarks/Bookmarks.md) |
| P1 developer preview | Finished within recorded scopes on 5 December 2026 | [Plan and acceptance register](Developer-Preview-Plan.md); [Linux D1 evidence](finished/p1-developer-preview/P1.9-Linux-Verification.md); [P1.7/B4 acceptance](finished/p1-developer-preview/P1.7-Windows-Preview.md); [P1.8 runtime evidence](finished/p1-developer-preview/P1.8-Component-Implementation.md); [P1.8 contract checkpoint](finished/p1-developer-preview/P1.8-Component-Contract.md); [P1.4 local evidence/scope revision](finished/p1-developer-preview/P1.4-Contributor-Foundation.md) |
| Core M0-M7.2 | Historical implementation and verification evidence | [Core record](finished/core-browser-foundation/JSON-Browser-M0-M7.2-Implementation-Record.md) |
| EX1 calculation experiment | Completed within its local opt-in boundary | [EX1 checkpoint](finished/ex1-local-calculations/EX1b-B5-Acceptance-and-Checkpoint.md); [runnable experiment](../../experiments/ex1/README.md) |
| Application M8-M13 | Complete within scope; C1-C4 passed on Windows | [Plan](finished/m8-m13-application-features/M8-M13-Roadmap.md); [evidence](finished/m8-m13-application-features/README.md); [acceptance record](finished/m8-m13-application-features/Acceptance.md) |
| EX2 native components | Complete within local opt-in Windows scope | [Parent plan](finished/ex2-native-components/EX2-Native-Components.md); [EX2a evidence](finished/ex2-native-components/EX2a-Composition-Feasibility.md); [EX2b evidence](finished/ex2-native-components/EX2b-Interactive-Events.md); [native acceptance and manual checklist](finished/ex2-native-components/EX2c-Native-Integration.md) |
| EX3 replaceable services | Complete within local headless scope | [Plan](finished/ex3-replaceable-services/EX3-Replaceable-Services.md); [evidence and optional repeat instructions](finished/ex3-replaceable-services/EX3-Service-Replacement-Evidence.md) |
| EX4 custom drawing | Complete within local opt-in Windows scope | [Plan](finished/ex4-custom-drawing/EX4-Custom-Drawing.md); [acceptance/manual repeats](finished/ex4-custom-drawing/EX4-Acceptance.md) |
| EX5a C guest | Complete within local headless scope; EX5b records later agent reproduction | [Evidence](finished/ex5-language-interop/EX5a-C-Guest.md); [runnable experiment and optional CLI repeats](../../experiments/ex5/README.md) |
| EX5b independent agent | Accepted within local headless agent scope; human usability deferred | [Author handoff](../../experiments/ex5/EX5b-Author-Handoff.md); [acceptance checklist](finished/ex5-language-interop/EX5b-Acceptance.md) |
| EX6 local packages | Complete within local opt-in EX1/Windows scope; headless and native A/B/rejection/recovery passed | [Evidence and optional manual repeat](finished/ex6-local-packages/EX6-Versioned-Local-Packages.md) |
| EX7 native packages | Complete within local opt-in EX2/Windows scope; headless and native A/B/rejection/cleanup/recovery passed | [Evidence and optional manual repeat](finished/ex7-native-packages/EX7-Native-Component-Packages.md) |
| EX8 drawing packages | Complete within local opt-in EX4/Windows scope; headless and native A/B/rejection/cleanup/recovery passed | [Evidence and optional manual repeat](finished/ex8-drawing-packages/EX8-Custom-Drawing-Packages.md) |
| EX9 package checker | Complete within local headless Windows scope; Rust/C/EX2/EX4 valid and rejection/recovery CLI cases passed | [Evidence and optional CLI repeat](finished/ex9-package-checker/EX9-Package-Compatibility-Checker.md) |
| EX10 signed EX1 packages | Complete within local opt-in EX1/Windows scope; signed A/B, rejection/repair and checker agreement passed | [Evidence and optional manual repeat](finished/ex10-signed-packages/EX10-Signed-EX1-Packages.md) |
| EX11 signed EX2 packages | Complete within local opt-in EX2/Windows scope; signed A/B/rejection/repair and checker agreement passed | [Evidence and optional manual repeat](finished/ex11-signed-native/EX11-Signed-EX2-Packages.md) |
| EX12 signed EX4 packages | Complete within local opt-in EX4/Windows scope; signed A/B/rejection/repair and checker agreement passed | [Evidence and optional manual repeat](finished/ex12-signed-drawing/EX12-Signed-EX4-Packages.md) |
| EX13 signed EX3 providers | Complete within standalone local headless Windows scope; A/B/rejection/repair and checker agreement passed | [Evidence and optional CLI repeat](finished/ex13-signed-services/EX13-Signed-EX3-Providers.md) |

## Status and storage rules

Workstream folder names must explain their subject without opening a file. Use an identifier followed by a plain description of **at most three words**, in lowercase with hyphens: `ex1-local-calculations`, `m8-m13-application-features`, `m13-native-controls`. Never use an identifier alone. Keep the same descriptive name when a workstream moves between status folders. The status folders `active`, `verification` and `finished` already explain their purpose.

Empty `active/` and `verification/` directories need not be tracked. Remove empty workstream directories left by completed moves; recreate them only when selected work needs them.

Create a future workstream folder only after concrete scope is selected; keep unselected ideas in the roadmap's optional section without placeholder plans.

P1's umbrella is kept directly in this directory at Branko's explicit request. Its status and acceptance remain recorded in the document and this index; future P1 batch plans/evidence follow the workstream folder rules below.

- **Planned:** an outcome is selected or ordered, with implementation still outstanding. A roadmap entry alone does not authorize implementation. Create a workstream folder under `active/` only when a concrete plan is selected; do not create empty placeholder plans.
- **In progress:** a selected plan has implementation or required automated checks outstanding. Keep it under `active/<workstream>/`.
- **Verification pending:** implementation is complete, but an explicitly listed acceptance check is unperformed, failed or awaiting its environment. Keep the umbrella plan and its finite checklist under `verification/<workstream>/`. Headless tests, observed native checks and user-reported acceptance must be labeled separately.
- **Finished within scope:** implementation and that plan's stated acceptance checks have evidence. Move its plan/evidence to `finished/<workstream>/`, retaining useful subgroups such as `m13-native-controls/`. If a broader application plan remains open, say so and link it; a finished slice does not automatically close its parent plan.
- **Deferred or outside scope:** identify the limitation and rationale. Cross-platform coverage, release readiness and unrelated optional checks do not silently become an endless acceptance backlog. Changing a closure boundary requires an explicit, recorded decision.

Finished records are dated evidence, not current task lists. Their original next-step statements, test counts and uncommitted-work notes describe the recorded run. They must not override the current index or be rewritten as if old checks were rerun. When moving a document, repair incoming links and its own relative links, including links from examples, experiments and AI guidance. Keep brainstorming and AI bootstrap archives in their existing reference directories.

Before closing a plan, record the tested revision, commands/results, native scenarios, limits and any external prerequisites. Do not mark an unperformed check passed or quietly relabel a required check optional. Updating plans does not itself run acceptance, start the next roadmap stage, commit code or authorize deployment.
