# The Farhelm interface keeps its conversation through restarts and lost connections

An agent in the Farhelm interface keeps its conversation, its warnings and the messages sent to it when a restart, an
update or a lost connection comes at a bad moment. Where Farhelm cannot know whether a message arrived, it says so, and
a long conversation opens over a slow connection.

## Goal

- After a reconnect, a message the agent did read is not reported as undelivered, and a `/clear` whose message was lost
  ends instead of waiting (`trailing-adoption-discards-pin-child-info.md`).
- When an agent fails to reopen its conversation, the warnings about lost messages given meanwhile are still shown below
  the old conversation (`trailing-rehydrate-failed-discards-recovery-warnings.md`).
- A Restart pressed while the agent is still reloading its conversation keeps the whole earlier conversation, with the
  interrupted run's warnings below the separator, each once (`restart-during-load-drops-set-aside-history.md`).
- A message that was on screen when Farhelm on that host stopped in an orderly way (an update, a service restart) is
  still there and reaches the agent afterwards, as long as the agent's host process answers in time
  (`echoed-prompt-lost-at-supervisor-stop.md`).
- After a failed Delete or Restart reopened a session, each message, queued prompt or taken-back prompt that was not
  saved gets the warning a lost connection gives (`trailing-reopened-runtime-lost-prompt-unwarned.md`).
- After a Restart, the warnings name exactly the prompts the old agent still held when it was closed, also when the
  conversation shown is the earlier copy (`trailing-restart-fallback-stale-queued-warnings.md`).
- When the agent has ended, a prompt whose take-back was cut off is counted and worded like the other prompts lost with
  it, without a claim that it was never sent (`trailing-closed-run-cutoff-retraction-maybe-sent.md`).
- No note says that a prompt was not received or not sent when Farhelm only knows that it was not confirmed. Prompts
  that surely never went keep the plain wording (`trailing-cutoff-prompt-note-claims-not-received.md`).
- The rules state that a take-back cut off just before the user's own `/clear` comes back as unconfirmed, and why
  (`trailing-retracting-missing-before-clear.md`).
- An agent with the longest conversation Farhelm sends opens over the slowest connection Farhelm serves (about 110 KB/s)
  (`slow-link-never-opens-long-direct-transcript.md`).
- When launching an agent in the Farhelm interface fails after it started, its processes are ended even if they hide
  their Farhelm marker, or the launch is kept as a session that Delete can clean up
  (`failed-direct-create-skips-pinning-agent.md`).
- Restarting an agent in the Farhelm interface gives the notification about a Podman container that may still run, as
  restarting a terminal agent does (`direct-agent-restart-drops-podman-warning.md`).
- A conversation view kept in the background goes away when its session is deleted or shows its recovery card, without
  waiting for an unrelated change (`trailing-parked-direct-agent-stops-pruning.md`).

## Outcomes

- `trailing-adoption-discards-pin-child-info.md`: `fix code`. When settling messages, use the newest state the agent's
  host returned while its process was identified, not only the exit in it. Size gate: over about 100 lines blocks. PR 1.
- `trailing-rehydrate-failed-discards-recovery-warnings.md`: `fix code`. Give the kept warnings again after the old
  transcript is restored, or copy them into the kept transcript when they are made. PR 2.
- `restart-during-load-drops-set-aside-history.md`: `fix code`. While a set-aside transcript exists, carry that one into
  the new run and put the current run's warnings after the new separator. PR 3.
- `echoed-prompt-lost-at-supervisor-stop.md`: `fix spec+code`. Save accepted input one last time on an orderly stop and
  state the remaining crash case in the rule, or show a message only once it is saved. PR 4.
- `trailing-reopened-runtime-lost-prompt-unwarned.md`: `fix code`. Hand the unsaved messages and unsaved removals over
  with the queued prompts, and give the lost-connection warnings at the first adoption. PR 5.
- `trailing-restart-fallback-stale-queued-warnings.md`: `fix code`. Build the warnings from the old run's queue at the
  close, also when the transcript falls back to the earlier copy. Size gate: over about 100 lines blocks. PR 6.
- `trailing-closed-run-cutoff-retraction-maybe-sent.md`: `fix spec+code`. On a closed run, a take-back that may have
  been sent counts with the other lost prompts: through the held plan's note, or without that plan through the closed
  run's existing drop path. The rule states the behavior. PR 7.
- `trailing-cutoff-prompt-note-claims-not-received.md`: `fix code`. Word the note as unconfirmed and keep the words that
  say a prompt was not sent for prompts that surely never went. The second step in the entry is optional. PR 7.
- `trailing-retracting-missing-before-clear.md`: `fix spec`. Extend the accepted gap to the user's own `/clear`, with
  the reason. No code. PR 7.
- `slow-link-never-opens-long-direct-transcript.md`: `fix spec+code`. Give the first message of a Farhelm-interface
  agent a much longer wait, sized for its largest snapshot at the slowest speed served (the entry says "perhaps 60 s"),
  or have the helm report progress. The rule states the behavior. PR 8.
- `failed-direct-create-skips-pinning-agent.md`: `fix code`. On a failed create, read and pin the agent's process before
  ending its host, then sweep from it, as Restart does. PR 9.
- `direct-agent-restart-drops-podman-warning.md`: `fix code`. Return the cleanup report from the direct agent's restart
  sweep and send the same notification before the new launch is claimed, with a direct-agent test. Size gate: over about
  100 lines blocks. PR 10.
- `trailing-parked-direct-agent-stops-pruning.md`: `fix code`. The existing follower also tracks whether a parked
  session is gone, retired or in its recovery card, so that a change prunes it; the recovery card is also checked when
  parking; the two existing tests push an unrelated update first. Size gate: over about 100 lines blocks. PR 11.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer, all on 2026-12-24

