# Update can report success when the old supervisor answers and immediately disconnects

Reviewed commit: 3e8f7e7ec076a0aef9509e6e9f4e2561e39c8c02

## TLDR

An update can say it worked even though the supervisor that answered was still the old version.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l4` at `crates/farhelm-helm/src/provisioning/service.rs:4296–4305`.

Source analysis. service.rs:4398–4409 accepts a fresh connected snapshot but discards its build. At 4296–4305 and
4322–4335 the new check reads a second snapshot. manager.rs:2688–2708,2724–2725 releases the actor map lock between
those reads. If the connection drops and the actor publishes another state between them, the second check returns None
and the run keeps Completed, contrary to R-27MHZ. Similarly a fresh skew refusal can lose the version-specific
explanation. Compare the build within the fresh success and ticket-qualified skew branches using the same status. Verify
by reviewing the decision for a fresh old-build snapshot followed by Connecting. The new tests hold the old build
connected. No execution.

Suggested bucket: other, narrow race and misleading result.

Confidence: confirmed by source, timing dependent.

Possible cover: none. The comment at 4320–4321 is not an exception in R-27MHZ.

Proposed drop: none.
