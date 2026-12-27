# Failed direct Restart still discards Podman warnings from the replacement launch

Reviewed commit: d11837547f692522578906231ee1f0c11ed55290

## TLDR

Likely, based on source inspection. When a replacement agent starts but its launch fails, Restart can leave a container
running without telling the user which one to check.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `history-1/l5` at `crates/farhelm-supervisor/src/service/core/direct_agents.rs:4215`.

Commit `d11837547f692522578906231ee1f0c11ed55290` (incomplete fix of existing omission).

crates/farhelm-supervisor/src/service/core/direct_agents.rs:2945–2958 now notifies for the old run. Lines 4118–4155
handle a failed start whose agent can already run, e.g. a wrapper starting a container before the first stage times out.
Lines 4215–4235 sweep that generation's recorded scope but discard the successful Reaped report and never notify on
error either. CONTRACT/process-cleanup.md:324–326 includes failed launches, 405–408 and
CONTRACT/notifications-notices.md:293 require the warning even when process cleanup passes. Inspect both sweep results,
preserve container names on rollback and ambiguous failure and associate the warning with the surviving session without
overwriting the first sweep's warning.

Suggested bucket: other, rare cleanup diagnostic.

Confidence: likely, source only, requires a scoped replacement to have started a container before the start failure.
Additional contract check: R-XJFA6 (CONTRACT/durability-and-upgrades.md) allows untracked processes for two independent
rare faults. A persistent Podman configuration that cannot stop the user's containers does not require a second
transient fault, and the explicit warning duty is separate from guaranteeing cleanup. service/notifications.rs:411–449
fences on generation, so use the claimed replacement generation, not the former entry. The new test in
tests/e2e/scoped_podman.rs:388–436 only starts a container in generation zero.

Possible cover: none.

Proposed drop: none.