- Messages dropped or refused without a word are reported: "Fix them all", with "The only reason not to fix any such
  things would be a rarity/consequence versus extreme complexity tradeoff." (PR 2, and the closed run in PR 7)
- Losses are closed: "Close them all". (PRs 3 and 4)
- Of the very rare cases with a result that matters: "Fix the 13 where Farhelm would act wrongly or leave you stuck,
  leave the rest". (PRs 5 and 9)
- Messages that are not true: "Fix them all", each with the smallest correction that makes it true. (the note in PR 7)
- "Change two in the app, accept the rest": the take-back before `/clear` is accepted and written down with its reason.
  (the rule in PR 7)
- One slow thing must not block what is around it: "Fix all". (PR 8)
- PRs 1, 6, 10 and 11 were recorded without asking, because an existing rule already settles them. For those four, a fix
  over about 100 lines (code, tests and docs, without the outcome bookkeeping and the changelog fragment) blocks and
  comes back.

### By the planner

- **PR 2 gives the warnings again; it does not copy them.** A copy in the kept transcript would show twice when the load
  succeeds, because that path already gives them again.
- **PR 3 carries the set-aside transcript, not both.** The partly replayed one repeats the same messages. Warnings are
  moved below the separator, not copied, so each shows once.
- **PR 4 saves on an orderly stop.** Showing a message only once saved would delay every message for everybody, to cover
  a crash.
- **PR 4 saves only for the stop of Farhelm on that host.** Restart and Delete end the agent anyway.
- **PR 7 settles the closed-run take-back itself.** The plan that would do it, `keep-typed-messages.md`, is held. If it
  has landed when this plan runs, confirm its behavior on `main` and settle this outcome with the bookkeeping.
- **PR 7 leaves out the optional second step** (keeping the prompt under Up instead of in the editor when earlier rows
  are missing). R-A70GF accepts the hand-back, and an honest note is enough.
- **PR 8 uses the longer wait, the entry's 60 seconds.** It needs no new message between app and helm. A full snapshot
  is about 1 MiB and takes about 10 s at 110 KB/s. The stream's liveness check does not cut the wait short: the slow
  link is between helm and host, the app reaches its helm on the same machine (R-7RVP9), and the helm answers pings
  while the snapshot is still on its way to it. This was read from the code, not measured; a test pins it.
- **PR 9 still ends a host whose agent process cannot be read,** and keeps the session because the cleanup is then
  unconfirmed. A Restart leaves such a host running, but it has a session to go back to. The rules for a failed create
  say to end the host (R-FPGPW, R-3ZX8N), and Delete refuses while such a host stays (R-1P2ZG). The outcome does not
  speak of this case, so the rules stand.
- **PR 11 keeps the follower the outcome names.** The pane could instead watch the store itself with a few lines, but
  the entry says to extend the existing follower. The follower reads the pane's own map of parked sessions, so there is
  no second copy to keep in step.
- **PR 7 holds three outcomes,** since all three change the same notes and the same rule. All others keep their own PR
  because each is over about 40 lines or changes different code.

## Implementation outline

Supervisor paths are relative to `crates/farhelm-supervisor/src/`. No PR changes a wire message, a stored format or a
protocol version. A rule change the maintainer decided also gets its dated entry in the matching `HISTORY.md` under
`spec-lore/` (R-SMCM7), and new tests are added to the rule's `enforced_by`.

### PR 1: settle from the newest host state

`serve` in `direct_agent/runtime.rs` asks for `Info`, then calls `pin_child` (`hosts/terminal.rs`), which asks again.
`serve` drops the newer `Info` for a running child and keeps only the exit for a reaped one. `Core::reconcile` then
works from the old one, while the connection already counts its input as drained, so nothing asks again.

Assign the `Info` from `pin_child` to `info` in both arms and keep the existing choice of exit. Both `Info`s come before
`Read`, on the connection that already took the host over, so R-KMFRF holds. Not built: changing when the runtime polls
(`ask_info`), which is not needed once the input is right.

Tests, with a scripted host in `direct_agent/runtime/tests.rs`: the first `Info` says a message is accepted but not
written and the second says written, and no "was not delivered" warning follows; the second says stdin is closed, and
the warning comes and a waiting `/clear` ends.

### PR 2: keep warnings when a load fails

`Core::apply`, the `Rehydrate::Failed` arm, puts the set-aside transcript back and drops the replay's transcript with
its warnings. The `Rehydrate::Done` arm already gives warnings again through `replaced_warnings` and
`current_run_warnings`.

In the failed arm, take `current_run_warnings` of the replay's transcript before replacing it, and let the existing
`replaced_warnings` path emit them after the restored transcript and before the step's own events. Both transcripts are
checkpointed, so this also works when Farhelm restarts in between. Correct the comment in the `Done` arm that says a
failed replay needs none of this.

Test beside `a_checkout_notice_during_a_load_survives_the_load_failing`: a runtime rebuilt during a load warns about a
lost message, the load fails, and the snapshot has the old conversation, then that warning once. Viewers attached
throughout do not see it twice: a failed load makes them attach again (`reset_viewers`).

Uncertain: a very long replay can push an early warning out of the bounded transcript before the load fails. Leave it.

### PR 3: carry history through a restart during a load

`Core::carried_run` returns only `self.transcript`, which during a load is the partial replay.

With `set_aside` present, return its events without its current-run warnings, and return those warnings followed by
`current_run_warnings` of `self.transcript` in a new `CarriedRun` field. `restart_carry` in
`service/core/direct_agents.rs` puts them after the separator and before the undelivered-prompt warnings. Without
`set_aside`, nothing changes. Which conversation is resumed, and every refusal, stays as it is (R-BQ832, R-BPTZ2).

