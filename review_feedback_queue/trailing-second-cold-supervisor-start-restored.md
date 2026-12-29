# A second cold supervisor start before the restored chat reports can skip mandatory Delete confirmation and end the agent

Reviewed commit: 494e947b3cd2c68c11d385f022c9bbb21727eeb2

## TLDR

With Skip session confirmations enabled, a second supervisor start can let Delete end a restored chat without the
promised warning before that chat has reported its first status.

## Details

Review chat-7/l2 at 494e947b3cd2c68c11d385f022c9bbb21727eeb2

At crates/farhelm-supervisor/src/service/core/host_handover.rs:1335-1345 adoption persists the new generation.
service/core.rs:7959,8489 assigns AwaitingFirstState in memory only. On a new process service/core/direct_agents.rs:679
skips that same generation. With the runtime still retrying, the ordinary Unknown is provisional. A helm offline through
the first startup can still have the old exit. crates/farhelm-helm/src/store.rs:11471-75 and session_cache.rs:141-149
copy it by session ID. Trace two cold starts while the verified host cannot provide state and a first listing on the
second start. The test covers two reloads sharing handles, not two processes. Persist the pending first-state marker
across cold starts or scope cached status to a launch identity. Revision: traced the destructive consequence. Even a
helm which saw the initial authoritative Unknown loses its protection. At
crates/farhelm-supervisor/src/service/core.rs:7929-60,8122-49 the first process records the address but a second cold
process has no held handle. service/status.rs:893-897 therefore emits provisional Unknown during connection.
crates/farhelm-helm/src/session_cache.rs:141-149 copies Unknown but not unknown_authoritative. In
crates/gui/farhelm-gui/src/session_list/delete.rs:422-435,446-459,471-479 an ordinary tabless session with Skip on now
sends immediately. crates/farhelm-proto/src/lib.rs:1776-83,3882-89,3968-72 gives NoTabs.
service/core.rs:16083,16189-16210 does not require the main agent ended, so if the host becomes reachable by teardown a
live agent can be ended. This route needs neither a stale Exited row nor anyone misreading it. R-CR7XB and R-A2A3P
require asking until the later launch reports. The current test (service/core/tests/direct_agents.rs:14694) reuses a
supervisor. Synthesis, retained highest after checking admission. The affected starting cache can be empty or contain
authoritative Unknown. It must not contain Exited (c3). For a tabless non-environment session, Skip enabled and no other
action pending, session_list/delete.rs:514-523 sends refuse_if_tabs_open alone.
crates/farhelm-helm/src/sessions.rs:4910-14,4965-69,5397-5405 reconstructs NoTabs and forwards an ordinary user Delete.
crates/farhelm-supervisor/src/service/handlers.rs:1484-1523 obtains admission and lifecycle locks, then :1390-1402 uses
this guard. The later check at :1529 is bulk replacement only. With intact records, healthy socket directory, matching
host, no tabs and no damaged or unreadable extra hosts, core.rs:16236-60,16282 admits it. session_hosts.rs:891,1705-16
excludes the runtime-held host from unreadable records. A temporary retry is not a foreign tag
(core/direct_agents.rs:965-74). teardown.rs:544-551,734-745,808-814 sweeps and ends the host. The host can even have
recovered between the click and admission. No failed-run or ended-agent condition was sent. The original
directory-refusal fixture would itself block teardown while the directory remained refused (sweep/CONTRACT.md:358-363),
so do not infer deletion from that fixture. This is an incomplete fix for pre-existing reuse, specifically loss of the
new mandatory warning after a second cold start.

Suggested bucket: highest, possible loss of a running process without required confirmation. Confidence: confirmed by
source only.

Possible coverage: R-6BT3F, R-N0Z5E and R-A2A3P. Ordinary restart treatment for refused hosts does not explain accepting
a previous launch's status before the first state.
