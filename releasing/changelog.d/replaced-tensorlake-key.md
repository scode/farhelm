---
kind: fixed
---

Saving a Tensorlake API key of another project no longer makes Farhelm forget your existing sandboxes. If Tensorlake said it did not know them, Farhelm used to treat them as deleted, although they could still be running and costing money. Now Farhelm asks before it saves a key that it couldn't confirm can see all your sandboxes and recipe snapshots, and names the ones in question. If no saved key can confirm that a sandbox or a recipe's snapshots were deleted, they stay listed, and Delete then offers to forget them after a warning that they may still cost money.

Applies to Settings → Tensorlake, Settings → Credentials, Delete sandbox in Hosts and a recipe's Delete. The offer also comes with no key saved, or with one that Tensorlake rejects, but never during an outage. A build machine left over under another key no longer blocks the recipe: Farhelm builds beside it and keeps trying to delete it. For sandboxes from before this version Farhelm does not know the key until a saved key reaches them, so a sandbox that was already deleted elsewhere can now need the extra question. What Tensorlake really answers for another project's sandbox was not tested.

Choosing **Cancel** when Farhelm asks whether to delete a recipe anyway keeps its usable Tensorlake snapshots.
If deletion fails, Farhelm keeps the snapshots it can still use, but it can't recover one Tensorlake has already deleted.

After a failed setup, Delete sandbox can remove the entry without a saved API key if Farhelm has neither a sandbox ID nor a pending creation request. The confirmation warns that a crash or an older version may have lost the record of a sandbox still running at Tensorlake.
