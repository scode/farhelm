# A helm offline through recovery can reuse an older launch’s status after the restored host disconnects

Reviewed commit: 494e947b3cd2c68c11d385f022c9bbb21727eeb2

## TLDR

The session list can still show a running chat as ended if Farhelm missed the brief period when its new status was
available.

## Details

Review chat-7/l3 at 494e947b3cd2c68c11d385f022c9bbb21727eeb2

crates/farhelm-supervisor/src/service/core.rs:5082-87 treats a retained core as sufficient to end the wait for every
helm. The changed status test in service/status.rs:2276 covers retrying with a core as provisional. A disconnected helm
can miss both the initial authoritative Unknown and the definite status. When it next refreshes during a retry,
crates/farhelm-helm/src/store.rs:11442-75 matches only by host/session and session_cache.rs:141-149 retains the backup
launch’s status and flags. Trace a durable cache with Exited and a first refresh during that reconnect. Carry launch
identity with status and require a matching identity for retention. Related to l2 but needs no second supervisor start.
Synthesis, kept at other. This is a remaining cache-spec gap in #7024, not evidence that the patch newly introduced
cross-launch reuse. The supervisor already obtained a state here. service/status.rs:893-897,2265-2285 and
direct_agent/CONTRACT.md:809-815 deliberately make its next disconnect provisional. The per-helm previous row need not
be from this run (R-PR742). In the stale Exited case agent_known_ended is true, so the tabless request requires
NothingAlive. It cannot follow l2's NoTabs path (see c3). There is no established process loss here.

Suggested bucket: other, stale listing and action prompts during a rare reconnect. Confidence: confirmed by source only.

Possible coverage: R-N0Z5E says "Later disconnects are provisional." R-PR742 retains cached status, but neither explains
why retaining a different launch's status would be acceptable.
