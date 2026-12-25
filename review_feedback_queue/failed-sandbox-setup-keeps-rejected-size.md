# A sandbox setup that failed because of its size keeps that size when it is run again

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user adds a sandbox. Tensorlake refuses its size for their plan, or the build runs out of disk. They change the size
in the recipe and press Re-run, as the message suggests. Setup uses the old size and fails with the same reason, every
time. What works is to delete the host and add it again, and nothing says so.

## Details

On a rerun the recipe's size is replaced by the size recorded for the host
(`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:907-915`), even when no sandbox was ever created. The same
frozen size goes into the snapshot build (`crates/farhelm-helm/src/tensorlake/build.rs:577-590`).

One part of this is already recorded: `trailing-registered-sandbox-disk-advice-cannot-work.md` covers the message about
a snapshot that is too large for the host, and PR 5 of the plan `replaced-key-keeps-sandboxes` corrects that message.
What remains is the size that Tensorlake itself refuses, or that is too small for the build, where the messages come
from Tensorlake or the installer and the plan changes nothing.

To verify, read the lines above for a host with neither a sandbox ID nor a create in progress. A fix takes the recipe's
current size on a rerun in that state, with the confirmation showing it, or says to delete the host and add it again.
Taking the current size would also remove the recorded problem for such hosts.

Confidence: confirmed from source for the frozen size. Tensorlake's exact words for a refused size or a full disk were
not observed.

Suggested bucket: `other`. Deleting and adding the host again works, and there is nothing in it yet to lose. The
reviewer suggested `high`, because the ordinary response to the failure loops.

Possible cover: R-Q9K79, R-2BNDN and R-E9DEE specify that a rerun keeps the recorded size. They do not mention a host
without a sandbox or accept the loop.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
