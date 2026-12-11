# Document confirmation

The [reading journal](../../../../examples/reading-journal.json) uses the [confirm action](../../../JSON_FORMAT.md#confirmation) to guard its saved-state reset. The button supplies a message and the action to run when the user chooses OK.

## Verification

On 6 December 2026, Windows UI Automation edited a book title and activated **Reset saved journal** using an isolated data directory. The native dialog displayed the journal's warning and blocked interaction with its parent. Cancel, Escape and closing the dialog each preserved the edited title and the saved file's hash. OK restored **The Rust Book** and removed the saved snapshot.

Headless tests reopened the journal after cancellation and after reset, and checked that a confirmed reset preserves the session's draft. Engine tests exercised the clicked repeat row, disabled sources, single execution, nested validation and component authorization. Native dialogs on other desktops remain unverified.

The CLI validated the journal. Workspace formatting, Clippy with warnings denied, tests and builds passed. The default configuration passed 214 tests with one existing fixture ignored. The all-features configuration passed 269 tests with three existing fixtures ignored. Each optional browser feature also compiled individually.

## Manual repeat

1. Copy `examples/reading-journal.json` to a new path and open that copy in JSON Browser. The copy has its own saved journal. Change the starter book's title.
2. Click **Reset saved journal** and choose **Cancel**. Repeat with Escape and with the dialog's close button. The edited title should survive each dismissal and reopening the copy.
3. Type a title in **New book** without adding it. Click **Reset saved journal** and choose **OK**. The starter book and its original note should return, and the draft should still be in the input. Reopen the copy and check that the starter book is still there.
