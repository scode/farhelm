# A timeout before the address check can tell the user the machine and account were confirmed

Reviewed commit: 6489c61d1b886eefeaece9c8a224f996b2843aca

## TLDR

If the local database stalls, the user can be told the new address reached the right machine before Farhelm even tried
it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-1/l12` at `crates/farhelm-helm/src/hosts.rs:1149–1156`.

Source only. Under crates/farhelm-helm/src/, hosts.rs:1149–1156,1190–1199 gives the whole task a fixed post-confirmation
timeout message. sessions.rs:4059–4076 uses that string on expiry regardless of progress. The registry read at
hosts.rs:1212–1215 precedes the ten-second deadline, and the identity read at 1277–1281 is not wrapped by it. Both can
wait for the shared connection (crates/farhelm-common/src/db.rs:332–340). If either waits across the 20-second bound,
the 504 asserts successful confirmation even for a missing identity. Trace a delayed read rather than the
post-confirmation write wait covered by provisioning/tests/new_address.rs:676–705. Track confirmation at expiry or use
neutral wording until confirmed.

Suggested bucket: other. Rare misleading diagnostic, no incorrect write.

Confidence: confirmed by source conditional on a local stall.

Possible cover: R-MBSGY describes the late reply after confirmation, not before.

Proposed drop: none
