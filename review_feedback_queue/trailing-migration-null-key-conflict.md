# Schema 115’s store rule requires inserting null keys into a record its migration test requires preserving byte for byte

Reviewed commit: 5ece02f30c63e222fd0371531ec18a09aca98e96

## TLDR

Implementing the written upgrade rule literally would fail the new migration test. There is no demonstrated change to
users’ selections.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-1/l18` at `crates/farhelm-helm/src/store/INTERNALS.md:76`.

R-D550Q at crates/farhelm-helm/src/store/INTERNALS.md:76–78 says both JSON paths are set to null in every valid
environment record. The UNKNOWN record in store.rs:20197,20260 lacks claude_environment and has null github. It is valid
under provisioning/credential_delivery.rs:326–347. Adding the missing key would fail the exact byte assertion at
store.rs:20287. The SQL at 6189–6196 leaves this row unchanged. Qualify R-D550Q to require the rewrite only when at
least one stamp is known and preserve already unknown rows, consistent with R-FZTH7 at credentials/CONTRACT.md:459–463
and the test at store.rs:20187–20192.

Suggested bucket: other, conflicting test and contract.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
