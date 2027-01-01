# A discarded active listing can leave a billed sandbox on its old idle deadline

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A sandbox can suspend shortly after work ends instead of getting the full idle interval.

## Details

Review report warnings-2/l1 on 81c7b6274560fb9d4d8b6f1bf25348109df5e3bf

Revision of the earlier candidate. Unlike Rename, a settled keyed managed-checkout retry from an agent has no target
mutation guard. See crates/farhelm-helm/src/agent_requests.rs:2187-2208,2412-2473 and sessions.rs:1816-1837. It advances
the epoch even on identical data (manager.rs:3444-3463). If a previously idle sandbox reports Running on another session
in a concurrent refresh, manager.rs:8137-8154 discards it before observe_listing at 8159. A clean retry after that burst
sees false already and records no time (manager/activity.rs:69-77). The expiry check can now see idle and suspend on the
old deadline (environment/auto_suspend.rs:245-277,110-149). R-AM9XZ and R-4EN7D require a full interval after observed
activity clears. Inspect a standalone billed host targeted from another host with no active input or approvals there.
Let discarded blocking observations inhibit suspension, never let discarded idle observations clear the inhibitor.

Synthesis: A fleet agent repeats its own successful managed GitHub checkout create with the original key and explicit
standalone Tensorlake host. Request identity is scoped to that asker (agent_requests.rs:2174-2190). Inspection reads a
settled result (service/core.rs:10642-10649), with no new approval or launch. The other session can be an agent doing
background work with no new input near the old deadline. A successful discarded list is not a failure veto
(manager.rs:7764-7774). R-7TRZ7 leaves published health unchanged, but R-G5W07 and environment/CONTRACT.md:871-887
require the raw activity check independently. The impact is early freezing after the burst ends, not suspension of
still-visible work. Missing timing premises are that only the discarded sample catches the work and no other inhibitor
resets the clock before expiry. No live observation.

Suggested bucket: other, requires a narrow overlap and the sandbox can resume

Confidence: likely, source path only, depends on a short activity burst ending before the next accepted list

Possible cover: none

Proposed drop: none
