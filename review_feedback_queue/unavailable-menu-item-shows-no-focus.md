# Arrowing onto an unavailable menu command makes the menu's highlight disappear

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a session or host menu with an unavailable command, moving onto that command with the arrow keys makes the highlight
vanish. Someone using the keyboard cannot see where they are; the next arrow press makes it reappear on a neighbour.
Only the delayed help card hints at the position.

## Details

Bucket: `other`. The user briefly loses their place. Activating the unavailable item does nothing.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-TB8SP (CONTRACT/session-view.md) says that in split menus "only the focused enabled
choice has the highlight fill". That may accept the missing fill there but says nothing about the focus ring, which
R-QA2VK still asks for.

Location: `crates/gui/farhelm-gui/src/components/menu_item.rs:277`

menu_item.rs:277-279 computes `focused = enabled && focus.is_focused(window)`, then derives `lit` and `ring` from it, so
a disabled item that really holds focus draws neither the accent fill (line 368) nor the ring (lines 424-430). The item
stays a tab stop on purpose (module docs lines 19-22), and disabled items are shipped: session_list/menu.rs:1058, 1077,
1102, 1131; hosts/menu.rs:347, 368, 400, 425, 506; unavailable select choices at components/select.rs:736. R-QA2VK
(src/focus/CONTRACT.md:288) says the focus ring shows while the user's latest press was a key, with no exception for an
unavailable control, and R-9GM3R (CONTRACT/keyboard-focus.md:574) gives a menu one highlight set by whichever moved
last. The module docs state the no-fill choice but do not mention the ring. How to verify: focus a disabled item by
keyboard and look for a ring. Fix: compute the ring from `focus::shows_ring` independent of `enabled`, in an ink visible
without the fill (the accent rather than on_fill), and keep the no-fill rule.

Reviewer's bucket suggestion: other. Reason: momentary loss of position, no wrong action, since activation of a disabled
item does nothing. Confidence: likely; the unverified premise is that the maintainer did not intend the missing ring as
part of the documented no-fill look. Possible cover: R-TB8SP (CONTRACT/session-view.md:524-526) says of split menus that
only the focused enabled choice has the highlight fill. That accepts the missing fill there, but says nothing about the
ring, which R-QA2VK still asks for.
