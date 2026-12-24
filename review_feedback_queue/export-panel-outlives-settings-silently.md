# On a Mac, Save in the export panel writes nothing and says nothing once Settings has closed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, press Export configuration, then close Settings, or let Farhelm reconnect to its helm, while the system's Save
panel is still open. The panel stays on screen. Choosing a place and pressing Save there writes no file, and nothing
tells you. Someone moving to a new machine can believe they have their export.

## Details

Bucket: `high`. The user can believe they have an export that was never written, and learn it only when it is needed.
Recorded high rather than other because the silent result is a missing backup. It would be highest only if someone wiped
the old machine on the strength of it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-core-3/l7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-YBFYG (settings/INTERNALS.md) says closing Settings drops a pending panel's task, but
neither that the panel stays up nor that the export is silently dropped. The queued
trailing-config-import-modeless-open-panel.md is about the import's Open panel.

Location: `crates/gui/farhelm-gui/src/settings/transfer.rs:240`.

- holds_close() returns false in Phase::Choosing (crates/gui/farhelm-gui/src/settings/transfer.rs, about 240-245), so a
  close goes ahead while the panel is open.
- The page owns the panel's task in _work (transfer.rs:215-217, 305). When the page goes, the receiver of the panel's
  answer goes with it.
- On the Mac the panel does not go. gpui presents it with beginWithCompletionHandler, not as a sheet or app-modal
  (vendor/gpui_platform_macos/src/platform.rs, prompt_for_new_path, about 925-1000), and nothing closes it when the
  receiver is dropped. The completion handler then sends to a dropped receiver and ignores the error
  (`_ = done_tx.send(...)`).
- The project already relies on the window being usable behind the panel: the test docs for the opt-in lock say
  'Settings stays usable behind the Save panel on macOS' (crates/gui/farhelm-gui/src/settings/transfer_tests.rs:334).

Two routes: (a) click the Farhelm window behind the panel and press Escape or Close; (b) no user action, when the UI
connection breaks: session.rs receive() calls layers::close_all, which closes Settings. Route (b) does post the general
connection notice, which says nothing about the export.

The Open panel for an import is dropped the same way, with less harm: nothing was going to change yet.

On Linux the portal request is sent as modal (vendor/gpui_platform_linux, about 899-903), so route (a) depends on the
desktop honoring that; route (b) applies there too.

Spec: R-NR1D5 has a close wait 'for a configuration export', which does not say whether choosing the destination counts.
R-YBFYG (settings/INTERNALS.md) and the module docs say closing drops a pending panel's task. That records the choice
but gives no reason and does not mention that the panel stays up and answers nobody.

Verify: in transfer_tests.rs, press Export with no panel hook, close Settings, then answer the panel, and check that
nothing is sent and nothing is said.

Fix: keep the pending export alive outside the page and report its outcome, or refuse the close while a panel is open,
or post a notice when a panel answers after its page has gone.

Confidence: likely. The dropped answer is confirmed from source; the unverified premise is that AppKit leaves the panel
usable after Settings closes, which was not observed.

Possible cover: R-YBFYG describes dropping the task, without accepting the silent result.
