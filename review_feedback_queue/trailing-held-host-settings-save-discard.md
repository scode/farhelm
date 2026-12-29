# A held Host settings Save or Discard can act on tunnel edits made after mouse-down

Reviewed commit: 0b965189a601aaa9b7118da23b1b2a7c219506b0

## TLDR

Holding Save while editing a tunnel by keyboard can save the later values and reconnect the host on release. Discard can
similarly throw away the later edits.

## Details

Review misc-7/l4 at 0b965189a601aaa9b7118da23b1b2a7c219506b0 introduced the presentation-only check. Reviewed
f2a010120c22efe71f3290db85f5e2f4c8cbdc7c retains it in the changed Save closure.

crates/gui/farhelm-gui/src/hosts/INTERNALS.md:230-235 R-VJ0D4 explicitly requires a press beaten by an edit to do
nothing. In hosts/settings/tunnels.rs:212-231,248-279 the footer captures a new action for each draft but keeps the same
button IDs and uses shown(). A dirty port can change to another valid dirty value by keyboard while the pointer is down
(Tab back to the field if needed). The pinned footer stays present. After presentation, the new snapshot is shown and
matches the live draft. vendor/gpui/src/elements/div.rs:3130-3155,3273-3309 retains the pending down in element state
and dispatches to current listeners at release. Further verified both callbacks by blame and the stable button ID at
components/button.rs:1242, with no draft-specific parent in hosts/settings.rs:1599-1637. Compare
hosts/settings/tests.rs:3589-3613 which switches pages, changing IDs. Check this same-page case across a presented frame
for both buttons. Use prompt.rs:1497-1502 shown_before_press(cx), which checks the original down even across intervening
keys (focus.rs:419-439). Retain the current equality checks.

Suggested bucket: other, unusual held-click timing and recreatable form edits. Confidence: confirmed from source, no
execution.

Possible coverage: R-5NHH8 does not cover a held press spanning fully presented frames with a named guard (R-YT23K).
Same mechanism as held Dismiss, with no upload loss here.
