# Quitting Farhelm forgets an unfinished sandbox cleanup, and the list then says 'None found'

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user deletes a leftover sandbox in Settings. Tensorlake ends the sandbox but refuses to delete a snapshot, so the
row says 'Cleanup unfinished' and offers Retry cleanup. They plan to retry later and restart Farhelm. The row is gone
and the list says 'None found'. They conclude that everything was cleaned up, while the snapshot storage may still cost
money.

## Details

Failed cleanups are held in memory for one run of the helm (`crates/farhelm-helm/src/tensorlake/orphans.rs:40-61`). The
list is built from sandboxes that have not ended and never from snapshots alone (`:145-172`). The row does not say that
the retry is lost on quitting (`crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:443-475`).

To verify, make a snapshot deletion fail in a test, build the state again and read the list. A fix keeps unfinished
cleanups across a restart, or at least says on the row that snapshots may still bill and that Retry is offered only
until Farhelm quits.

Confidence: confirmed from source. That the remaining snapshots bill rests on Farhelm's own texts.

Suggested bucket: `other`. It needs a failed snapshot deletion and no retry before quitting.

Possible cover: R-JGA4K says 'Accepted gap: the cleanup's state is not kept across a helm restart.' It gives no reason
and does not mention remaining snapshots, their cost or the false 'None found'. The maintainer may consider this
settled.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
