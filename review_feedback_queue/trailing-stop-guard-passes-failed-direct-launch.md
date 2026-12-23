# Stop accepts a failed chat-view launch that is not known to have ended

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

When a chat-view agent failed to launch and Farhelm cannot tell whether anything of it is left, a Stop that was meant
only for an agent that had already ended is accepted instead of being refused. In practice what is left is normally a
dead launch, so a working agent is not known to be at risk.

## Details

Bucket: `other`. A route to a running agent behind such a row would move this to `highest`. The independent drop check
agreed that it is outside `highest` as it stands (`DR3`).

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `supervisor-direct-agents/f1` (findings log line 16); location:
`crates/farhelm-supervisor/src/service/handlers.rs:930`. Source and contract analysis only.

Commit: e745211b32e14933fe8c8ecdcf3ad36c946711b9 (it added the 'may still have a host' evidence and used it for the
listing only; the Stop code is older).

Details (source reading only, nothing executed): handlers.rs:846 refuses only a Launching outcome; handlers.rs ~897-912
maps a direct session with no runtime to not running; so handlers.rs:930 passes although
RunCells::known_to_have_no_host() is false and the listing says agent_ended=false. R-JGQCF
(crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:450) requires 'authoritative evidence that the agent has ended,
including for an entry without a terminal'. The same row also escapes the refusal every Stop, guarded or not, owes an
unconfirmed launch with no main terminal: R-Y0HXW (CONTRACT/sessions-lifecycle.md:289) and R-2ABHP
(service/sweep/CONTRACT.md:481), whose check (core.rs:5857) tests only the Launching outcome. A plain Stop needs no
stale row.

(a) Can a client send this guard from a row listed as ended before a supervisor restart? Yes in narrow windows: the
desktop's Stop and bulk questions keep the guard of the row they were drawn from (session_list/stop.rs,
guard/question/Frozen), and the helm is routable while still serving its cached list between connecting and its first
refresh (manager.rs ~381, ~6619). Rows are not marked stale in that window, because stale is derived from
HostState::is_connected (manager.rs ~729), so Stop stays enabled. The agent CLI never sends this guard
(agent_requests.rs:659-661), nor does a plain helm request (sessions.rs 3182-3242).

(b) Would cleanup reach a process? Yes: the recorded scope when the launch was scoped, else the session marker sweep.

But a live agent there: a pre-schema-44 failed row with no address needs a launch failure report (preparation_origin,
store.rs:4053, returns none without an address). Every record_launch_failure caller in launch.rs (1418-1690, 3389-3398)
is on a path where the launch program returns an error and exits without running the agent. So its host would hold a
dead child, plus at most background leftovers.

Fresh schema 44 database: no ordinary route found. The observer records nothing while the host is unattributed, refused
creates and reboots store proof, an ambiguous Restart failure stays Launching, an aborted Restart restores the earlier
proof, and failed rows with an address get a runtime.

Verify: read those lines. Fix: when a direct entry has no runtime and known_to_have_no_host() is false, refuse Stop as
an unconfirmed launch, naming Delete and Restart; add a handler test.

Suggested bucket: other; a missing refusal the contract asks for, without a known harmful route. Confidence: confirmed
for the guard passing (from source); harm not established.

possible_cover: R-9BG71's leftover-run exception names Delete and Replace only, not Stop.

proposed_drop: none.
