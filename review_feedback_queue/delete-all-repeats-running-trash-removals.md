# Trash's Delete all includes checkouts already being removed and can report them as failed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After emptying the Trash, reopening it still offers 'Delete all' for folders that are already being deleted. The
question counts them and warns that their work will be lost, and if one finishes before the user confirms, the Trash
then says that checkout could not be deleted, and that message cannot be cleared.

## Details

Bucket: `other`. A misleading count and a false lasting failure message; the folders were already accepted for deletion,
so nothing extra is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-misc-3/l3`, `gui-misc-4/l7`. Source and contract analysis only, unless the
text says otherwise.

Coverage check when recorded: R-HYK37 and R-3Q9K1 require frozen IDs but do not say that checkouts already being removed
belong among them. R-WC0GZ keeps refusals visible and does not address one for a checkout that is gone.

Location: `crates/gui/farhelm-gui/src/trash/listing.rs:457`.

`HostSnapshot::batch` (`trash/listing.rs`, 'This host's share of a confirmed delete now') puts every listed checkout
into the batch, with no filter on `removing`; `totals` counts them too. `entry_target` in the same impl does refuse a
removing row, and R-3N7MJ says 'queued or running rows offer no second action'. A capable host's accepted rows stay
listed as removing until a later listing (R-548ED), so the state is ordinary after any Delete all. On the host, an ID
still queued is coalesced harmlessly (`crates/farhelm-supervisor/src/service/trash_remover.rs`, `select`). An ID whose
removal finished since the last three-second recheck has no record left, and the delete answers with the issue 'no
recorded archive with this id; nothing was touched' (`crates/farhelm-supervisor/src/checkout_trash.rs`,
`delete_with_timing`). `record_outcome` keeps that as a refusal. Only a later report naming that ID, or removing the
host, clears it, and no later delete can name an ID that is no longer listed. Fix: leave removing checkouts out of the
batch and its totals, and offer no Delete all when nothing else is listed. Verify: read the functions; no listing or
dialog test puts a removing row into a bulk delete.

Confidence: confirmed from source for the batch and the host's answer; the timing (finish between the last recheck and
the confirmation) is likely, not observed.

Details of the route: Delete all is available during a removal, because removal does not make the host pending or busy
once the listing has settled. The question freezes the IDs, and a later listing does not change it (Batch's doc in
`listing.rs`). The dialog withdraws a host's question only when that host's settled listing is empty
(`trash/dialog.rs:559`), and never withdraws the global one for that reason. `TrashButton::delete_batches` checks only
the connection and other work. `Remover::select` passes the finished ID on as eligible
(`crates/farhelm-supervisor/src/service/trash_remover.rs:145` and 172), `delete_timed` finds no row and answers with an
issue with an empty path (`checkout_trash.rs:685`), and the helm passes the report through unchanged
(`crates/farhelm-helm/src/sessions.rs`, `delete_checkout_trash`). The dialog then shows 'no recorded archive with this
id; nothing was touched' without naming a folder.

The window is the time from the listing the question was built on (up to about 3 s old) to the confirmation. Another
client deleting a listed checkout in that time gives the same result for a row that was not removing, so besides leaving
removing rows out of batch(), a refusal should not be kept for an ID that a listing read after the answer no longer
shows. `delete_all_batches_every_reachable_host_and_waits_on_any_unsettled_one` (`listing/tests.rs`) has no removing
row. Tests needed: a removing row in a batch, and a dialog test that confirms after a push and listing drop one frozen
ID and answers it with this issue.

Possible cover: R-HYK37 and R-3Q9K1 require frozen IDs but do not say that checkouts already being removed belong among
them. R-WC0GZ keeps refusals visible and does not address one for a checkout that is gone.