Tests: `carried_run` on a core after the load began (the setup of `a_load_cut_short_keeps_the_carried_transcript`)
returns the whole old conversation and the warning once; `restart_carry` keeps the order conversation, separator, run
warnings, prompt warnings. A set-aside transcript of warnings alone gives them once and no separator. An earlier
separator at the end of the set-aside transcript stands directly above the new one; that is expected.

### PR 4: save input when Farhelm on the host stops

`serve` returns `Ended::Closed` at the top of its loop, before `flush`, so input accepted since the last checkpoint is
lost although viewers saw it. `Supervisor::close_direct_agents` closes each runtime at the end of the orderly stop and
waits for it up to a deadline.

Let `close_direct_agents` call the existing `DirectAgentHandle::close_for_stop` instead of `close`, and let `serve` read
its `stop_closed` flag where it sees the close. When the flag is set and `Core::wants_checkpoint_now` says yes, publish
one checkpoint with the existing `publish_checkpoint`, which waits for the host to accept it, and return. Every accepted
input, removal and finished `/clear` sets that request (`urgent`), and mere output does not. The save starts no message
to the agent. The existing deadline bounds it. A message without a position yet is valid in a checkpoint and restores as
one still to send, so the next runtime sends it (R-650Q4). The flag's other reader, the wait that hands terminals over
(R-PZH2F), is finished by then. Correct the "Orderly stop" module docs in `service/core/direct_agents.rs`, which say
that nothing needs saving first, and the docs of `close_for_stop` and its flag.

Not built: a third kind of close, a save while reconnecting or catching up, and any extra wait. What a crash, a kill, a
lost connection or a host that does not answer in time still loses goes into the rule.

Tests: hold back checkpoints, send a prompt, stop in order, and the next runtime holds and sends it once; a host that
never answers does not extend the stop. In `crates/farhelm/tests/e2e/direct_agents.rs`,
`queued_prompts_outlive_their_viewer_and_a_supervisor_restart` works around the gap by waiting for a saved retraction;
its comment about readiness needs a look.

### PR 5: warn after a reopened run

`serve` calls `warn_about_lost_input` only when it still holds the old core. A runtime reopened after a failed Delete or
Restart starts without one, and `KnownRun` hands over only the queued prompts.

Build one small value from a core: its queued prompts, the kinds of its unrecorded user messages, and whether a removal
is unsaved. It replaces `SharedState::dropped_queue` and `KnownRun::queued`. `warn_about_lost_input` takes it instead of
the old core, and `serve` passes the live core's or, with no core, the handed-over one. A fresh runtime has an empty one
and warns about nothing. After the first adoption a core exists, so the handed-over value is used once. A runtime
reopened again before it adopts passes it on. The warnings keep their words.

Not built: naming unrecorded messages at a Restart whose host never came back.

Tests in `service/core/tests/direct_agents.rs`: with checkpoints held back, a failed Delete and a failed Restart each
warn once per unsaved prompt, message and removal at adoption.
`a_restart_after_a_failed_delete_ended_the_host_keeps_what_the_user_last_did` keeps passing.

### PR 6: name the prompts held at the close

`restart_direct_session` builds the carry when it decides and again from the closed run, and uses the first one whole
when the second is refused. The first holds the older queue.

Keep the `CarriedRun` read at the decision. After the close, read the run once more. When `restart_carry` refuses that
later run, call the same function again with the decision's run holding the closed run's `queued`. It was accepted for
this conversation before, so it is again. The function itself does not change.

Test: a second conversation opens while Restart settles, its first prompt asks for permission and its second is queued.
Restart carries the first conversation's transcript and names the second prompt. Neighbors:
`a_restart_refuses_when_a_clear_finishing_while_it_settles_sets_the_agent_working` and
`a_restart_names_each_prompt_its_run_still_held`.

### PR 7: notes that say what is known

All in `crates/gui/farhelm-gui/src/direct_agent/view.rs`.

- Cut-off take-back on a closed run: `settle_stale` names it in a note of its own. Send it through the closed-run branch
  that already hands back one that surely never went, so that `drop_unsendable` names or counts it. Its text still goes
  to the prompt history (`cleared`), as today. When another prompt already waits to go back to the editor, `hand_back`
  would add the take-back to that prompt's `more`, which `drop_unsendable` discards. Count it with the prompts in
  `in_flight` in that case. Correct the docs of `settle_stale`, `drop_unsendable`, `Unsent::Dropped` and
  `Closed::unsent`.
- Wording: change `UNSENT_TEXT` to "Connection dropped before this prompt was confirmed. It's back in the editor." In
  `bind_run`, set `waiting` only when the waiting prompt was not cut off, so that a cut-off one gets the existing
  `REPLACED_UNCONFIRMED_TEXT`; write no third Restart text, and correct the docs that say an earlier snapshot proves
  that a prompt never arrived. `ENDED_UNSENT_TEXT` and `CLOSED_UNSENT_TEXT` get an unconfirmed form for a single prompt
  cut off by a reattach. The forms for several prompts say "lost", which is true either way, and stay. A refused prompt
  keeps today's words. Suggested: "The agent ended before confirming this prompt: " and "The agent cannot take prompts,
  and this one was never confirmed: ". The final words go through `.agents/user-facing-text-review.md`.
- Take-back before `/clear`: rule text only.

Tests in `direct_agent/tests.rs`: extend `a_cut_off_retraction_that_may_have_gone_is_named_not_put_back` with a closed
snapshot that omits earlier rows, alone, with files, with another prompt on its way, with an earlier note up, and with
another prompt waiting undrawn in a parked view. For each note, one case that was cut off and one that surely never
went.

