# A late Rename success can close the editor during composition and discard the unfinished text

Reviewed commit: 921dafaf5322a482e1b9afc969d0e3c0d5065d58

## TLDR

After a slow Save, starting another title with an input method can lose the text being composed when the previous Save
succeeds.

## Details

Review messages-12/l8 at 921dafaf5322a482e1b9afc969d0e3c0d5065d58

In crates/gui/farhelm-gui/src/, drafts.rs:389-401 unlocks the input on the timeout. For a touched draft,
session_list/rename.rs:546-559 leaves the field alone but then calls settle_wait. New marked text has no Changed event
until committed (components/text_input.rs:1071-1095,1599-1617). drafts.rs:265-269,362-367 therefore has not advanced the
revision. With a fresh matching title, rename.rs:580-585,672-678 closes the layer while the user is still composing.
Compare the committed edit case at session_list/rename/tests.rs:1146 with composition still marked when the push
arrives. Check holds_marked_text before closing and retire only the wait if composition is in progress. R-W077Z protects
composition across list updates and R-XRY0V protects a newer draft.

Suggested bucket: other, a narrow loss of short unsaved input. Confidence: confirmed by static analysis of the field
event contract.

Possible coverage: none
