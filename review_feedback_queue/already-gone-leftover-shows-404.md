# Deleting a leftover sandbox that is already gone looks like a failure

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Settings lists a leftover sandbox. Meanwhile it is ended in Tensorlake's dashboard or by the user's other computer. The
user presses Delete and confirms. The row goes away, but a red line says 'Tensorlake has no such sandbox or snapshot
(HTTP 404)'. It does not say which sandbox it means or that the work is done.

## Details

The first lookup in `crates/farhelm-helm/src/tensorlake/orphans.rs:211-216` returns the 404 as it is. Later in the same
operation the same answer counts as success (about `:297`). The line now goes at the next Refresh that no longer finds
the sandbox (the triage outcome `leftover-cleanup-message-never-clears.md`); this file is about the cause and the words.

To verify, make the first lookup answer 404. A fix treats it as success, or says 'This sandbox is already gone', and
still removes any snapshots of it that remain.

Confidence: confirmed from source, provided that Tensorlake answers 404 for a sandbox it has forgotten. One that it
still reports as ended takes the path that succeeds.

Suggested bucket: `other`. The text misleads and nothing is lost.

Possible cover: The filter for rare glitches may apply: the trigger is a sandbox that disappears between the listing and
the Delete, and the consequence is only a message. It was not relied on, because an open list can be old, so the window
is not narrow.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
