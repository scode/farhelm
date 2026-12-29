# Plain Restart can skip the saved endpoint check if a concurrent create evicts its launch from the cache

Reviewed commit: 83efc2ce913b0283eae164c7c8781acdf04b24eb

## TLDR

On a full host, an unrelated new session can push an older one out of the helm's listing mid-Restart. If a Codex
endpoint was saved after the goal check but has not reached the host, Farhelm can restart Codex using the host's own
account despite the new setting.

## Details

Review codex-2/l1 at 83efc2ce913b0283eae164c7c8781acdf04b24eb

Revised because the cap supplies a normal cache eviction route. A stronger case needs no delivery failure. On a
connected persistent recipe host, edit its recipe after a successful goal inspection to add a tokenless Codex endpoint.
The supervisor keeps the old snapshot until reconnect (CONTRACT/environments-credentials.md:410-411). The user can
confirm the goal with the inspection already received (crates/gui/farhelm-gui/src/session_list/restart.rs:683-708).
crates/gui/farhelm-gui/src/session_list/restart.rs:740-748,783-785 sends consent without a launch edit.
crates/farhelm-helm/src/sessions.rs:4080-4095 supplies no separate expected launch. After resolve_owner's second
membership read (:908-924), a concurrent create can evict the oldest other cache row (store.rs:11665-11707, distinct
database calls at :12756-12786, 500 rows per crates/farhelm-proto/src/lib.rs:473, also
crates/farhelm-supervisor/src/service/listing.rs:26-56), without deleting that session or changing host incarnation.
restart_source (:880-893,6889-6902) now returns None for launch. :4208-4216 skips admission. :4016-4031 still accepts
consent whose inspected launch matches its embedded expected launch. sessions.rs:4381-4402 forwards it without another
endpoint check. For endpoint admission the supervisor checks only its delivered snapshot
(crates/farhelm-supervisor/src/service/core/direct_agents.rs:1907-1915,4136). R-JQ5EK CONTRACT/harness-codex.md:205-207
requires both checks. Include the inspected expected launch in the endpoint check or refuse a missing source for a Codex
resume. Verify by tracing these separate DB reads around the capped mutation write.

Suggested bucket: other, rare wrong account selection, no loss of existing work established. Confidence: likely,
requires concurrent cache eviction while delivery is stale and otherwise valid consent. Source analysis only.

Possible coverage: R-AMVY9 addresses damaged cache reads, not endpoint admission.
