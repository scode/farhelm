# Reopening Settings loses the import guard for an outstanding leftover Delete

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

Close Settings during slow leftover deletion and reopen it. Import can open the file chooser instead of explaining why
you must wait.

## Details

The reviewer traced this behavior to an earlier change, 4f0df7b5a531df4295bfd7bdafb8029bcad16cee. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 4f0df7b5a531df4295bfd7bdafb8029bcad16cee. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `sandboxes-1/l12` at `crates/gui/farhelm-gui/src/settings/transfer.rs:845`.

Commit `4f0df7b5a531df4295bfd7bdafb8029bcad16cee`. pre-existing at 9a98887502508cbb1a4c667bc2ea7626d8cdcbc4, which
touches both lists.

Attribution update. Blame identifies the dialog-local check. transfer.rs:499-517 opens the chooser locally.
operations.rs:796-804 sends a keyless ordered request outside hosts.rs:1335-1340. Source only. R-NR1D5 allows ordinary
close (settings/editing.rs:1160), but R-818J3 requires refusal at press while a Delete is still out.
crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:401-440 tracks it on the old list with a weak callback, as
does settings/containers.rs:191. settings.rs:279-282,1035-1044 creates fresh pages. settings/editing.rs:970-977 and
settings/transfer.rs:834-855 read only those pages. A leftover is not a host-registry change. Track outstanding requests
per UI session and verify refusal across reopening before reply. No claim that import commits ahead of Delete.

Suggested bucket: other, press-time contract gap. Distinct from the recipe race.

Confidence: confirmed from source for the missing guard.

Possible cover: R-818J3 rationale addresses dropping a page that still exists but text also covers outstanding Delete.
settings-1/l1 concerns recipe Delete only.

Proposed drop: none