### PR 8: long conversations over slow connections

`serve` in `crates/farhelm-helm-client/src/terminal.rs` gives up when no message was decoded within
`ChannelConfig::replay_idle` (5 s). A direct agent's first message is its whole snapshot, so a slow link never delivers
it, and each attempt starts over.

Add a field to `ChannelConfig` (`channel.rs`) for the wait for a direct agent's first message, 60 s by default, and let
the private `Codec` trait choose between it and `replay_idle`. Terminals keep 5 s. After the first message both use
`replay_idle`. Correct the module docs: "The catch-up's idle bound", including "a slow replay that keeps arriving is
never cut off", and "Two codecs, one state machine", which says that the bound holds for both streams word for word and
that they differ in only one capability. Correct the docs of `replay_ended` in the desktop app's `direct_agent/view.rs`
too, which say that a quiet catch-up goes live once its snapshot comes. Cite R-FCWQN on the new field.

Cost: an attach that the host accepts and then sends nothing for is retried after 60 s instead of 5 s, and one the host
never answers after about 35 s, when the liveness check gives up. Reconnect now does nothing meanwhile, as it does today
while an attempt is under way. Not built: progress reports from the helm, and a change to the liveness check.

Tests in `terminal/tests/direct_agent.rs`: a snapshot that comes after several `replay_idle` periods attaches; so does
one held back for longer than the liveness check allows while pings are answered; no message at all still ends the
attempt, at the longer bound, and climbs the ladder. The terminal tests in `terminal/tests/catch_up.rs` stay unchanged.

### PR 9: pin the agent when a launch fails

`start_direct_create` in `service/core/direct_agents.rs` ends a host it cannot adopt with `end_agent_host`, which leaves
no root for the sweep. A failed Restart uses `end_agent_host_rooted`, which pins the child first.

Use `end_agent_host_rooted`. When it fails without a root, end the host with `end_agent_host` as today, and treat the
child as one that could not be read. Carry the child in `FailedStart::Terminal` in `service/core.rs` as the result
`sweep_failed_create` already takes (a root, none, or why it could not be read; none for a terminal agent). Then:

- With no host left, pass it to `sweep_failed_create`, and its root to `retain_unconfirmed_create` when the sweep is not
  confirmed. An unread child counts as unconfirmed there, so the session is kept (R-TMNM3, R-A2RY0).
- When the host's end, or the end of its start, is not confirmed, pass the root to `publish_retained_launch` too, which
  stores it as the entry's `leftover_child` instead of none. Delete already sweeps from that.

Correct the comment "No runtime ever adopted this host, so there is no child to root the sweep at" and the docs of the
three functions. The rollback of a host that was adopted does not change.

Only macOS and launches without a scope are exposed. Not built: the same for terminal agents, which
`failed-terminal-restart-sweeps-without-root.md` and its plan cover as far as they were decided.

Tests in `service/core/tests/failed_creates.rs`: an agent that hides its marker is ended after a create whose host was
started but not adopted; with the sweep failing, and with the fence of the start failing after the host ended, the kept
session's Delete ends it; a host whose child cannot be pinned (`StandInAgentHost::unpinnable`) is ended and the session
kept. `a_rollback_ends_an_agent_host_whose_child_it_cannot_read` keeps passing.

### PR 10: the Podman notification

`sweep_before_direct_restart` in `service/core/direct_agents.rs` discards the report of `reap_process_tree`. The
terminal Restart in `service/core.rs` passes it to `notify_podman_cleanup` before it propagates an error.

Do the same here, before the error is propagated, so that a refused sweep is reported too (R-WJ1HG, R-RZNNN). Not built:
the same for the sweep of a relaunch that failed.

Test: a direct-agent case beside `failed_podman_stop_warns_on_restart_and_in_the_delete_reply` in
`crates/farhelm/tests/e2e/scoped_podman.rs`.

### PR 11: prune conversation views kept in the background

`SessionPane::prune_parked` in `crates/gui/farhelm-gui/src/session_pane.rs` runs only when something else redraws the
pane. `card::Follow` in `session_pane/card.rs` watches the store for the open session only.

Put the question "is this parked session over" into one function that `park`, `prune_parked` and `Follow::check` use:
retired, proven gone by a complete listing (`session::listing_proves_gone`, R-269TH), or in its recovery card
(`card::shows`). `Follow` gets a weak handle to the pane and reads its map of parked sessions in `check`, which notifies
when one is over; the pane then prunes in `sync` as today. Confirm that `check` never runs while the pane itself is
being updated. No second observer, and no copy of the parked keys.

Tests in `terminal/set/tests.rs`: `a_parked_surface_goes_when_its_session_does` and
`a_parked_surface_goes_when_its_session_shows_the_recovery_card` push an unrelated update first; a new case leaves a
session that already shows its recovery card, and nothing is parked. A list filter that hides a parked session leaves
its view parked.

## PR stack

