# Bulk Replace can delete a session whose agent ended while Farhelm was not running

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

Restart/Replace on several marked sessions should never throw away a session that could be resumed. If a chat-view agent
starts its conversation while Farhelm's host service is not running, and the process holding that agent also ends before
the service is back, Farhelm treats the session as having nothing to resume and replaces it, removing it from the list.

## Details

Bucket: `highest`, kept from the finding this is the rest of: the session's offer to resume a valid conversation is
lost. The agent's own saved conversation is not deleted. `R-XJFA6` accepts some outcomes of two rare faults together
without naming this one, so it may be `other`.

Narrowed by the plan `failed-restart-keeps-conversation`, which fixed the cases where Farhelm had reached the agent's
process: it now refuses when the agent named a conversation that is not saved, and when the process ended with output
Farhelm knew it had not read. Left here is a process Farhelm never reached again, for example after the machine rebooted
while the agent was starting. The original finding named it in one sentence: "A host that dies while no supervisor runs
gives the same result without any replay."

Details (source reading only, nothing executed): the runtime finds no host and its link reads `Gone`, so
`agent_running()` is `Some(false)`, and it has neither a conversation nor unread output to report (`SharedState::unread`
in `crates/farhelm-supervisor/src/direct_agent/runtime.rs` is set only once a host has answered). `check_bulk_replace`
(`crates/farhelm-supervisor/src/service/core.rs`) passes. R-M429Y (`crates/farhelm-proto/CONTRACT.md`) says Replace
refuses a resumable or unverifiable source.

Why it needs a decision: refusing here would refuse every chat-view session without a saved conversation after every
reboot, although nearly all of them never had one, and trying again would never help. Restart/Replace on marked sessions
is meant for sessions like those. `bulk_replace_refuses_an_ended_run_whose_conversation_was_never_recorded` expects a
session whose launch provably has no process left to be replaced.

Also left, for a single session: after a failed Delete that ended the agent's process, a plain Restart does not know of
a conversation the agent named and Farhelm had not saved, so it resumes an older one or is refused. The remembered
conversation is used by the check for marked sessions only (`SharedState::last_named`), since one read while still
catching up may be one the agent already left (R-K32D7).

A related case, from reading the source only and not traced to an actual replacement: when a Restart that names a
conversation fails and its new process may remain, nothing the previous run named is handed on
(`publish_ambiguous_direct_restart` in `crates/farhelm-supervisor/src/service/core/direct_agents.rs`), because it was
another run on another host. If the new process then ends before it ever answers, bulk Replace knows of no conversation.
