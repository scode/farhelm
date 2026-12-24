# Undo on the permission banner restores the folder but leaves the folder dropdown filtered

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user switches agent, gets the red permission banner, types in the Folder field, then presses Undo. The folder goes
back to the prefilled one, but the folder dropdown afterwards shows only recent folders whose path contains it, instead
of the newest eight. It stays so until a folder is picked another way or the launcher is reopened.

## Details

Bucket: `other`. Suggestions are filtered when they should not be. Nothing is lost, and any folder can still be typed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-launch-3/f5`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/launcher/view/escalation.rs:171`

The dropdown's filter flag FolderList::filtering lives in the view, not in the draft. folder_typed
(view/folder_list.rs:195) sets it true on every user edit of the field (view.rs:946-949). It is cleared only by
folder_picked (folder_list.rs:161-164), called from the dropdown, search, Browse and recents picks. undo_escalation
(escalation.rs, `self.draft = *banner.escalation.undo` and what follows) replaces the whole draft, folder and its
untouched mark included, and calls sync_fields and changed, but not folder_picked. folder_choices
(folder_list.rs:124-140) then filters by the restored text because filtering is still true. set_text raises no Changed
event (components/text_input.rs:203-205), so sync_fields neither sets nor clears it. Other edits leave the banner up by
design (escalation.rs module docs, 'other edits leave it up'), and hovering or focusing the banner stops its eight
seconds, so typing before Undo is an ordinary sequence.

Same cause, not a rule violation on its face: apply_now (view.rs:1229-1231) drops only the highlight when a template
sets the folder, so a template folder applied after typing is also used as a filter.

Test gap: an_escalating_switch_shows_the_banner_and_undo_restores_the_draft compares only the draft; folder_list_tests
covers the search pick (a_path_from_search_does_not_filter_the_next_list) but not Undo or a template.

Verify by reading, or: New with recents, choose an agent and Guarded, switch to an agent that forces YOLO, type in
Folder, press Undo, focus Folder.

Fix: put the flag back in undo_escalation (call folder_picked when the restored folder is untouched, or derive filtering
from the draft), and call folder_picked where a batch changed the folder.

Confidence: confirmed from source; not executed.

Possible cover: none known. Contradicts R-ZW3TV (CONTRACT/launcher-flow.md:304-306): 'An untouched prefilled field shows
the newest eight; typing filters by case-insensitive substring.'
