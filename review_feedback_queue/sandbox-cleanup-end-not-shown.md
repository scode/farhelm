# The leftover sandbox list keeps saying "Cleaning up" after a slow cleanup has ended or failed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You delete a leftover sandbox and Tensorlake is slow. After 20 seconds Farhelm says the cleanup carries on and that the
list shows how it ends. The list then says "Cleaning up" for as long as Settings stays open, also after the cleanup has
failed. The error and Retry cleanup appear only after Refresh or reopening Settings, so a sandbox that may still be
billed looks as if it is being handled.

## Details

Bucket: `other`. Refresh or reopening Settings shows the failure, which is kept, but nothing announces a failed cleanup
whose sandbox may still be billed. That last point could argue for high.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-4/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-JGA4K, R-7XK88 and R-M4MM3 say running and failed cleanups are shown, and R-R2Y93 covers
only a key Test. None accepts showing a cleanup as running after it ended. The no-re-read choice of 2026-11-15 is a code
comment.

Location: `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:213`.

The helm's route is written on the assumption that Settings is told. The doc of delete() in
crates/farhelm-helm/src/tensorlake/orphans.rs says 'the feed bump at the end makes Settings read the listing again', and
the 504 text says 'Sandboxes not on this helm shows how it ends'. The bump does nothing for the window. It only makes
the helm's UI channel re-read its pushed collections and send the differences (crates/farhelm-helm/src/ui_channel.rs,
run() and changes()); the leftover list is not a pushed collection, so nothing is sent. On the window side follow_fleet
(crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:213) reads the list only when the set of Tensorlake host
IDs changes, and the module docs say it is never read on other changes, a deliberate narrowing of the old app's re-read
on every notice. The one automatic read follows the 504 at once, while the cleanup is normally still running.

Route: Settings, Tensorlake, Delete, confirm, termination or snapshot deletion takes longer than 20 seconds, then the
cleanup fails or succeeds. Partly softened: hovering the unavailable 'Cleaning up' button says to click Refresh.

How to verify: grep the readers of the orphans route in the GUI and the collections the channel pushes; no test covers a
cleanup ending after the 504.

Fix: push cleanup state or a counter the list can follow, or have the list read again when a running cleanup ends; at
least say 'Refresh' in the 504 text and correct the helm's doc.

Confidence: confirmed from source, not run.

Possible cover: R-R2Y93 covers only a key Test. R-JGA4K and R-M4MM3 say running and failed cleanups are shown, and
R-7XK88's detail says 'The list shows the cleanup as running until it ends'; none accepts showing it as running after it
ended. The module docs record the no-re-read decision (2026-11-15), which is a code comment. The red message that stays
after a Refresh is a separate finding.
