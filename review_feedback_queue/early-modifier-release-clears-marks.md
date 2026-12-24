# Letting go of Shift or Cmd/Ctrl just before the mouse button opens the session and clears every mark

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user who is marking several sessions presses Shift+click or Cmd/Ctrl+click on a row but releases the key slightly
before the mouse button. Instead of marking, the app opens that session, throws away all existing marks and records the
session as seen.

## Details

Bucket: `high`. An ordinary timing slip loses the whole selection, switches the open session and marks it seen. The
marks can be rebuilt, so other is defensible; the reviewers split and the higher bucket is taken.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-core-3/f1`, `gui-list-nav-2/f1`. Source and contract analysis only,
unless the text says otherwise.

Location: `crates/gui/farhelm-gui/src/session_list/row.rs:531`

`row.rs:529-543`. The click handler takes the gesture from `event.modifiers()` (`row.rs:531`). GPUI returns the mouse-up
modifiers there (gpui-0.3.0 `src/interactive.rs:310-317`, `event.up.modifiers`). The same handler asks admission with
the mouse-down Shift state (`row.rs:534`). A Shift press starts a sweep (`row.rs:519-526`); `pin_drag.rs:1291-1300`
classifies a release that never left the row as `RowRelease::ShiftClick`; `admit_row_click` (`pin_drag.rs:1160`) admits
it because the press had Shift. `Gesture::from_modifiers` (`marking.rs:104`) then sees no Shift and returns
`Gesture::Open`, so `row.rs:539-542` calls `selection::switch_to` and `row_clicked` with Open, which clears the marks
(`marking.rs:788-800`). For Cmd/Ctrl nothing records the press's modifier, so the same early release opens and clears.

Contract: R-AE8SZ (`CONTRACT/session-list.md`) says "A Shift press that stays on its row is a Shift+click"; R-M35J3 says
Shift+click marks the range "without opening it"; R-TH1N5 gives open-and-clear to a plain click only. For Cmd/Ctrl,
R-XMZWD says Cmd/Ctrl+click toggles one mark and does not say which end of the click decides, so that half is an
interpretation. Opening is not neutral: it records the session as seen (R-G6GBH) and, by the user's own switch in an
active window, clears a blocked mark (R-KAMR0).

This is the only caller of `ClickEvent::modifiers` in crates/ (grep for `.modifiers()`, `up.modifiers`,
`down.modifiers`), so the fix is local.

Tests: the marking expectations in `shift_drag_tests.rs` release with the modifiers they pressed with (126-141 for the
click that stays in its row); `marking_tests.rs:78-101` tests `from_modifiers` alone. The mismatch is uncovered.

Verify: press with Shift on row c, release on it with no modifiers; expect the range marked and the open session
unchanged. Repeat with Cmd/Ctrl.

Fix: for `ClickEvent::Mouse` derive the gesture from `mouse.down.modifiers`; keyboard clicks stay Open.

Reviewer's suggested bucket: high, because an ordinary timing slip loses the selection, switches sessions and can clear
a blocked mark; the marks can be rebuilt, so other is defensible (a second reviewer suggested it).

Confidence: confirmed from source; not reproduced.

Possible cover: none known.

For Cmd/Ctrl, `admit_row_click` sees an ordinary click and admits it, with the same result as for Shift. For Shift the
code contradicts itself: the press is classified at mouse-down (`on_primary_press` calls `begin_sweep` when
event.modifiers.shift) and admitted by mouse.down.modifiers.shift (`pin_drag.rs:1155-1167`), only for the gesture to be
read as a plain click.
