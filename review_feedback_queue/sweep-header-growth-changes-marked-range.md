# On Linux, the header growing at the first mark can change a Shift-drag's range at release

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Shift+dragging over sessions marks a range. The first mark swaps the list's header for a taller bar, which moves the
rows down under the pointer. If the user lets go without moving again, the range can end on a different row than the one
shown as marked.

## Details

Bucket: `other`. The marks after release are the ones shown and used later, and they are easy to redo.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-2/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-NX2GG allows a stale control whose result is trivially undone, but it is about controls
whose target changed, not marks that change at release. (CONTRACT/helm-connection.md R-NX2GG)

Location: `crates/gui/farhelm-gui/src/session_list.rs:1018`

While marks are shown the marked bar replaces the heading. The heading's icon buttons are 24 px (`HEADING_ICON_SIDE`,
`session_list.rs:1471`) and the bar's buttons use the 26 px toolbar size (`components/button.rs`), with the same band
padding. Both bands wrap, so the bar can also take another line in a narrow sidebar. A resample after layout is
scheduled only when the listed keys changed (`session_list.rs:1018`), which this swap does not do. `pin_drag_released`
then resamples against the shifted rows (`pin_drag.rs:1286`) and re-marks the range. The `drag_to` helper in
`shift_drag_tests.rs` notes that the first mark replaces the heading and re-reads positions before each move, so the
tests step around it. On macOS GPUI repeats the last move while the button is held, which corrects the marks before
release.

Verify: with a sidebar narrow enough to wrap the bar, press with Shift on b, move once to just inside c, draw, note the
marks, then release at the same point and compare.

Fix: resample an active sweep after any frame whose row geometry changed, not only a key change.

Reviewer's suggested bucket: other. The marks after release are the ones later actions use and show, and are easy to
redo.

Confidence: confirmed by source for the missing resample; likely for the shift itself, with two unverified premises:
that no taller item in the heading (its title button) hides the 2 px difference, and at which widths the bar wraps.

Possible cover: weak. `CONTRACT/helm-connection.md` R-NX2GG allows a stale control whose result is trivially undone, but
its text is about controls whose target changed, not marks that change at release.
