# Permission Undo restores a picked folder but keeps the typed filter when the paths match

Reviewed commit: e299a18f6e1a6bb4f77099d22b5352fe30912a9b

## TLDR

Undo can leave the recent folders list narrowed even though it put back a picked folder that showed all recents.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `folders-1/l8` at `crates/gui/farhelm-gui/src/launcher/view/escalation.rs:179`.

Pick a recent folder, switch agents with a permission escalation, edit the path and return to the same text, then Undo.
crates/gui/farhelm-gui/src/drafts.rs:80-86,137 treats both as identical touched values. launcher/draft.rs:1277-1282,1368
distinguishes them by installation, which the comparison at launcher/view/escalation.rs:179-185 excludes for a visible
folder. Undo restores the binding but never clears filtering set by view.rs:962. folder_list_tests.rs:768-790 tests same
text only for templates. Track folder edit provenance or generation across Undo and clear filtering on restoring a
picked folder.

Suggested bucket: other, recoverable filtering error.

Confidence: confirmed source, no execution.

Possible cover: R-ZW3TV, which distinguishes typing from a prefill.

Proposed drop: none
