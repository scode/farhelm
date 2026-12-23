# After a restart, a hung agent host whose session may still run no longer stops Uninstall

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

Farhelm now treats a session as possibly still running once it has given up reading its agent's host, and Uninstall
refuses because of it. After Farhelm restarts on that host, the session reads as exited again until the host has been
re-read. If the host accepts connections but does not answer, that lasts as long as the hang. Uninstall goes ahead in
that time.

## Details

Bucket: `other`. No shipped route is shown to an agent still running behind a recorded exit; one would make this
`highest`, since Uninstall could then remove Farhelm under it (`trailing-stop-guard-passes-failed-direct-launch.md` is
bucketed the same way). What is established is that the guard which refused Uninstall stops refusing for as long as the
host hangs. An independent check disagreed with dropping it as filtered. `R-N0Z5E` may cover it, but it doesn't mention
Uninstall. The report of plan `exited-unusable-direct-agent-unknown` left the restart case alone because of "the moment
it takes to refuse the process once more", which a hang is not, and #6010 fixed the same state after a failed Delete.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `direct-listing/f2`

After a supervisor restart, a refused agent host that is slow or hung lists as Exited again until it is re-read, so
Uninstall counts its session as ended

Location: `crates/farhelm-supervisor/src/service/status.rs:331` (findings log line 10).

Commit: 15e39490ff5a94e83a78c657eb1346689e91a40a (incomplete fix, not a regression: before it the row read Exited all
the time).

Details: the refusal lives only in the runtime's memory (DirectStatus::refused_for_good, KnownRun::refused in
crates/farhelm-supervisor/src/direct_agent/runtime.rs); a reload starts a new runtime at Link::Connecting without it. In
crates/farhelm-supervisor/src/service/status.rs the refusal rung (about 322-328) is then skipped, evidence is
Unattributed, and a terminal record falls through and shows Exited;
a_host_refused_for_good_lists_as_an_authoritative_unknown pins that for Connecting.
crates/farhelm-helm/src/provisioning/service.rs:4409 filters on agent_known_ended from that live list, so the session is
not counted, and nothing there asks whether the runtime has read its host yet. The doc comment of
a_failed_delete_keeps_a_refused_host_s_session_unknown (service/core/tests/direct_agents.rs) calls this same state a bug
when a failed Delete causes it. Guarded Delete is safe here: still_alive_for_delete (service/core.rs) refuses when
agent_running() is None. A fix could keep the refusal durably, or have the listing mark a recorded-ended direct session
whose host has not been read yet so that Uninstall can refuse or wait. Verify by listing such an entry with
Link::Connecting and passing it to require_no_running_sessions.

Suggested bucket: other. Harm needs an agent that still runs behind a durably recorded exit, and I found no shipped
route to that; one would make it highest, since Uninstall could then remove Farhelm under a running agent. Confidence:
likely; the status and Uninstall behavior is confirmed by source, the unverified premise is that route. Nothing was run.

possible_cover: R-N0Z5E (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md) says of a connecting runtime that 'a
durable exit ... still shows', but does not discuss Uninstall or a host refused before the restart. R-SJSYW and R-K8PV2
accept only sessions started during the removal.

proposed_drop: none.
