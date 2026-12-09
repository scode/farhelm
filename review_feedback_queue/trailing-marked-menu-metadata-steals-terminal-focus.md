# Metadata actions from the right-press marked menu move focus away from the terminal

Reviewed commit: c1163ff06cd61d3aacae8b8e65c0aca51ee1bdd7

## TLDR

With several sessions marked, a user typing in a terminal right-clicks a marked row and picks Pin, Mark read, Mute or
Move to group. The action runs, but keyboard focus then lands on the session list's sort-order title button instead of
going back to the terminal, so the next keystrokes go to the sidebar (Enter or Space opens the sort menu) rather than to
the agent. Picking New group… and then cancelling the name prompt sends focus to the marked bar's ⋯ button rather than
back to the terminal.

## Details

Provenance: trailing review through `dbb153ec`, group g11 (what the right-press menu acts on), finding f1 (confidence
raised to confirmed in synthesis); group g10 (session context menu), candidate c6, confirmed from the menu side that the
close path restores focus and the metadata handler then overrides it. Suggested bucket: `other`. Confidence: confirmed
from source; not observed at runtime.

- The commit opens the existing marked menu from a right press with `focus::ReturnTo::Opener`
  (`crates/gui/farhelm-gui/src/session_list/marking.rs:939-970`, `open_marked_context_menu`), so closing it returns
  focus where it was, per its own docstring ("a right press moves no focus, so that is usually the terminal").
- The metadata items still go through `apply_metadata` unchanged (`marking.rs:1047-1130`). It closes the menu (line
  1055, returning focus to the opener), takes a fresh `Mark` (line 1056), and calls
  `focus::focus_control(&self.order_focus, &mark, ...)` after clearing marks (line 1129, and line 1087 for an
  existing-group Move). `layers::close` removes the layer synchronously (`layers.rs:1467`, 1497-1510), and `Mark::take`
  (`focus.rs:278`) counts only user key and click presses, so the move is admitted (`focus.rs:554-562`).
- That focus move exists for the bar's ⋯ menu, whose return target disappears with the bar once marks clear (docstring
  at 1040-1046). That reason does not hold for a right press's menu, whose return target (usually the terminal)
  survives. The New group… branch (line 1066) hard-codes `ReturnTo::Control(self.marking.menu_focus)`, the bar's ⋯.
- R-DK175, in the old spec's words: "Closing something the user opened returns focus to where it was before it opened".
  R-3VDST says the combined menu's actions act "as the bar's control does", which covers what they act on, not a focus
  jump the right press never made. The commit records a decision for its lifecycle items' bulk question returning to the
  bar, but none for the metadata items.
- A row's or group header's own right-press menu does not have this pattern (g10 checked rename, New group naming and
  the lifecycle questions).

Fix: remember at open time whether the open marked menu is a right press's (`Kept::menu_lifecycle` already does) and,
for that menu, skip the order-title focus move and give New group… a return target of what held focus before the press.
Test: focus the terminal, mark two rows, right-press one, choose Pin, and assert focus is the terminal.

Possible cover: none known.

## Additions from the trailing review through 0707b891

Reviewed commit for this section: 0707b8918569d7e6cbfe7be26310413179fc1784

A reviewer of the next trailing review (`b2d540a8..0707b891`, run `bfc60e63-3574-41fe-ad2f-3f5afa0bed46`) found that the
same follow-up move now also hits the marked bar's own ⋯ menu on a Mac. Since 182bf603e2 (R-DK175, focus returns to
where it was), a ⋯ menu opened by a macOS click returns focus to the terminal or row the user was on, because the ⋯
never held focus; `apply_metadata` then moves it to the order title anyway. Its docstring's reason (the return target
goes with the bar) holds only under the Linux focus rule the existing test runs under. The anchors above moved at that
tip: `apply_metadata` is marking.rs:1053-1144, with the focus moves at 1101 and 1143. The fix above should therefore key
on where the close actually left focus, not on which menu was open.

### A marked-menu metadata choice still pulls focus to the list title after the menu returned it where it was.

Reviewer record `c19/f3` (finding); location: crates/gui/farhelm-gui/src/session_list/marking.rs:1143.

Reviewer's TLDR: With sessions marked, a Mac user typing in a terminal clicks the marked bar's ⋯ and chooses Pin, Unpin,
Mark read/unread, Mute or Unmute (or a Move to group destination). Focus then lands on the session list's order title
instead of going back to the terminal. Their next keystrokes go to that title button rather than to the agent. The same
happens after any right press on a marked row. Closing the menu itself now returns focus where it was (R-DK175), and the
app then moves it again.

SessionList::apply_metadata (crates/gui/farhelm-gui/src/session_list/marking.rs:1053-1144) closes the marked menu (line
1061), takes a fresh mark (1062), sends the writes, clears the marks, and unconditionally calls
focus::focus_control(&self.order_focus, &mark, ...) (1101 for a Move to group destination, 1143 for the other metadata
writes). Its docstring (1047-1050) gives the reason: "hand focus to the order's title, since the toggle the menu returns
focus to goes with the bar". Since 182bf603e2, the bar menu's ReturnTo::Control(menu_focus) (marking.rs:930) returns
focus to the ⋯ only when the ⋯ held focus as the menu opened (focus.rs:1861-1868). After a macOS click the ⋯ never held
focus, so closing returns focus to where it was: the terminal, or a row control. That place survives clear_marks, so the
stated reason no longer holds. focus_control (focus.rs:584-592) refuses only when the user moved on since the mark or a
focus layer is open. Neither is true here, so it moves focus off the restored place onto the title. The right-press
marked menu (ReturnTo::Opener, menu_lifecycle) had the same follow-up move before this commit. For the bar's ⋯ under the
macOS rule, the end state is the title both before the commit (⋯ then title) and after it (where it was, then title), so
the commit changed the stated reason, not the outcome. It is still the case the commit set out to remove: focus not
returning where it was. The sibling Clear path already respects this. marking_tests.rs:729-740 pins that a macOS click
on Clear leaves focus on the row it was on ("the click focused nothing, so focus was never in the bar and stays on the
row"). metadata_writes_go_once_per_eligible_row_and_clear_the_marks runs under the harness's Linux rule, where the ⋯
held focus and does vanish, so nothing pins the macOS or right-press case. Verify by reading marking.rs:1061-1062 and
1100-1101 / 1142-1143 against focus.rs:1861-1868 and 584-592. Fix: move focus to the title only when the menu's return
left focus on a control that is going with the bar (the ⋯ held focus as the menu opened), and otherwise leave focus
where the close put it. Add a macOS-rule test beside the Clear one. Also correct the docstring.

Reviewer's suggested bucket: other. A focus misplacement after a deliberate user action, with no data or command at
risk. Choose high instead if the triager judges that losing terminal focus after a bulk action is a notable
keyboard-flow regression.

Confidence: confirmed by source reading. I did not observe the behavior in execution.

proposed_drop: none

possible_cover: none
