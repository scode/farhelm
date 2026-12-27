# The automatic old-build test also passes if Update fails before restarting the supervisor

Reviewed commit: 3e8f7e7ec076a0aef9509e6e9f4e2561e39c8c02

## TLDR

The regression test can stay green if automatic updates stop reaching the check it means to exercise.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l11` at `crates/farhelm-helm/src/provisioning.rs:5451–5480`.

Source only. The original connection already reports 1.0.0. provisioning.rs:5451–5480 requires a failed run, a free
slot, that version and no retry. service.rs:4026–4027 records the current incarnation on failure and
automatic.rs:241–252 skips it, so a failed upload before any restart satisfies the same checks. Assert the specific
both-version failure and that the connection incarnation changed. The manual test at 5352 verifies the message but does
not establish that the automatic path reached this failure.

Suggested bucket: other, test coverage.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.
