# After a trash delete times out but succeeds, Trash keeps saying it could not be confirmed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a host is slow and a trash delete times out, the cleanup can still finish, and the Trash then correctly shows those
checkouts gone. But the Trash keeps saying it could not confirm the deletion, and the Trash button's help keeps saying
some checkouts could not be deleted, for the rest of the app session. There is nothing the user can press to clear it.

## Details

Bucket: `other`. The message is wrong and lasting, but nothing is lost and the listing is right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-misc-3/f2`, `gui-misc-4/l1`. Source and contract analysis only, unless the
text says otherwise.

Coverage check when recorded: R-B2D43 and R-4D4AN say a registry read prunes notices only for hosts it no longer lists;
R-Y84VP and R-77RVK say later reports shrink them. Read strictly they specify the persistence, but none of their detail
sections says that a notice for checkouts already gone is accepted, or why. This may be a spec change as much as a code
fix.

Location: `crates/gui/farhelm-gui/src/trash.rs:701`.

`deleted` turns any answer that is not a cleanup report into one unconfirmed Notice for the sent IDs
(`trash.rs:677-707`, `trash/listing.rs:336-346`). Only a later delete report that answers those IDs shrinks it
(`record_outcome` Ok arm); the only other removal is the host leaving the registry (`sync`, `trash.rs:247-248`).
`listed` (`trash.rs:346-378`) never touches notices. Once a settled listing no longer lists the IDs, no Delete, Retry or
newly asked Delete all can name them (`entry_target` and `batch` select only listed IDs), so no report answers them.
`has_refusals` (`listing.rs`) then keeps 'Some checkouts could not be deleted. Open the trash to see why.' in the
button's help, and the dialog keeps the host's card with 'Couldn't confirm whether deletion finished ... Rechecking
Trash:' (`dialog.rs` `notice_block`). The same applies to a per-ID refusal whose checkout is later cleaned from
elsewhere, and to false refusals for checkouts that were already gone when a confirmed Delete all reached the host. The
504 route is a designed one: R-S3KCS says cleanup goes on after the timeout reply. The host need not be hung: a session
Delete on the same host can hold the lock the trash delete waits for past the helm's 20 s bound. A sizing listing or a
repository clone does not by itself. Verify: read the functions named. The Trash tests cover the notice but not its end:
`a_timed_out_delete_reads_nothing_until_the_trash_epoch_moves` stops at the epoch read, and
`a_refused_delete_stays_visible_on_the_next_opening` keeps the checkout listed. Fix: let a successful listing read after
the delete settle an unconfirmed notice's IDs it no longer lists, or give the notice a dismiss control. Clearing by
listing must be limited: only a listing from a host that reports accepted removals, and never for a refusal, since a
host can drop a record and report its folder left untouched in one answer. A refusal needs the dismiss control; R-77RVK
and R-B2D43 would need matching words.

Confidence: confirmed from source.

The helm already resolves its own trash notices by a listing (R-W86AT, `CONTRACT/notifications-notices.md:434`: 'Only a
successful listing from a host capable of reporting accepted cleanup can resolve a checkout it does not contain'). The
limits in detail:

1. Only for a listing with `reports_retired`. An older host hides accepted rows itself, so absence there proves nothing.
   For a capable host it does: the supervisor lists every retained record as a checkout or an issue
   (`crates/farhelm-supervisor/src/checkout_trash.rs`, list()).
2. Not for refusals. A delete can both drop a record and report 'folder left untouched; Farhelm no longer tracks it'
   (`checkout_trash.rs`, the `should_forget` branch); clearing that on the next listing would hide a folder still on
   disk.

Ordering is safe: the helm runs a read only after a timed-out delete on that host has answered; after a dropped
connection a read can run earlier, but then the ID is still listed and the notice stays. Tests needed: one that answers
the read after a timeout without the ID, and one showing that a refusal survives it.

Possible cover: R-B2D43 and R-4D4AN say a registry read prunes notices only for hosts it no longer lists; R-Y84VP and
R-77RVK say later reports shrink them. Read strictly they specify the persistence, but none of their detail sections
says that a notice for checkouts already gone is accepted, or why. This may be a spec change as much as a code fix.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. The notifications panel
repeats the stale message. For a stuck cleanup, `Actions::of` (`crates/gui/farhelm-gui/src/rail_notices.rs:630-656`)
takes the message Trash kept for that checkout, and `entry` draws it in red (`:812-816`) without checking whether the
notice is resolved. After a Retry now that timed out and then worked, one entry reads "Resolved" with "the host did not
answer" in red below it. Clear resolved removes that entry, but not the line in Trash. A fix also leaves the refusal off
a resolved notice.

The unconfirmed notice names no folder. It is built with no path (`trash/listing.rs:336-346`), so the user cannot tell
which deletion it means, and one for a whole host does not say how many checkouts it covers.

Its words are also untrue after a timeout. `notice_block` (`trash/dialog.rs:1148-1153`) says "Rechecking Trash", but
after a 504 answer no read is sent until the host reports a change to its trash (`trash.rs:675-712`). A fix says so only
while a read is out.
