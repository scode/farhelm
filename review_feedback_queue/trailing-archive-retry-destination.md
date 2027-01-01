# A failed archive retry can still send the user to an unrelated or never-tried destination

Reviewed commit: 0acf0f8de94c5b0c22f95b90e860f51ef148f480

## TLDR

If the trash name already exists and the next name cannot be recorded, Delete can point the user at the other checkout
as a possible location of their own.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-1/l10` at `crates/farhelm-supervisor/src/service/teardown.rs:1339`.

Commit `0acf0f8de94c5b0c22f95b90e860f51ef148f480` (incomplete fix, pre-existing case)

Under crates/farhelm-supervisor/src, working_copies.rs:2008–2014 handles AlreadyExists by updating the journal before
the next rename. If this write fails leaving the old journal readable, it names the occupied path even though no rename
succeeded. Even on exhausting all 8 collisions (:129,2030), the last journal entry names a fresh path never attempted.
service/teardown.rs:1339–1354 equates a pending journal with a possible move and :935–952 prints that path. Verify by
following a returned repoint error after the first collision and a later successful retirement. Carry an explicit
pre-rename failure classification for fresh moves where every attempt definitively refused, while keeping pending
recovery and ambiguous errors conservative.

Suggested bucket: other, incorrect location advice on rare failure.

Confidence: confirmed by source for exhaustion, single collision case depends on a transient journal error.

Possible cover: R-74JV4 requires the destination when it may hold the folder. No attempt could have moved it to these
destinations. R-JT6BN preserves an ambiguous journal.

Proposed drop: none

## Review through e9b79ca5 (checkout-1/f1)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

If every attempt to move the checkout to the trash hits a name collision, Delete points the user to a second location
where it never put files.

Review report checkout-1/f1 on 206d9fea361a90f640f0c990e74961c2defe8ecb

crates/farhelm-supervisor/src/working_copies.rs:2023-2049 rewrites the journal even on the last AlreadyExists and
returns DestinationExhausted without attempting the last recorded name. service/teardown.rs:1620-1639 reads that entry,
:289-315 treats this as Confirmed with a possible move and :328-380 offers manual removal advice for two possible
locations. :1224-1228 also sends the untried path to Copy path at range end. Trace the last loop iteration to verify.
Treat exhausted collisions as unmoved, retaining appropriate identity caution during recovery.

Suggested bucket: other, extremely rare incorrect location. No established route to deleting another folder.

Confidence: confirmed by source, no execution.

Possible cover: R-74JV4 requires possible destinations, not an untried name. The earlier code also listed the journal
entry, but the manual removal advice is new.

Proposed drop: none.
