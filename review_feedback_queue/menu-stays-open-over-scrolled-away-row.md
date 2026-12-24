# A press where a scrolled-away row's hidden menu button lies doesn't close its open menu

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With a session row's menu open, scrolling the list so that row slides out of view and then clicking a control just above
or below the list, in the column where the row's menu button now invisibly lies, runs that control but leaves the menu
open. Everywhere else such a click closes the menu.

## Details

Bucket: `other`. The pressed control still acts, and Escape or another press closes the menu.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-layers-focus-1/l4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/layers.rs:1642`

close_on_outside_press (layers.rs:1634-1648) exempts any press inside anchor.get(), which is Anchor.bounds, the
element's full bounds. The tracker records the clipped rectangle too (Anchor.visible, layers.rs:744-757), but
Kind::Popover carries only bounds (Anchor::kind, layers.rs:1168-1181) and the hidden-layer listener uses the same
(layers.rs:3028-3036). The page stays live beside a popover (no veil), so the wheel scrolls the list under an open menu,
and the session list draws rows 100 px past each edge (session_list.rs:312, 521; `ask_about_row`,
session_list/menu.rs:626-628, notes that a scrolled-away row may still be drawn just past the list's edge), so the
anchor stays alive and the menu open. The exemption exists so the toggle's own click can toggle (doc at
layers.rs:1630-1633), which a clipped toggle cannot receive. Why wrong: R-RWZ0K and the module docs have an outside
press close a popover; only its own toggle is meant to be spared. Verify: open a row menu, scroll the row 20-100 px past
the list's top, press the control at the toggle's computed position. Fix: compare against the visible rectangle (None
means no exemption). Reviewer's bucket suggestion: other: the pressed control still acts and Escape or another press
closes the menu. Confidence: likely; confirmed in source except that a given control really lies at that x position for
the shipped layout. Possible cover: none known.
