# A highlighted search result that is refused draws gray text on the blue selection

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In Replace with or Restart with, type a host, folder or template the dialog will not change. The highlighted result's
second line, such as 'Connected · Switch host', and its icon are gray on the blue selection, which is close to
unreadable in light mode.

## Details

Bucket: `other`. The row's title stays readable and Enter explains the refusal.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-search-2/f6`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/launcher/view/search/start.rs:618`

draw_search_rows passes typed_choice selected && !disabled as `selected` and the real highlight as `filled`
(view/search.rs:1191-1202). For every row except recent setups, typed_choice picks its inks from `selected` (row_inks
near start.rs:618), so a refused highlighted row gets the resting inks. OptionRow still fills it with the accent color,
because it is given the real highlight, and also draws it at 0.55 opacity (components/option_row.rs). Only the
experimental badge uses `filled`. The title has no color of its own and keeps the row's white.

Contrast computed from theme.rs, before the opacity: light fg_1 0x4f5a70 on accent_fill 0x4a63d8 is about 1.3 to 1; dark
0xa2aabb on 0x5268d0 is about 2.1 to 1. Recent setups do not have this problem: they pass `filled` into recent_choice,
whose inks follow it.

Route: Replace with at a width that shows the side pane, type host: and another host's name. The first match is
highlighted by default.

Why wrong: the function's own docs say a highlighted refused row still draws the accent fill, and the selection inks
exist for that fill.

Verify: replace_with_refuses_a_host_row covers this row only at the minimum window size, which uses the narrow drawing.
No test of these inks was found. Not run, and no screenshot taken.

Fix: use `filled` for row_inks and the mark, and keep `selected` for the Enter cap.

Confidence: confirmed from source; the contrast is calculated.

Possible cover: none found. R-X7A0R covers only the badge.
