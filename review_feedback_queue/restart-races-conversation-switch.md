# A conversation switch during Restart can stop the agent, refuse the Restart and leave none on offer

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a user clears or switches the conversation inside a terminal agent just as Restart is running, Farhelm can stop the
agent and then refuse the Restart. Pressing Restart again works only if the new conversation had already been confirmed
as saved. Right after a clear in Codex, or a new conversation in Grok, Restart may not be offered at all.

## Details

Bucket: `other`. The conversation switch must land in the seconds a Restart takes. The agent was going to be stopped
anyway and its conversation record is untouched. What remains is a refused Restart, sometimes with no offer afterwards.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-9/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Case 1 (the earlier conversation is resumed) is accepted by R-BPTZ2 with R-75ND8 and
R-3XDE5. Case 2 is not clearly covered. R-BPTZ2 says that the last comparison "stops the relaunch, after the old agent
has been stopped" only in its text about directly integrated agents, and nothing says that a session may be left with no
Restart afterwards. R-75ND8's "or none" is the closest text. R-8G7M0's detail now says that such a change stops the
relaunch after the old agent has been stopped, but not that a session may be left with no Restart afterwards. A report
that only changed how the same Claude conversation is stored, before the old agent was gone, no longer stops it.
(CONTRACT/sessions-restart.md, R-BPTZ2 and R-75ND8)

`restart_session` (`crates/farhelm-supervisor/src/service/core.rs`) drains waiting reports at capture_pass(true)
(core.rs:13302), and takes its snapshot after that. Since plan `restart-finds-the-conversation` it drains them once more
after the stop, but only when no conversation is named and the session is a Claude one whose conversation has no
recorded finished turn. For those, case 1 below becomes case 2a. Everything up to the end of the stop can take seconds.

Case 1, the report is still on disk at the relaunch: it belongs to the old launch and is discarded
(service/capture/INTERNALS.md R-BDF3S), so the earlier conversation is resumed. R-BPTZ2 and R-75ND8 accept this case; it
is described here only for context.

Case 2, another pass applies it first: store.rs begin_relaunch_named compares the captured conversation and its
ownership version with the snapshot and returns OfferChanged before its first write, so the row keeps the new
conversation and its generation. core.rs relaunch returns the Conflict before it takes the session off the map, so the
session stays listed. The agent has been stopped by then.

Case 2a, the new binding is resumable: a second Restart resumes the new conversation.

Case 2b, it is still pending: `vendor/codex.rs` admits a clear without a persisted root record as not resumable, and
`vendor/grok.rs` admits a selection whose files do not verify yet. Restart is then not offered. Only a later report from
the agent confirms the binding, and the stopped agent sends none.

In no case does Farhelm touch the agent's own record of a conversation.

What to decide: whether case 2 is accepted for terminal agents, and if so to say it in R-BPTZ2, which today spells out
the refusal after the stop only for directly integrated agents.

Confidence: confirmed by source; nothing was executed.

Possible cover: R-BPTZ2, R-8G7M0, and R-75ND8's detail, which lists accepted gaps "under which Restart may resume an
earlier conversation or none".
