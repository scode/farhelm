# A queued prompt released just as Restart closes the old run is shown as sent but never sent

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the agent finishes its turn at the instant a confirmed Restart closes the old run, the next queued prompt can appear
in the carried transcript as an ordinary sent prompt. It never reached the agent, and the usual warning that a queued
prompt was not delivered is missing.

## Details

Bucket: `high`. The transcript says a prompt was sent when the agent never got it, and nothing warns the user. The
window is short and the text stays readable in the transcript, so `other` is arguable; the higher bucket is used.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-direct-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No queue file covers it. trailing-reopened-runtime-lost-prompt-unwarned.md is about a
failed Restart, not a successful one.

Location: `crates/farhelm-supervisor/src/service/core/direct_agents.rs:3490`. From reading the source; nothing was
executed.

Restart closes the run with `close_if` (`direct_agents.rs:3472-3485`), which only sets state.closed
(`direct_agent/runtime.rs`, `mark_closed`). It then awaits `tell_restart_viewer` (3486) and only afterwards reads
`old.carried_run()` (3490-3501). The runtime's task tests `is_closed` only at its loop head, while `on_event` applies an
event to the core without looking at closed, both from the select in serve and from Feed during a host request. An event
read between the close and `carried_run` is therefore applied. If it ends the turn, `end_turn` calls `send_queued` in
the same step (`direct_agent/acp.rs:3463-3465`), which takes the prompt off the queue and puts its UserPrompt and
TurnStarted in the transcript. The loop then returns `Ended::Closed` before flush gives the message a position, so it is
never sent. `carried_run` reports it in the transcript and not in queued, so `restart_carry` (908-914) writes no
warning.

Route: an agent that takes prompts mid-turn does not queue behind a plain turn. R-S4ME6 leaves prompts queued during a
turn only behind a permission request or after a cancel. So: the user cancels a turn, sends another prompt that waits
for the cancel, then confirms Restart, and the turn's end arrives as the run closes. An agent that takes no prompt
mid-turn queues behind any turn.

Spec: R-ACCKR (`direct_agent/CONTRACT.md`) requires Restart to name each prompt the run still holds. R-BQ832
(`INTERNALS.md`) carries 'the run's as the close left it', and the comment at 3488-3489 says what the agent writes after
the close is not carried. The `close_if` docs know that a prompt can be 'released into a closed runtime whose task sends
nothing more', but treat that only as a consent question. Tests: `a_restart_carries_the_prompts_still_held` and
`a_restart_names_each_prompt_its_run_still_held` read a settled core or call `restart_carry` directly; I found none that
applies an event after the close.

Fix: read the carried run in the same lock hold as the close, or have `on_event` ignore events once state.closed is set.

Suggested bucket: other. The window is short and the loss is prompt text the user can retype, but the transcript
misstates it as sent. Confidence: confirmed by source reading, not executed.

Possible cover: none known.
