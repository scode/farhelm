# Trash tells users to delete a session that has no session record

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

For a leftover checkout membership without a session, the new refusal directs the user to delete a session that cannot
be selected.

## Details

Review report trash-1/l6 on ffe4983c6620e8e0affd1c4ac1278f957a25d650

crates/farhelm-supervisor/src/working_copies.rs:1018-1029 retains unmatched membership rows. store.rs:3563-3568
conflates a missing row with an empty title. checkout_trash.rs:946-968 falls back to the member ID and prescribes
deleting that session. The changed test at :2126-2147 explicitly expects that advice without a session row. R-RXSFZ
(CONTRACT/checkouts-trash.md:108-109,427-433) and R-NN29A
(crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md:125-133) protect retained work but do not justify that
advice. Project whether the session exists, keep refusing removal, and explain a missing record instead of requiring an
impossible Delete. Change both test expectations and assert the missing session premise.

Suggested bucket: other, incorrect guidance for inconsistent stored evidence. Confidence: confirmed for the documented
corrupt-record case by source. No ordinary writer producing corruption asserted.

Possible cover: none.

Proposed drop: none
