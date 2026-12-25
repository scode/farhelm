# A checkout already deleted from another window is reported as a failed deletion until Farhelm restarts

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

Two windows show the trash. One asks "delete all?" while the other deletes one of the checkouts and finishes. Confirming
in the first window then reports that checkout as a failed deletion, although it is gone as the user wanted. The Trash
button keeps saying "Some checkouts could not be deleted", and nothing in the dialog clears it. It normally lasts until
the app restarts.

## Details

Bucket: `other`. It needs a second window or client and careful timing, and only the message is wrong.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: partly mentioned, but the part below is not planned.

- `delete-all-repeats-running-trash-removals.md` mentions that another client deleting a listed checkout gives the same
  result, and suggests not keeping such a refusal. Its outcome only leaves out checkouts that are already being removed,
  and the item goes away when that fix lands.
- `delete-all-question-outlives-trash.md` closes the question only when none of its checkouts is listed any more. Here
  some still are.
- `trash-delete-warning-never-clears.md` clears unconfirmed deletes, and its outcome says never a refusal. The plan
  `trash-counts-and-warnings` lists both dropping IDs from an open question and removing refusals by listing as not
  built.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/farhelm-supervisor/src/checkout_trash.rs:685` (the answer) and
`crates/gui/farhelm-gui/src/trash/listing.rs:321` (`record_outcome`)

The question freezes the checkouts it names (R-3Q9K1). If one is gone when the request arrives, the supervisor has no
record for its ID and answers with an issue: "no recorded archive with this id; nothing was touched", with an empty
path. The app keeps every issue as a refusal, so the dialog shows this text without saying which folder it means.

A refusal goes away when a later delete report names the same ID, or when the host leaves the registry. The checkout is
no longer listed, so no later delete from this window can name it. Restarting the app, or another reset of its state,
clears it.

If the other window's removal is still running, there is no problem: the supervisor accepts the repeated request.

What the rules say: R-WC0GZ keeps refusals visible on the next opening, and R-4D4AN removes a host's notices when the
host is removed. Neither says that a checkout which is already gone counts as a refusal.

Verify: in the supervisor's trash tests, delete a checkout, wait for the removal to finish, then send its ID again with
one that still exists. In `trash/listing/tests.rs`, record that report, then a listing without the ID, and check that
the notice is still there.

Fix: treat this one answer as "already gone from the trash" and not as a failure. It needs a marker in the reply, since
matching the message text would be fragile. A Dismiss button on the notice would be a simpler alternative. NOTE: a
missing record doesn't prove that the folder is gone. The supervisor can drop a record and leave a replaced folder
untouched (R-P2QSB). The delete that dropped the record reports that, so the new words should claim only that the
checkout is no longer in the trash.

Confidence: confirmed from source. Not confirmed: how often two windows are used like this. Not executed.

Possible cover: none found for the remaining part; see the coverage check.
