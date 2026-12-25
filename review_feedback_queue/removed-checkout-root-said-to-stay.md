# Delete says a checkout stays where it is after its parent folder was removed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

To free disk space a user removes their whole folder of checkouts, then deletes the leftover sessions. Each Delete
warns: the managed checkout at PATH "was not archived and stays where it is", because "its checkout root no longer
matches what was recorded: No such file or directory". The notice contradicts itself. If the folder is on a disk that is
unplugged, the notice does not say that either.

## Details

Bucket: `other`. Wrong information, nothing lost.

`archive_last_reference` first verifies the parent folder (`crates/farhelm-supervisor/src/service/teardown.rs:1259`) and
turns every error into `ArchiveSkipped::untouched`, which reads as "stays where it is" (line 912). `verified_root`
(`crates/farhelm-supervisor/src/working_copies.rs:1763`) returns a bare not-found error when the folder is absent.
Dropping the record without claiming that the checkout is gone is right, since the disk may only be unmounted. The words
are wrong.

Fix: for a missing parent folder, say "The checkout folder ROOT is not there now, so nothing was moved. If it is on a
disk that is not connected, the checkout PATH is still on that disk. Farhelm no longer manages it."

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
