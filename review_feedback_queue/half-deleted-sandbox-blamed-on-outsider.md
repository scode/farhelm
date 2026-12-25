# After Farhelm deletes a sandbox but not its snapshots, the host says that someone else deleted it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user deletes a sandbox. Tensorlake ends it but refuses to delete a snapshot. The question shows the reason once.
After it is closed, the host says that its sandbox 'was deleted outside Farhelm' and that deleting the host removes it
from the list. That sounds like mere tidying up, so the user may leave it while the snapshot storage goes on costing
money.

## Details

`delete_binding` ends the sandbox and then lists and deletes its snapshots
(`crates/farhelm-helm/src/tensorlake/hosts.rs:693-719`). A failure there only releases the hold on the host, unless a
whole environment was being deleted from a session (`crates/farhelm-helm/src/hosts.rs:1766-1772`). The next status check
finds the sandbox gone and uses the general text (`tensorlake/hosts.rs:110-120`). `hosts_tests.rs:775-845` pins that the
host stays listed.

To verify, make a snapshot deletion fail and read the host's state afterwards. A fix records that Farhelm ended the
sandbox and shows 'Sandbox deleted; its snapshots could not be deleted' with Retry, as failed deletions from a session
already do.

Confidence: confirmed from source.

Suggested bucket: `other`. It is rare, and following the advice on the host finishes the job.

Possible cover: R-BPR6W gives the wording for a sandbox that Tensorlake no longer has. R-AJ1SR accepts that a late
reason reaches only the log, not a false cause.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
