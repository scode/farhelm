# Queued prompts are all sent at once, each ending the one before

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Antigravity asks to run a command. Before you answer, you queue three follow-ups: run the tests, commit, summarize the
change. You allow the command, and all three leave the queue together. The approved turn and the first two prompts are
at once shown as finished with nothing under them, and only the last has a turn running. You expected one step after the
other. Whether the agent still does the work of the first two isn't known.

## Details

`send_queued` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:3483-3515`) keeps sending while the agent takes a
prompt during a turn, and its comment says "every one when it takes them mid-turn, each ending the turn before".
`send_prompt` (3400-3437) first ends the open turn as finished. Prompts typed while a session starts go out the same way
right behind the launch's own prompt. Tests in `direct_agent/acp/tests.rs` (about 3982 and 4072) pin both.

The guide says that prompts "wait in order in that queue" (`website/src/content/docs/docs/using/work-in-a-session.mdx`)
and doesn't say that they end each other when they leave it.

Unverified premise: what Antigravity does with a prompt that was replaced before it acted on it. It may keep all of them
in mind and do all the work in the last turn. To settle it, queue two independent tasks behind a permission request in a
real session and see whether both get done. That spends real agent turns.

If work is skipped, a fix is to release one held prompt at a time and wait for its turn to end, while a prompt the user
sends during a running turn may still go at once. If not, the conversation could show the prompts as sent together, and
the guide could say so.

Confidence: confirmed from source that all go in one step and that each ends the one before. The effect on the agent is
unverified.

Suggested bucket: `other`, by what is established. It would be `high` if the agent drops the earlier prompts' work.

Possible cover: `R-S4ME6` in the supervisor's direct agent contract and `R-7SXR6` in `CONTRACT/harness-antigravity.md`
specify that held prompts go as soon as nothing asked of the user is pending. Neither gives a reason for sending them
together.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
