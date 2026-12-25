# Deleting a whole suspended sandbox or container shows "Stopping agent…"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user confirms "Delete session and container" for a paused container. The session's row, its top bar and the terminal
area then say "Stopping agent…" until the deletion ends. A paused container has no agent that could be stopped, and the
user asked for the whole container to be destroyed. They may think that a different action is running.

## Details

Bucket: `other`. The words are wrong but disappear when the Delete ends.

`in_flight` (`crates/gui/farhelm-gui/src/session_list/delete.rs:494`) picks the label for `Work::EnvironmentDelete` from
the status the row last showed. For a suspended environment that is usually the status from before it was suspended, so
a session that was running reads "Stopping agent…". The test `a_whole_container_delete_says_what_the_row_showed_running`
(`crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs:415`) pins these words in all three places. Its
comment says that they were seen in a real run, that "nothing can be stopped", and that they are pinned "so a change to
them is a decision".

Fix: say "Deleting sandbox…" or "Deleting container…" for the Delete of the whole environment. The request in flight has
to record which of the two environment Deletes it is, since both use the same kind of work today. The Delete of one
session in a connected environment can keep its words.

Confidence: confirmed from source and the test; nothing was run. Found in the whole-product user-experience review.
