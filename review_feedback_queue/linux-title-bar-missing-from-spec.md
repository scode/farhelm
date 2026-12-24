# The rules never describe the title bar Farhelm draws on Linux, and one read literally forbids it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On GNOME, Farhelm draws its own title bar with Minimize, Maximize and Close, and dragging or double-clicking it moves or
zooms the window. That is useful and works as designed. The rulebook does not mention it, and one rule says the Linux
window gains no such behavior, so someone who follows the rules could remove it and leave GNOME users with a window they
cannot move or close with the pointer.

## Details

Bucket: `other`. Spec text only; the shipped behavior is deliberate.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-shell-4/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The parity document lines above record the decision, but that is a migration record, not a
rule.

Location: `crates/gui/farhelm-gui/src/desktop/linux_title_bar.rs:1`.

`CONTRACT/desktop-chrome-and-ui.md:41`, R-ZF97Y: 'The Linux window layout keeps its existing appearance and gains no
title-band drag or zoom behavior.' Its detail (303-306) adds nothing. `linux_title_bar.rs:1-12` says the drawn bar is
'recorded as a deviation from R-ZF97Y', and draw() wires drag and zoom through `title_band::title_bar_row`
(`title_band.rs`, `title_bar_row`). A search of the CONTRACT and module spec files for title bar, compositor and
decorations finds no rule for the bar, only the scope line of `desktop/CONTRACT.md`. The decision is written in
`docs/gpui/parity/desktop-integration-and-linux-packaging.md:382-386` and 438-440, a migration record, while `AGENTS.md`
calls the spec tree authoritative. Rules that lack it: when the bar shows, its three buttons, that Close on the main
window quits the app, that drags and button clicks leave focus alone, and that the minimum size grows by the frame and
the bar.

Verify: read R-ZF97Y beside `linux_title_bar.rs:1-31`.

Fix: a rule for the drawn bar in desktop-chrome-and-ui, with the tests in `linux_title_bar/tests.rs` cited, and R-ZF97Y
limited to the app's own rows.

Confidence: confirmed.

Possible cover: The parity document lines above record the decision, but that is a migration record, not a rule.