| #  | Bookmark                        | Findings                                                                                                                                                   | Size | Rule files edited                                                                                                                                                                            |
| -- | ------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- | ---- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1  | `01-settle-from-newest-state`   | `trailing-adoption-discards-pin-child-info.md`                                                                                                             | 60   | none                                                                                                                                                                                         |
| 2  | `02-failed-load-keeps-warnings` | `trailing-rehydrate-failed-discards-recovery-warnings.md`                                                                                                  | 40   | `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`                                                                                                                                     |
| 3  | `03-restart-during-load`        | `restart-during-load-drops-set-aside-history.md`                                                                                                           | 80   | `CONTRACT.md` and `INTERNALS.md` in `crates/farhelm-supervisor/src/direct_agent/`, `CONTRACT/sessions-restart.md`                                                                            |
| 4  | `04-save-input-on-stop`         | `echoed-prompt-lost-at-supervisor-stop.md`                                                                                                                 | 100  | `CONTRACT.md` and `INTERNALS.md` in `crates/farhelm-supervisor/src/direct_agent/`, `CONTRACT/direct-agents.md`                                                                               |
| 5  | `05-reopened-run-warns`         | `trailing-reopened-runtime-lost-prompt-unwarned.md`                                                                                                        | 130  | `CONTRACT.md` and `INTERNALS.md` in `crates/farhelm-supervisor/src/direct_agent/`                                                                                                            |
| 6  | `06-name-prompts-held-at-close` | `trailing-restart-fallback-stale-queued-warnings.md`                                                                                                       | 55   | `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`                                                                                                                                    |
| 7  | `07-unconfirmed-notes`          | `trailing-closed-run-cutoff-retraction-maybe-sent.md`, `trailing-cutoff-prompt-note-claims-not-received.md`, `trailing-retracting-missing-before-clear.md` | 90   | `CONTRACT.md` and `INTERNALS.md` in `crates/gui/farhelm-gui/src/direct_agent/`, `CONTRACT/direct-agents.md`                                                                                  |
| 8  | `08-long-snapshot-slow-link`    | `slow-link-never-opens-long-direct-transcript.md`                                                                                                          | 60   | `crates/farhelm-helm-client/CONTRACT.md`, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`                                                                                              |
| 9  | `09-failed-create-pins-agent`   | `failed-direct-create-skips-pinning-agent.md`                                                                                                              | 60   | `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`                                                                                                                                   |
| 10 | `10-restart-podman-notice`      | `direct-agent-restart-drops-podman-warning.md`                                                                                                             | 60   | `crates/farhelm-supervisor/src/service/status/INTERNALS.md` and `CONTRACT/process-cleanup.md` (`enforced_by` only), `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (manifest only) |
| 11 | `11-prune-parked-views`         | `trailing-parked-direct-agent-stops-pruning.md`                                                                                                            | 60   | `crates/gui/farhelm-gui/src/session_pane/INTERNALS.md`                                                                                                                                       |

The PRs do not need each other's code. PR 6 comes after PR 3 because the warnings PR 3 adds to a carried run then
survive PR 6's fallback too.

## Dependencies

- `failed-restart-keeps-conversation.md`: it changes what a Restart carries, reads `Core::carried_run` from an old agent
  host, and changes how a `KnownRun` is handed to a reopened runtime. PRs 3, 5 and 6 change the same behavior and
  interfaces.

Not waited for:

- `keep-typed-messages.md` is held and has no date. It rebuilds the same notes and the same hand-over (PRs 5 to 7 here)
  and quotes rule text this plan changes, so it should follow this plan and be revised against it.
- `chat-answers-match-the-screen.md` edits neighboring text in the same notes and in R-A70GF, but not what this plan
  changes.
