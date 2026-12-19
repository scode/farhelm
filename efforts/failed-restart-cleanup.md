# Keep cleanup after a failed restart consistent

Status: finished

A failed restart can leave a replacement running or a launcher still capable of starting one. If the session was deleted
in the meantime there may be no later Restart or Delete to finish cleaning up. Keep the common safety decisions
consistent for terminal and direct-agent sessions.

[#5563](https://github.com/scode/farhelm/pull/5563/changes) brought failed direct-agent restart closer to the terminal
safeguards. [#5548](https://github.com/scode/farhelm/pull/5548/changes) and
[#5571](https://github.com/scode/farhelm/pull/5571/changes) show related drift in deletion and startup cleanup. Leave
those two operations out of the first step.

## Constraints

Start in `crates/farhelm-supervisor/src/service/core.rs` and `core/direct_agents.rs` at
`leave_failed_direct_restart_scope` and its callers. Reuse the terminal path's session lookup. Avoid extra I/O and keep
checks on the same side of each lock and await. A failed lookup doesn't establish that a row is gone. Distinguish an
unconfirmed process sweep from uncertainty about whether the host can still start. Preserve host-specific identity
checks, protocols, process roots and refusal behavior. Don't broaden startup cleanup.

Preserve behavior except for actual drift in the decision being shared. Correct that in this plan with a regression test
and a focused fix PR explaining the intended rule and the evidence. Respect spec and approval requirements. For example,
a failed save currently adds context to the terminal error and gets logged on the direct-agent path. Different error
reporting alone doesn't establish drift in when to record cleanup. Report unrelated bugs separately.

## Direction and reassessment

Start with whether to record pending scope cleanup. Record it when the sweep is unconfirmed and the session row is known
to be gone. Share the write too if both callers can still handle errors naturally. Keep useful tests even if an
extraction would hide the evidence each caller has or merely rename a boolean expression.

Did sharing the decision make it harder for the two paths to diverge without hiding meaningful differences? Only then
consider sharing how to fence a late launcher and check the socket again. A later question is when it's safe to restore
the previous record instead of retaining the replacement as launching. Stop if the differences in adoption, transcript
or history carryover, or cleanup order would require a general host lifecycle abstraction.

## Review of failed-restart-cleanup-record

[#5732](https://github.com/scode/farhelm/pull/5732/changes) covers both kinds of session when a restart fails. Only
confirmed deletion leaves a retry after uncertain process cleanup. A read failure proves nothing about deletion. The
paired tests keep that decision consistent without moving either lookup.

A separate investigation in Plan follow-ups covers deletion discovered after a replacement agent has started. We can
check that risk independently of how much code the failed starts can share.

Continue. Next TODO in Plan follow-ups

**Share the checks for a session that could still start after Restart failed.** Cover terminal and direct-agent restarts
where the helper that starts the replacement might still be running. Check how Farhelm stops that helper and checks
again for a newly started session. Share the common checks where the evidence and timing agree. Keep the different
cleanup order and keep the tests even if sharing would hide a difference.

## Review of restart-helper-checks

[#5743](https://github.com/scode/farhelm/pull/5743/changes) tests that both paths check again for a replacement once the
helper that starts it has stopped. They already share the check that stops the helper. A late answer can stop terminal
cleanup before the process sweep. A direct agent can complete the sweep and still have to keep the replacement marked as
launching.

Finish. Sharing more would hide that difference. The tests stop short of applying the final decision to restore the
previous run. If direct-agent startup changes, that’s where a test of the whole Restart operation would help.
