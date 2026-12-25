# Deleting one session in a slow sandbox or container stops showing progress after 20 seconds

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user confirms deleting one session that runs in a sandbox or container. If the machine is slow, the progress mark
disappears after 20 seconds and the session is back with its normal title and all its buttons. Nothing says that the
Delete is still running.

The user concludes that the click was lost. They press Delete again, or go back to work in the session, which may then
disappear while they type. When several sessions of the same sandbox were marked, the others say that an earlier delete
is still running, and nothing shows which one that is.

## Details

Bucket: `high`. The user is misled about whether a destructive action is under way, for as long as four minutes. `other`
is defensible: it needs a slow or busy environment, and how often that happens is not known.

`settle` (`crates/gui/farhelm-gui/src/session_list/environment_delete.rs:278`) treats every 504 as shown elsewhere and
forgets the operation. That assumption holds for the Delete of the whole environment, whose host reads as being deleted.
It does not hold here: the host changes state only once its own Farhelm has decided to give up the environment. The
helm's reply has a fitting sentence that is thrown away: "deleting this session did not finish within 20 seconds; it may
still delete the session, along with the environment if this was its last session, and the session list will show the
result" (`environment_session_delete_carries_on`, `crates/farhelm-helm/src/sessions/sandbox.rs:476`).

The work can go on much longer: up to 60 seconds for its turn and 240 seconds for the environment's answer
(`sandbox.rs:156` and `:169`). When the environment is busy, its Farhelm waits 30 seconds before it answers that nothing
was deleted (`SEAL_DELETE_ADMISSION_WAIT`, `crates/farhelm-supervisor/src/service/core.rs:483`, and
`service/handlers.rs:1562`), so that answer can never arrive within the helm's 20.

In a marked batch, the rows not yet sent say that "an earlier delete is still running here"
(`session_list/bulk.rs:192`), while the row being deleted says nothing.

What is already planned: `plans/queue/deletes-finish-or-say-why.md` puts the late failure of this Delete in the notices
bell. It keeps the row silent between the 20 seconds and the outcome, which is what this file is about.

Rules: R-1CJK0 (`CONTRACT/environments-sandbox-sessions.md`) says the Delete "answers that it may still delete the
session", an answer the window does not show. R-V1F7P there and R-P529B
(`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`) specify the quiet row and give no reason. The test
`a_504_at_the_bound_is_not_a_failure_but_a_refusal_shows` pins it.

Fix: keep the helm's sentence as a neutral notice on the row and in the header until the session leaves the list, its
host reads as being deleted, or another action starts. Stop and suspend already does this (R-QNYE5,
`session_list/environment.rs:839`). Consider making the environment's 30-second wait shorter than the helm's reply
bound.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