- `parked-session-waits-out-reconnect.md` and `restart-adopts-different-conversation-silently.md`, in two sibling plans,
  touch the same files but other behavior.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/direct-history-survives-restart`: after claiming the plan, find its directory with
`cargo xtask records path plan/direct-history-survives-restart`, then invoke the `agent-resumeable` skill with that
file's absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/direct-history-survives-restart/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-direct-history-survives-restart-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-KMFRF: adoption asks `Info`, pins the child, then reads from the checkpoint.
- R-650Q4: nothing goes to the agent before a checkpoint holds it, and each lost message gets one warning.
- R-ACCKR: prompts a run held are named, and warnings return after a load's replay.
- R-BWGME: a cleared conversation or a discard shows only once saved.
- R-A6JEC: a carried transcript stays when a load fails.
- R-BQ832, R-BPTZ2: Restart never shows one conversation's transcript above another.
- R-TK73X: the old transcript stands above the separator, unfinished calls cancelled.
- R-KTME5: a run whose host is gone carries no transcript.
- R-PS4ZX, R-AE47K: checkpoints stay within their bounds, and every format stays readable.
- R-ZE9PQ, R-6A50T: an attach is one snapshot, then live events.
- R-HCKBW, R-PXT0D: input is taken in order and never resent.
- R-1PMHJ, R-K6QFQ: one owner and one connection per agent host.
- R-PZH2F: the orderly stop's hand-over of terminals keeps its bound.
- R-KQHJK, R-VWAAM: sweeps start from the pinned child.
- R-TMNM3, R-A2RY0: an unconfirmed cleanup is said, and a create keeps its session.
- R-WJ1HG, R-RZNNN: an unconfirmed Podman stop notifies at a Restart.
- R-CZFGC, R-S4T8H, R-DYVZK: what a parked view is for, no attach behind the recovery card, and the notice for a cut-off
  upload.
- R-FCWQN, R-GTBE3: the reconnect ladder, and one stream per surface.
- R-1ARWD, R-X59H1, R-FA3JX, R-2N1JJ: how slow a viewer may be, and no extra machinery for slow hosts.
- R-0GZCQ: failures are shown.
- R-XJFA6: single failures are covered, not exactly timed crashes.
- R-7NVTN: no new start-up sweep.
- R-48XTJ: no branch on a particular agent in shared code.
- R-K32D7, R-HADPJ, R-20EX4: nothing is read from a core still catching up, an unreadable checkpoint is left alone, and
  checkout notices survive a failed load.
- R-7ZG3F, R-00SKY, R-P9XSW, R-2EFTN: the agent host's messages are used as they are, and a save counts once accepted.
- R-01600, R-JDFW5, R-WV8T7, R-EM0JJ, R-5519D, R-7J8AC, R-W79B6: what a stop or an update may take and lose.
- R-FPGPW, R-3ZX8N, R-1P2ZG: a failed create ends a host that may remain, also with an unreadable child, and leaves no
  session that cannot be deleted.
- R-SQ25T, R-DS43B, R-N0C8H, R-158VX: when a failed launch is settled, and how it is kept.
- R-SB991, R-RZ3CE, R-MMTRR, R-MP3CE: a sweep without a scope starts from the pinned child, with no larger machinery.
- R-WTDKM, R-1E79V, R-0NRH2, R-XWYAY: Podman is asked first, and how its notification is given.
- R-269TH, R-G9MQX, R-WHJ9X: only a complete list proves a parked session gone, and a parked view waits behind the
  unavailable card.
- R-6TMK4, R-GRV1B, R-MSPRF, R-NVPBC, R-F6GJV, R-QX3VH, R-13JEK, R-MGAHC: faults, the ladder and what the reconnect card
  is told.
- R-48MNQ, R-58N4A, R-RSRBF: a dropped stream shows the reconnecting card, retries by itself and replays the transcript.
- R-QHC43, R-RRTQ6, R-VVYHG, R-0HQSX: `/clear` is never retried on a guess, and turns and transcripts outlive the
  supervisor.
- R-TVR0D, R-67S0N, R-1S9PD: quoted prompts stay escaped, and a closed surface offers no files to attach again.
- R-75ND8, R-2AHS7, R-MG4R6, R-5CAC5, R-FTVTY: Restart keeps the conversation and its consent rules.
- R-4DGJ9: a changed decision is reconciled everywhere it is stated.
- R-QNCX4: input and a named cleared conversation are checkpointed at once, in order.
- R-YDY4Q: a restarted agent's runtime is published only before an orderly stop gathers the host terminals.
- R-E956A, R-J75PP, R-BB0YW: a direct agent's transcript is copied before the stop, its viewers reattach to the new run,
  and consent is checked again right before the stop.
- R-9A5TQ, R-RZQAY: what a Restart records and unwinds when it fails.
- R-3XDE5, R-ZHVGQ, R-KZ016, R-8Y3CF: when Restart is offered and when it asks, and what stays after a failed one.
- R-7RVP9, R-4DZA6, R-G31KT, R-7KWMV, R-1RGP7, R-HXE7S: the app reaches its helm on the same machine, and the helm
  passes on each message whole and in order, within its size, pause and stall limits.
- R-QEZRK: a prompt's ID is unique, and nothing looks for repeats.
- R-F20D9: how the transcript shows by default.
- R-QKWRB: what ends an agent host.
- R-X1JQC: closing the app or the helm takes nothing from a session.
- R-M2CHK, R-T6ZVQ: a process Farhelm cannot identify fails nothing, and a failed create keeps its session and checkout.
- R-ZA9CQ: a deletion that a filter hides may go unnoticed.
- R-DCCV6, R-NVVVC: no extra machinery for broken disks, and cleanup belongs on the quit path.
- R-4TBST, R-E9QT5: a sweep starts only at a child whose pinned identity still holds.

### Must change

All follow from the outcomes. None needs the maintainer: none is about security or approvals, and none weakens a promise
beyond what the outcome accepts. Wording may be adapted to what `failed-restart-keeps-conversation.md` leaves.

- **R-650Q4**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 2. Current: "and a `session/load` replay
  that takes the transcript's place gives them again after it, as it does every warning the run gave before the replay
  began (R-ACCKR)." Add: "A load that fails gives the warnings made during its replay again, after the carried
  transcript it puts back."
- **R-A6JEC**, same file, PR 3. Current: "A carried transcript stays, a failed load's included, and so does one whose
  load never finishes because the agent ends or its output is lost." Proposed end: "because the agent ends, its output
  is lost or a Restart interrupts it. That Restart carries it on, followed by the interrupted run's warnings
  (`CONTRACT/sessions-restart.md`, R-TK73X)."
- **R-TK73X**, `CONTRACT/sessions-restart.md`, PR 3. Current: "so nothing shows twice." Add after it: "A Restart that
  interrupts such a replay carries the transcript the replay was replacing, not the partial replay, and then shows the
  interrupted run's own warnings, below the new separator when there is a transcript to separate."
- **R-BQ832**, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, PR 3. Current: "the transcript carried is the
  run's as the close left it while that run is still in the conversation decided on". Proposed: "the transcript carried
  is the run's as the close left it (during a `session/load` replay, the one the replay set aside, `CONTRACT.md`,
  R-A6JEC) while that run is still in the conversation decided on".
- **R-4TAK1**, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, PR 4. Current summary: "leaves agent hosts
  running, and takes no final checkpoint." Proposed: "leaves agent hosts running, and first asks each connected host,
  within the stop's deadline, to save input, a removal or a finished `/clear` no checkpoint holds yet (gaps in detail)."
  Current detail: "An input change missing from that checkpoint, including a queue discard or a retraction, can be lost;
  viewers were never shown such a removal (`CONTRACT.md`, R-650Q4)." Proposed: "So the stop asks each connected host for
  one last checkpoint when input, a removal or a finished `/clear` is not in one yet, waits for its answer within the
  stop's deadline, and starts no message to the agent for it. Accepted gap: after a crash or a kill, while a runtime is
  reconnecting or still catching up with its host, or when the host does not answer in time, input since the last
  checkpoint can be lost, although viewers may have seen a message or a queued prompt. Nothing warns about it, since the
  next supervisor cannot tell what was lost. Viewers were never shown an unsaved removal (`CONTRACT.md`, R-650Q4)."
- **R-AE47K**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 4. Current: "Even an orderly stop takes no
  final checkpoint (R-4TAK1), so observations since the last checkpoint can disappear on adoption." Proposed: "An
  orderly stop saves once more only when input, a removal or a finished `/clear` is not in a checkpoint yet (R-4TAK1),
  so observations since the last checkpoint can still disappear on adoption."
- **R-ATSYP**, `CONTRACT/direct-agents.md`, PR 4. Current: "Since the queue lives on the host, it outlives the desktop
  app, disconnects and supervisor restarts, and every viewer of the session sees the same one." Add: "A prompt sent just
  before Farhelm on the host crashes or is killed can be lost without a warning, and so can one sent just before it
  stops while the agent's host process is out of reach or does not answer in time
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-4TAK1)."
- **R-650Q4**, PR 5. Current: "A runtime replaced after a lost connection is rebuilt from the stored checkpoint".
  Proposed: "A runtime replaced after a lost connection, or reopened after a Delete or Restart that failed, is rebuilt
  from the stored checkpoint". Current end of the summary: "uncheckpointed loss after reconnect, and uncheckpointed
  live-core discards or retractions (detail)." Proposed: "and, after a reconnect or in a runtime reopened after a failed
  Delete or Restart, uncheckpointed loss, discards or retractions (detail)."
- **R-05KGH**, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, PR 5. Current: "What a later read still needs
  is kept: the queued prompts, the last accepted model and effort". Proposed: "What a later read still needs is kept:
  the queued prompts, which input and queue removals no checkpoint held, the last accepted model and effort".
- **R-BQ832**, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, PR 6. After the exception for a clear whose
  conversation went with its host, that is after "a warning for each prompt it still held (`CONTRACT.md`, R-ACCKR).",
  add: "When a run was closed, the warnings for undelivered prompts name what it held at the close, also when the
  transcript is the one read at the decision."
- **R-A70GF**, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 7:
  - Current summary: "(a cut-off retraction only if it never went)". Proposed: "(a cut-off retraction only if the
    snapshot shows the whole conversation without it, gap at `/clear` in detail)".
  - Current: "the rest are unsent, and the surface puts". Proposed: "the rest are unconfirmed (R-6A50T), and the surface
    puts".
  - Current: "Any other is named, or, when the run is closed, named as dropped." Proposed: "Any other is named as
    unconfirmed, or, when the run is closed, dropped with the prompts on their way and named or counted in their note;
    its text still goes to the prompt history."
  - Current: "so its cut-off take-back is always named, or named as dropped on a closed run, even if the queue still
    lists it." Proposed: "so its cut-off take-back is always named, or on a closed run named or counted as dropped, even
    if the queue still lists it."
  - Current: "A `/clear` from another viewer during the reconnect starts a conversation whose transcript cannot show a
    prompt sent before it, so such a retraction then comes back into the editor under the unconfirmed note though it
    went: an accepted gap." Proposed: "A `/clear`, the user's own just after the take-back or another viewer's during
    the reconnect, starts a conversation whose transcript cannot show a prompt sent before it, so such a retraction then
    comes back into the editor under the unconfirmed note even if it went: an accepted gap. Usually the take-back
    succeeded and only its confirmation was lost, the app cannot tell the cases apart, and the note is true in both."
  - Current: "One already handed back that is not in the editor yet is named first instead, as not sent, and the others
    are counted." Proposed: "One already handed back that is not in the editor yet is named first instead, as
    unconfirmed if a reattach cut it off and otherwise as not sent, and the others are counted."
  - Replace the sentences from "The note names that one" to "this note leaves them out." with: "The note names that one,
    or else the first on its way, and calls a prompt a reattach cut off unconfirmed, not unsent. When others on their
    way are dropped too, it counts them before the quote and says that all were lost. A cut-off take-back that may have
    gone to the agent is named or counted with them, even when another prompt waits to go back to the editor. Their text
    goes neither to the editor nor to the prompt history, except that take-back's, which goes to the prompt history.
    Other prompts already back in the editor or the prompt history stay there, and this note leaves them out."
  - Current: "reads as unsent and is handed back like any other cut-off prompt, or, on a closed run, dropped and named
    as unsent or counted as lost." Proposed: "is handed back as unconfirmed like any other cut-off prompt, or, on a
    closed run, dropped and named as unconfirmed or counted as lost."
- **R-DBDAA**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 7. Current: "a closed run names it as dropped.
  A `/clear` from another viewer during the gap starts a conversation". Proposed: "a closed run drops it with the
  prompts on their way, named or counted. A `/clear`, the user's own just after the take-back or another viewer's during
  the gap, starts a conversation".
- **R-ATSYP**, `CONTRACT/direct-agents.md`, PR 7. Current: "the app names it as uncertain without putting it back in the
  editor." Add: "A take-back cut off just before the command is the exception: the prompt comes back into the editor as
  unconfirmed (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, R-A70GF)."
- **R-FCWQN**, `crates/farhelm-helm-client/CONTRACT.md`, PR 8. In the summary, add before "(exceptions in detail)": ";
  an attach whose first message does not come in time is a failed attempt". In the detail, add after "an attachment
  starts the ladder over.": "An attach that brings no stream message within 5 s, or within 60 s for a directly
  integrated agent, whose first message is its whole snapshot, never became an attachment: it is a failed attempt and
  climbs the ladder. A pong or an unknown control message does not count." Add `"R-RSRBF"` to the module's
  `implements_rules`: its wait decides whether a reconnect can replay the transcript.
- **R-GTBE3**, same file, PR 8. Current: "parameterized only by the codec that decodes, encodes and names the stream in
  the attach". Add: "and says how long its first message may take (R-FCWQN)".
- **R-48NJ4**, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 8. Add to the summary: "An attach whose
  snapshot has not come within 60 s is a failed attempt, not a fault, and the stream reconnects." Current end of the
  detail: "A quiet catch-up ended by the stream's idle bound before its snapshot is not a fault: the attachment goes
  live when the snapshot comes." That cannot happen, since the stream drops an attempt without a first message.
  Proposed: "A snapshot that does not come is not a fault. The stream waits up to 60 s for an attach's first message,
  longer than a terminal's 5 s, because that message is the whole snapshot: up to about 1 MiB, which takes about 10 s at
  the 110 KB/s R-1ARWD gives for a slow ssh link. With none by then the attempt failed, and the stream reconnects
  (`crates/farhelm-helm-client/CONTRACT.md`, R-FCWQN). Once the snapshot has come, a catch-up that goes quiet before its
  end marker is not a fault either: the surface goes live on what arrived."
- **R-KQHJK**, `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, PR 9. Current: "A host start that itself
  failed (R-FPGPW), a terminal host that reported ready but could not be adopted included, never pinned a child, so that
  rollback has no root and goes by the scope and the markers. A failed session it keeps because that sweep was not
  confirmed keeps the pinned child as the root of its later Stop, Restart or Delete while this supervisor runs."
  Proposed: "A host start that itself failed (R-FPGPW) gives no root when no host is left, and neither does a terminal
  host that may be left, whether it never reported ready or reported ready but could not be adopted: those rollbacks go
  by the scope and the markers. An agent host that may be left is read first, and its running child is pinned over the
  connection the host is then ended over, as a failed Restart's new host is. One whose child cannot be read is ended all
  the same and leaves the cleanup unconfirmed (R-TMNM3). A session kept because the sweep, or the end of that host or of
  its start, was not confirmed keeps the pinned child as the root of its later Stop, Restart or Delete while this
  supervisor runs." Current next sentence: "A later supervisor never read that host, so only markers reach the tree then
  (R-VWAAM)." Proposed: "A later supervisor never read that host: once it has ended, only markers reach the tree
  (R-VWAAM), while a recorded agent host that still runs is pinned as above."
