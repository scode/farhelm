# Picking a template from search while the YOLO setting is saving empties the box and applies nothing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After choosing 'Start, and don't ask again on this host', a user who picks a template from the search while that setting
is being saved sees the box empty, as if the template had been applied. Nothing is applied and no message says so. The
launch then goes ahead without it.

## Details

Bucket: `other`. The window is one settings save, and the launch that proceeds is the one the user just approved.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-search-1/f2`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-MC5FK covers applying nothing ('a template press changes nothing'), not the emptied box
or the missing reason.

Location: `crates/gui/farhelm-gui/src/launcher/view/search.rs:459`

take_search_row returns early, keeping the query, only for an open save panel
(crates/gui/farhelm-gui/src/launcher/view/search.rs:443). It then clears the box (459) and calls apply_batch, which also
returns silently while yolo_question_in_flight is true (crates/gui/farhelm-gui/src/launcher/view.rs:1166-1168;
view/yolo_question.rs:385-388). The template branch makes no edit, so nothing retires the question and its reply
launches. The form stays editable during the write by design (yolo_question.rs:22-32), so the box is reachable; a click
on the empty pane's template row takes the same path (view/search/start.rs:152-155).

The hold itself is specified: R-MC5FK (crates/gui/farhelm-gui/src/templates/INTERNALS.md), 'While the launcher's open
YOLO question's host write is out, a template press changes nothing'. Emptying the query is not covered by it, and the
save panel's equal hold (R-B589R) keeps the query and focus in the same handler. What is wrong is that the pick is
consumed with no reason shown, unlike every other refusal in take_search_row, against R-0GZCQ and the module doc's 'a
refusal that reaches apply keeps the query'.

How to verify: with the write unanswered, type `tl:x` and press Enter; expect the query kept or a refusal shown. Source
analysis only.

Fix: treat yolo_question_in_flight like the save panel before clearing the query, or set search_box.refusal.

Confidence: confirmed in source.

Possible cover: R-MC5FK covers applying nothing, not the emptied box or the missing reason.
