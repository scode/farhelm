# Items vanishing from an open row menu slide Delete into Stop's place, and that Delete may not ask

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user opens a session's menu to stop it, and the agent exits by itself just before the click. The menu loses its
'Mark read/unread' line, everything below moves up, and Delete now covers most of where Stop was. The click deletes the
session at once, because an ended session without terminal tabs is deleted without a question.

## Details

Bucket: `highest`. The session and its stored state are deleted by a click meant for Stop, with no question. Uncertain:
a managed checkout goes to the trash rather than being erased, and the user was already ending this session. The overlap
of the two buttons is computed from constants, not measured.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-5939G accepts that an ended session without tabs is deleted from the row menu without a
question, R-MSEN9 lets a click authorize the state on screen, and R-2J825 accepts races between two input means. None
accepts the menu's items moving under the pointer. (crates/gui/farhelm-gui/src/session_list/CONTRACT.md R-5939G)

Location: `crates/gui/farhelm-gui/src/session_list/menu.rs:1063`

`menu.rs:1063` builds the seen item from `seen::offered`(row), which returns None unless the row's status is live
(`session_list/seen.rs`, offered). The items are stacked in one column (`menu.rs:1249-1272`): Rename, seen, pins, group,
mute, separator, environment items, Clone, Replace with, separator, Replace, separator, Stop, separator, Delete. The
open menu redraws from the store (`menu.rs:1028-1040`), so the push that reports the exit removes one item and moves the
rest up. Sizes (`components/menu_item.rs`: PAD 6, `LINE_HEIGHT` 16.8, gap 1; `components/menu_separator.rs`: 1 + 2*4):
an item with a one-line description is 46.6 px high, a separator 9 px. Stop's description (`menu.rs:1185-1195`) looks
long enough for two lines in the 246 px panel, 63.4 px. Stop stays available on an ended row (`availability.rs`,
blocker), so its height does not change. With Stop's old top at y, Delete's new area is y+25.8 to y+72.4, which contains
the center of the old Stop (y+31.7). The click is accepted because the action snapshot only requires that the new frame
was shown once (`prompt.rs:1243-1269`, `menu.rs:1104-1110`); nothing pauses or closes the menu after the layout moves.
`SessionList::delete` calls begin(target, false) (`delete.rs:218-233`), `asks_row` (`delete.rs:282-292`) returns false
for a non-environment row with no tabs that shows nothing alive, and `send_delete` goes out with
`DeleteGuard::NothingAlive`. The `only_if_nothing_alive` precondition matches because the agent really has ended, so it
does not catch this. R-K3WPG: Delete removes the session and its stored state.

Second way the items move: on a pinned row, Move up or Move down is omitted when that direction has no neighbor
(`pins.rs:343-380`, `move_items`), and the list's neighbors are read again on every draw. Another client unpinning or
deleting the only neighboring pin removes one 46.6 px item above Stop, with the same shift. The session is then still
live, so its Delete asks, unless Skip session confirmations is on and it has no tabs: then a live session is deleted
unasked and its agent killed, where the user pressed Stop. A mute from another client removes the seen item the same way
(`seen::offered` is None for muted rows).

The codebase and spec treat the hazard as real elsewhere: R-M37S7 (hosts-ui) closes the rows' menus when the Hosts
attention list moves them; the marked menu closes when its offered actions change (`marking.rs:729-763`); the trash
dialog pauses Delete when its rows move (R-3N7MJ).

Tests: `menu_tests.rs` has no case that changes the items of an open row menu;
`an_open_menu_follows_its_button_through_what_the_helm_pushes` covers only the menu's position. Limits: environment
sessions always ask; sessions with open tabs ask; a menu pushed against the window's bottom edge moves differently
because the popover is clamped (`layers.rs`, popover origin).

Verify: a menu test that records session-menu-stop's bounds on a live tabless row, pushes the row as exited, and
compares session-menu-delete's new bounds.

Fix: close the menu when its set of items changes, as the marked menu does (R-2805S allows whatever opened a menu to
close it, and the list opened this one); or keep a vanished item's slot, drawn disabled, while the menu is open; or
refuse presses for a short settle time after the items move.

Reviewer's suggested bucket: highest, because the session is deleted without the user asking for it. Uncertainty for
triage: a managed checkout goes to the trash rather than being erased, and on the main route the user was already ending
this session.

Confidence: confirmed from source for the shift, the unasked path and the guard, not observed in a running app; the
pixel overlap is computed from constants and assumes Stop's description wraps to two lines (with one line the overlap is
larger).

Possible cover: R-5939G and `delete.rs`'s docs accept that an ended tabless row's Delete does not ask; R-MSEN9 says a
click authorizes the state on screen; R-2J825 accepts races between two input means, which this is not. No rule read
accepts the menu's items moving under the pointer.