- **R-WJ1HG** (`CONTRACT/process-cleanup.md`) and **R-RZNNN**
  (`crates/farhelm-supervisor/src/service/status/INTERNALS.md`), PR 10: add the new direct-agent test to `enforced_by`.
  No text changes. Add `"R-1E79V"` and `"R-0NRH2"` to `implements_rules` in the manifest of
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, which owns the file that now sends the notification.
- **R-75PZX**, `crates/gui/farhelm-gui/src/session_pane/INTERNALS.md`, PR 11. Current: "The recovery card drops it,
  parked or not, since nothing attaches behind that card (R-S4T8H)." Add: "The pane follows the store for its parked
  sessions too, so a parked set goes as soon as the store shows its session gone, retired or behind that card
  (R-CZFGC)." Current summary: "the recovery card drops a parked set." Proposed: "it follows the store for its parked
  sessions too, and drops a parked set as soon as the store shows its session gone, retired or in its recovery card."
  Add the new parking test to `enforced_by` of R-75PZX and R-CZFGC. These lines count toward the size gate.

History entries: `spec-lore/HISTORY.md` for R-TK73X and R-ATSYP; under `spec-lore/crates/`, the
`farhelm-supervisor/src/direct_agent`, `farhelm-supervisor/src/hosts`, `gui/farhelm-gui/src/direct_agent` and
`farhelm-helm-client` histories for the rules of those modules. The R-ATSYP entry says that it narrows, by the named
gap, the promise approved on 2026-12-13 that the queue survives supervisor restarts. The entry for R-A70GF and R-DBDAA
says that it changes the closed-run note of 2026-12-23 and widens the `/clear` gap of 2026-12-14.

