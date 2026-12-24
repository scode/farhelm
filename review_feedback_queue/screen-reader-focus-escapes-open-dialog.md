# A screen reader can move keyboard focus behind an open dialog, and nothing moves it back

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With a dialog or confirmation open, a screen reader still lists the page behind it. If the user or the screen reader
moves focus to a control there, Farhelm lets it. Typing then goes to the terminal behind the dialog, or Enter presses
the page's button, while the dialog is still open.

## Details

Bucket: `other`. It needs assistive technology and a deliberate focus request for that control, and no loss was
established. How often a screen reader sends that request as its cursor moves was not checked. If it does so routinely,
this is high.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-layers-focus-1/l9`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-KR9GC says focus goes "Never out to the page or a terminal behind it" and R-XBPQ5 names
approval cards as the only exception, so the rules forbid this. R-R42A3's known gaps don't mention it.

Location: `crates/gui/farhelm-gui/src/focus.rs:975`

(1) Nothing marks a dialog modal or the page hidden: no set_modal, aria_modal or set_hidden in vendor/gpui/src or
crates/gui/farhelm-gui/src, so the page's nodes stay exposed. (2) A focusable node offers Focus
(vendor/gpui/src/elements/div.rs:3777), and both adapters forward it: accesskit_macos 0.26.3 node.rs:638-650,
accesskit_atspi_common 0.19.1 node.rs:1098-1106. (3) handle_a11y_action calls Window::focus directly
(vendor/gpui/src/window.rs:8349-8355), not the focus coordinator, whose moves are the ones that check for an open layer.
(4) The per-frame repair returns at once while a layer that holds focus is open (settle_home, focus.rs:975-977).
focus_is_where_dialogs_allow (layers.rs:1997) is read only by invariant_violation, which the test harness runs
(focus.rs:2197), and by templates/dialog.rs:574. So nothing in a running app corrects it, except Tab, which starts
outside the trap and goes back into it (walk, focus.rs). Why wrong: R-KR9GC: focus stays inside a dialog or menu, 'Never
out to the page or a terminal behind it.' R-XBPQ5 names an approval card as the one place outside the dialog focus may
go. An assistive press on such a control is usually stopped by the dialog's veil; this is the focus route. How to
verify: follow an accesskit Focus request on a page control with a dialog open through the lines above. Fix: have the
per-frame repair put focus back into the topmost dialog when focus_is_where_dialogs_allow is false, or mark the page
hidden from assistive technology while a dialog is open, which also keeps assistive presses on covered page controls
from landing in the dialog. Reviewer's bucket suggestion: other: it needs assistive technology, and the user or its
cursor went to that control. Could be argued up to high for screen reader users, since a confirmation then does not hold
the keyboard. No loss established. Confidence: confirmed from source that the request is honored and not corrected. Not
observed: how often a given screen reader sends Focus as its cursor moves. Possible cover: none found; R-R42A3's known
gaps do not mention it.
