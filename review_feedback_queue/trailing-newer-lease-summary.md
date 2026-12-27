# Cleanup summary is ambiguous about when to stop

Reviewed commit: c14649d52769b3d810336dd38ae75f6d7f21b707

## TLDR

The summary can still suggest that cleanup continues if a newer lease is live. The exception concerns only whether to
report failure.

## Details

The revised wording “stops the pass and fails unless a newer lease is live” can still attach the exception to both
verbs. The detail distinguishes stopping from reporting.

### Evidence at the reviewed revision

The revised wording “stops the pass and fails unless a newer lease is live” can still attach the exception to both
verbs. The detail distinguishes stopping from reporting.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-1/l14` at `crates/farhelm-helm/src/credentials/INTERNALS.md:22`.

Commit `c14649d52769b3d810336dd38ae75f6d7f21b707` (rewrites summary retaining older contradiction).

crates/farhelm-helm/src/credentials/INTERNALS.md:20–22 says “stopping on `Replaced` unless a newer lease is live”. Lines
115–127 require stopping either way. If the launch file gets Replaced with a newer lease live, following only the
summary could start GitHub work and invalidate its stamp on the old pass. provisioning/credential_delivery.rs:1856–1875
returns before GitHub and 1904–1906 suppresses only the failure report. Say always stop and suppress the report only
with a newer live lease.

Suggested bucket: other, rule inconsistency only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