### Concerns

Concern triggers:

- R-3BX7G (supervisor wire): no. No message, framing or hello changes. PR 8 changes only how long the app waits.
- R-6D400 (terminal and agent host wire): yes, for replay and checkpoints. PRs 1, 4 and 9 use the existing requests of
  `crates/agent-host/CONTRACT.md` unchanged. PR 4 adds one checkpoint at the stop, in today's format.
- R-RDJKN (release site and web): no. Nothing is fetched or served differently.
- R-ZM4W8 (persisted state): yes. PR 4 makes input survive an orderly stop that is lost today. No schema, format, layout
  or meaning changes, and an older or newer build reads the checkpoint as before (R-AE47K).
- R-QMPWJ (running sessions): yes, inspected. Agents started by an older Farhelm go through PRs 1, 2 and 5 at adoption.
  They need no new data: a checkpoint without a set-aside transcript behaves as today.
- R-C5698 (installer and updater layout): no. PR 4 runs within the stop deadline an update already allows.

Path-independent checklist:

- Older or newer component sees a change: no. No message, version, row, format or default that is stored or sent
  changes.
- What survives a restart, or what a running session needs after an update: yes. PR 4 as above; PRs 2, 3, 5 and 6 keep
  warnings and history that are lost today. The trigger R-ZM4W8 covers it.
- Installer, updater, Mac bundle or release site: no.
- CLI surface agents are taught, or what an agent sees in its terminal: no.
- Outbound connection, credential, trust decision or destructive action: yes, one destructive action. PR 9 ends more of
  a failed launch's own processes, from a pinned and re-checked root (R-KQHJK).
- Per-harness or per-provider branch outside the named places: no. PR 8 chooses by stream kind, not by agent.

## Release note

No release note needed.
