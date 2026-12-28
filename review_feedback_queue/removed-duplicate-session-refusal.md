# Duplicate session refusal says the other entry still holds the machine after removal

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

An attempted launch after removing a duplicate can still say the deleted entry holds the machine.

## Details

### Source from `hosts/f1`

Change under review: 1ae8cbff9194cdd24ac708e3a812023b3392be0f (pre-existing clause retained in #6415)

Location: `crates/farhelm-helm/src/sessions.rs:929-932`

The updated reason now points to Hosts, but still asserts current ownership from a frozen ID. Compare
crates/farhelm-helm/src/manager.rs:15421-15461 with sessions.rs:1580-1612. Between removal and Retry the manager can
only establish that the two entries previously reached the same machine. Use past tense and keep the pointer to Hosts.
Check wording against the manager test after removal and before retry. Synthesis extension: GUI Hosts also uses present
tense for a missing twin at crates/gui/farhelm-gui/src/hosts/identity/phase.rs:581-592. The evidence check in
phase/tests.rs:620-641 verifies the ID but not whether the peer remains listed. Use a historical description there too,
separate from the SSH action in l2.

Suggested bucket: other, stale explanation

Confidence: confirmed (source only)

Possible cover: Related to l2, separate session refusal.

Proposed drop: none
