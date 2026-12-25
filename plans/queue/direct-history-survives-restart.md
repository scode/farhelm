# The Farhelm interface keeps its conversation through restarts and lost connections

A Restart, an update or a lost connection at a bad moment does not cost an agent in the Farhelm interface its
conversation or bring a false warning, a long conversation opens over a slow connection, and what a failed launch, a
Restart or a deleted session leaves behind is cleaned up or named.

## Goal

- After a reconnect, a message the agent did read is not reported as undelivered, and a `/clear` whose message was lost
  ends instead of waiting (`trailing-adoption-discards-pin-child-info.md`).
- A Restart pressed while the agent is still reloading its conversation keeps the whole earlier conversation, with the
  interrupted run's warnings below the separator, each once (`restart-during-load-drops-set-aside-history.md`).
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
- `restart-during-load-drops-set-aside-history.md`: `fix code`. While a set-aside transcript exists, carry that one into
  the new run and put the current run's warnings after the new separator. PR 2.
- `slow-link-never-opens-long-direct-transcript.md`: `fix spec+code`. Give the first message of a Farhelm-interface
  agent a much longer wait, sized for its largest snapshot at the slowest speed served (the entry says "perhaps 60 s"),
  or have the helm report progress. The rule states the behavior. PR 3.
- `failed-direct-create-skips-pinning-agent.md`: `fix code`. On a failed create, read and pin the agent's process before
  ending its host, then sweep from it, as Restart does. PR 4.
- `direct-agent-restart-drops-podman-warning.md`: `fix code`. Return the cleanup report from the direct agent's restart
  sweep and send the same notification before the new launch is claimed, with a direct-agent test. Size gate: over about
  100 lines blocks. PR 5.
- `trailing-parked-direct-agent-stops-pruning.md`: `fix code`. The existing follower also tracks whether a parked
  session is gone, retired or in its recovery card, so that a change prunes it; the recovery card is also checked when
  parking; the two existing tests push an unrelated update first. Size gate: over about 100 lines blocks. PR 6.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer, all on 2026-12-24

- Losses are closed: "Close them all". (PR 2)
- Of the very rare cases with a result that matters: "Fix the 13 where Farhelm would act wrongly or leave you stuck,
  leave the rest". (PR 4)
- One slow thing must not block what is around it: "Fix all". (PR 3)
- PRs 1, 5 and 6 were recorded without asking, because an existing rule already settles them. For those three, a fix
  over about 100 lines (code, tests and docs, without the outcome bookkeeping and the changelog fragment) blocks and
  comes back.
- The redesign of the chat view's messages goes ahead. Seven outcomes that were part of this plan went to its
  `keep-typed-messages.md` with it: what becomes of a sent, waiting or taken-back message, and the warnings and notes
  about it. PR 1 only corrects the input that this settling works from. Do not fix anything else of it here.

### By the planner

- **PR 2 carries the set-aside transcript, not both.** The partly replayed one repeats the same messages. Warnings are
  moved below the separator, not copied, so each shows once.
- **PR 3 uses the longer wait, the entry's 60 seconds.** It needs no new message between app and helm. A full snapshot
  is about 1 MiB and takes about 10 s at 110 KB/s. The stream's liveness check does not cut the wait short: the slow
  link is between helm and host, the app reaches its helm on the same machine (R-7RVP9), and the helm answers pings
  while the snapshot is still on its way to it. This was read from the code, not measured; a test pins it.
- **PR 4 still ends a host whose agent process cannot be read,** and keeps the session because the cleanup is then
  unconfirmed. A Restart leaves such a host running, but it has a session to go back to. The rules for a failed create
  say to end the host (R-FPGPW, R-3ZX8N), and Delete refuses while such a host stays (R-1P2ZG). The outcome does not
  speak of this case, so the rules stand.
- **PR 6 keeps the follower the outcome names.** The pane could instead watch the store itself with a few lines, but the
  entry says to extend the existing follower. The follower reads the pane's own map of parked sessions, so there is no
  second copy to keep in step.
- **Each outcome has its own PR,** because each is over about 40 lines or changes different code.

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

### PR 2: carry history through a restart during a load

`Core::carried_run` returns only `self.transcript`, which during a load is the partial replay.

With `set_aside` present, return its events without its current-run warnings, and return those warnings followed by
`current_run_warnings` of `self.transcript` in a new `CarriedRun` field (both transcripts have the function in
`direct_agent/transcript.rs`). `restart_carry` in `service/core/direct_agents.rs` puts them after the separator and
before the undelivered-prompt warnings. Without `set_aside`, nothing changes. Which conversation is resumed, and every
refusal, stays as it is (R-BQ832, R-BPTZ2).

Tests: `carried_run` on a core after the load began (the setup of `a_load_cut_short_keeps_the_carried_transcript`)
returns the whole old conversation and the warning once; `restart_carry` keeps the order conversation, separator, run
warnings, prompt warnings. A set-aside transcript of warnings alone gives them once and no separator. An earlier
separator at the end of the set-aside transcript stands directly above the new one; that is expected. An empty set-aside
transcript (the load began with nothing carried) carries no history, as after a failed load. Add the interrupted run's
warnings to the docs of `restart_carry`.

### PR 3: long conversations over slow connections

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

### PR 4: pin the agent when a launch fails

`start_direct_create` in `service/core/direct_agents.rs` ends a host it cannot adopt with `end_agent_host`, which leaves
no root for the sweep. A failed Restart uses `end_agent_host_rooted`, which pins the child first.

Use `end_agent_host_rooted`. When it fails without a root, end the host with `end_agent_host` as today, and treat the
child as one that could not be read. Carry the child in `FailedStart::Terminal` in `service/core.rs` as the result
`sweep_failed_create` already takes (a root, none, or why it could not be read; for a terminal agent what `main` passes
when this runs, today none). Then:

- With no host left, pass it to `sweep_failed_create`, and its root to `retain_unconfirmed_create` when the sweep is not
  confirmed. An unread child counts as unconfirmed there, so the session is kept (R-TMNM3, R-A2RY0).
- When the host's end, or the end of its start, is not confirmed, pass the root to `publish_retained_launch` too, which
  stores it as the entry's `leftover_child` instead of none. Delete already sweeps from that.

Correct the comment "No runtime ever adopted this host, so there is no child to root the sweep at" and the docs of the
three functions and of `RunCells::leftover_child`, which name only one way to such a child. The rollback of a host that
was adopted does not change.

Only macOS and launches without a scope are exposed. Not built: the same for terminal agents, which
`failed-terminal-restart-sweeps-without-root.md` and its plan cover as far as they were decided.

Tests in `service/core/tests/failed_creates.rs`: an agent that hides its marker is ended after a create whose host was
started but not adopted; with the sweep failing, and with the fence of the start failing after the host ended, the kept
session's Delete ends it; a host whose child cannot be pinned (`StandInAgentHost::unpinnable`) is ended and the session
kept; Stop on a session kept with an unconfirmed host stays refused.
`a_rollback_ends_an_agent_host_whose_child_it_cannot_read` keeps passing.

### PR 5: the Podman notification

`sweep_before_direct_restart` in `service/core/direct_agents.rs` discards the report of `reap_process_tree`. The
terminal Restart in `service/core.rs` passes it to `notify_podman_cleanup` before it propagates an error.

Do the same here, before the error is propagated, so that a refused sweep is reported too (R-WJ1HG, R-RZNNN). Not built:
the same for the sweep of a relaunch that failed.

Test: a direct-agent case beside `failed_podman_stop_warns_on_restart_and_in_the_delete_reply` in
`crates/farhelm/tests/e2e/scoped_podman.rs`.

### PR 6: prune conversation views kept in the background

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

| # | Bookmark                      | Findings                                          | Size | Rule files edited                                                                                                                                                                            |
| - | ----------------------------- | ------------------------------------------------- | ---- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-settle-from-newest-state` | `trailing-adoption-discards-pin-child-info.md`    | 60   | none                                                                                                                                                                                         |
| 2 | `02-restart-during-load`      | `restart-during-load-drops-set-aside-history.md`  | 80   | `CONTRACT.md` and `INTERNALS.md` in `crates/farhelm-supervisor/src/direct_agent/`, `CONTRACT/sessions-restart.md`                                                                            |
| 3 | `03-long-snapshot-slow-link`  | `slow-link-never-opens-long-direct-transcript.md` | 60   | `crates/farhelm-helm-client/CONTRACT.md`, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`                                                                                              |
| 4 | `04-failed-create-pins-agent` | `failed-direct-create-skips-pinning-agent.md`     | 60   | `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`                                                                       |
| 5 | `05-restart-podman-notice`    | `direct-agent-restart-drops-podman-warning.md`    | 60   | `crates/farhelm-supervisor/src/service/status/INTERNALS.md` and `CONTRACT/process-cleanup.md` (`enforced_by` only), `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (manifest only) |
| 6 | `06-prune-parked-views`       | `trailing-parked-direct-agent-stops-pruning.md`   | 60   | `crates/gui/farhelm-gui/src/session_pane/INTERNALS.md`                                                                                                                                       |

The PRs do not need each other's code or order.

## Dependencies

Nothing here needs another plan first. The queue index still names `failed-restart-keeps-conversation.md`, from before
this plan was shortened, because a planning PR may not change what a queued plan waits for. These plans touch the same
code or rules and can land before or after this one. Read what has landed on `main` and keep it:

- `failed-restart-keeps-conversation.md` makes a Restart read the old conversation from an earlier agent host too,
  through the same `Core::carried_run` and `restart_carry` that PR 2 changes. The fix of PR 2 sits inside those two, so
  it covers that reading in either order. If that plan is on `main` first, include its reading in PR 2's tests.
- The chat view redesign: `keep-typed-messages.md`, and the two plans around it, `stop-first-then-clear.md` and
  `slash-menu-keeps-the-pick.md`, which may not be in the queue yet. `keep-typed-messages.md` names PRs 1 and 2 as work
  of others that it keeps.
  - PR 1: that plan settles messages at the same place, from the same `Info`. The newest one is right for both.
  - PR 2: that plan replaces the prompts a Restart carries with a record and a list, and leaves the transcript as it is.
    Its warnings about messages are ordinary warnings of the run, so they move below the separator with the others.
  - PR 3: that plan sends the record and list in messages of their own between the snapshot and the end of the catch-up,
    and the app goes live only once the last of them is in. The snapshot stays the first message, so the longer wait
    works as it is, and the text for R-48NJ4 holds with it.
  - PR 6: that plan moves the prompt history out of the view, so pruning a view takes even less with it.
- `deletes-finish-or-say-why.md`, PR 5, pins the process of a terminal agent's failed create, in the same place as PR 4
  here, and edits the same sentences of R-KQHJK. If it is on `main` first, extend the text that stands, using the joint
  text under its "Dependencies" with the Stop wording given here. Never go back to a terminal host without a root.
- `tab-closes-ask-and-report.md`, PR 8, edits R-75PZX too. If it is on `main` first, use the joint text in its list of
  shared rules.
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
- R-650Q4: nothing goes to the agent before a checkpoint holds it, each message is settled against the positions the
  host reports, and each lost one gets one warning.
- R-HCKBW, R-PXT0D, R-QHC43: input is taken in order and never resent, and `/clear` is never retried on a guess.
- R-BWGME: a lost `/clear` ends in the old conversation.
- R-1PMHJ, R-K6QFQ: one owner and one connection per agent host.
- R-K32D7, R-HADPJ: nothing is read from a core still catching up, and an unreadable checkpoint is left alone.
- R-7ZG3F, R-00SKY, R-P9XSW, R-2EFTN, R-QKWRB: the agent host's messages are used as they are, and what ends a host.
- R-ACCKR: prompts a run held are named, and warnings return after a load's replay.
- R-A6JEC, R-20EX4: a carried transcript stays when a load fails, with its checkout notices.
- R-BQ832, R-BPTZ2: Restart never shows one conversation's transcript above another.
- R-TK73X: the old transcript stands above the separator, unfinished calls cancelled.
- R-KTME5: a run whose host is gone carries no transcript.
- R-PS4ZX, R-AE47K: checkpoints stay within their bounds, and every format stays readable.
- R-E956A, R-J75PP, R-BB0YW: a direct agent's transcript is copied before the stop, its viewers reattach to the new run,
  and consent is checked again right before the stop.
- R-75ND8, R-2AHS7, R-3XDE5, R-ZHVGQ, R-KZ016, R-8Y3CF: Restart keeps the conversation, when it is offered and when it
  asks, and what stays after a failed one.
- R-9A5TQ, R-RZQAY: what a Restart records and unwinds when it fails.
- R-RRTQ6, R-VVYHG: turns and transcripts outlive the supervisor.
- R-ZE9PQ, R-6A50T: an attach is one snapshot, then live events.
- R-FCWQN, R-GTBE3: the reconnect ladder, and one stream per surface.
- R-6TMK4, R-GRV1B, R-MSPRF, R-NVPBC, R-F6GJV, R-QX3VH, R-13JEK, R-MGAHC: faults, the ladder and what the reconnect card
  is told.
- R-48MNQ, R-58N4A, R-RSRBF: a dropped stream shows the reconnecting card, retries by itself and replays the transcript.
- R-1ARWD, R-X59H1, R-FA3JX, R-2N1JJ: how slow a viewer may be, and no extra machinery for slow hosts.
- R-7RVP9, R-4DZA6, R-G31KT, R-7KWMV, R-1RGP7, R-HXE7S: the app reaches its helm on the same machine, and the helm
  passes on each message whole and in order, within its size, pause and stall limits.
- R-FPGPW, R-3ZX8N, R-1P2ZG: a failed create ends a host that may remain, also with an unreadable child, and leaves no
  session that cannot be deleted.
- R-Y0HXW, R-2ABHP: Stop is refused on an unconfirmed launch without a terminal, also when its child is pinned.
- R-9K9QQ: a host in a refused socket directory is left alone.
- R-SQ25T, R-DS43B, R-N0C8H, R-158VX: when a failed launch is settled, and how it is kept.
- R-KQHJK, R-VWAAM, R-4TBST, R-E9QT5: sweeps start from the pinned child, while its pinned identity still holds.
- R-SB991, R-RZ3CE, R-MMTRR, R-MP3CE: a sweep without a scope starts from the pinned child, with no larger machinery.
- R-TMNM3, R-A2RY0, R-M2CHK, R-T6ZVQ: an unconfirmed cleanup is said, a process Farhelm cannot identify fails nothing,
  and a failed create keeps its session and checkout.
- R-WTDKM, R-1E79V, R-0NRH2, R-XWYAY: Podman is asked first, and how its notification is given.
- R-WJ1HG, R-RZNNN: an unconfirmed Podman stop notifies at a Restart.
- R-CZFGC, R-S4T8H, R-DYVZK: what a parked view is for, no attach behind the recovery card, and the notice for a cut-off
  upload.
- R-269TH, R-G9MQX, R-WHJ9X, R-ZA9CQ: only a complete list proves a parked session gone, a deletion that a filter hides
  may go unnoticed, and a parked view waits behind the unavailable card.
- R-0GZCQ: failures are shown.
- R-XJFA6: single failures are covered, not exactly timed crashes.
- R-7NVTN: no new start-up sweep.
- R-48XTJ: no branch on a particular agent in shared code.
- R-4DGJ9: a changed decision is reconciled everywhere it is stated.

### Must change

All follow from the outcomes. None needs the maintainer: none is about security or approvals, and none weakens a promise
beyond what the outcome accepts. Wording may be adapted to what the plans under "Dependencies" have left on `main`.

- **R-A6JEC**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 2. Current: "A carried transcript stays, a
  failed load's included, and so does one whose load never finishes because the agent ends or its output is lost."
  Proposed end: "because the agent ends, its output is lost or a Restart interrupts it. That Restart carries it on,
  followed by the interrupted run's warnings (`CONTRACT/sessions-restart.md`, R-TK73X)."
- **R-TK73X**, `CONTRACT/sessions-restart.md`, PR 2. Current: "so nothing shows twice." Add after it: "A Restart that
  interrupts such a replay carries the transcript the replay was replacing, not the partial replay, and then shows the
  interrupted run's own warnings, below the new separator when there is a transcript to separate."
- **R-BQ832**, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, PR 2. Current: "the transcript carried is the
  run's as the close left it while that run is still in the conversation decided on". Proposed: "the transcript carried
  is the run's as the close left it (during a `session/load` replay, the one the replay set aside, `CONTRACT.md`,
  R-A6JEC) while that run is still in the conversation decided on".
- **R-FCWQN**, `crates/farhelm-helm-client/CONTRACT.md`, PR 3. In the summary, add before "(exceptions in detail)": ";
  an attach whose first message does not come in time is a failed attempt". In the detail, add after "an attachment
  starts the ladder over.": "An attach that brings no stream message within 5 s, or within 60 s for a directly
  integrated agent, whose first message is its whole snapshot, never became an attachment: it is a failed attempt and
  climbs the ladder. A pong or an unknown control message does not count." Add `"R-RSRBF"` to the module's
  `implements_rules`: its wait decides whether a reconnect can replay the transcript.
- **R-GTBE3**, same file, PR 3. Current: "parameterized only by the codec that decodes, encodes and names the stream in
  the attach". Add: "and says how long its first message may take (R-FCWQN)".
- **R-48NJ4**, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 3. Add to the summary: "An attach whose
  snapshot has not come within 60 s is a failed attempt, not a fault, and the stream reconnects." Current end of the
  detail: "A quiet catch-up ended by the stream's idle bound before its snapshot is not a fault: the attachment goes
  live when the snapshot comes." That cannot happen, since the stream drops an attempt without a first message.
  Proposed: "A snapshot that does not come is not a fault. The stream waits up to 60 s for an attach's first message,
  longer than a terminal's 5 s, because that message is the whole snapshot: up to about 1 MiB, which takes about 10 s at
  the 110 KB/s R-1ARWD gives for a slow ssh link. With none by then the attempt failed, and the stream reconnects
  (`crates/farhelm-helm-client/CONTRACT.md`, R-FCWQN). Once the snapshot has come, a catch-up that goes quiet before its
  end marker is not a fault either: the surface does not wait for the marker."
- **R-KQHJK**, `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, PR 4. Current: "A host start that itself
  failed (R-FPGPW), a terminal host that reported ready but could not be adopted included, never pinned a child, so that
  rollback has no root and goes by the scope and the markers. A failed session it keeps because that sweep was not
  confirmed keeps the pinned child as the root of its later Stop, Restart or Delete while this supervisor runs."
  Proposed: "A host start that itself failed (R-FPGPW) gives no root when no host is left, and neither does a terminal
  host that may be left, whether it never reported ready or reported ready but could not be adopted: those rollbacks go
  by the scope and the markers. An agent host that may be left is read first, and its running child is pinned over the
  connection the host is then ended over, as a failed Restart's new host is. One whose child cannot be read is ended all
  the same and leaves the cleanup unconfirmed (R-TMNM3). A session kept because the sweep, or the end of that host or of
  its start, was not confirmed keeps the pinned child as the root of its later Restart or Delete while this supervisor
  runs, and of its later Stop where Stop is not refused (R-2ABHP)." Current next sentence: "A later supervisor never
  read that host, so only markers reach the tree then (R-VWAAM)." Proposed: "A later supervisor never read that host:
  once it has ended, only markers reach the tree (R-VWAAM), while a recorded agent host that still runs is pinned as
  above."
- **R-E9QT5**, `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`, PR 4. Current: "A session a failed create
  kept, which has no runtime, gives the child its create's runtime had pinned (R-KQHJK)." Proposed: "A session a failed
  create kept, which has no runtime, gives the child that create had pinned, through its runtime or over the connection
  it ended the host over (R-KQHJK)."
- **R-WJ1HG** (`CONTRACT/process-cleanup.md`) and **R-RZNNN**
  (`crates/farhelm-supervisor/src/service/status/INTERNALS.md`), PR 5: add the new direct-agent test to `enforced_by`.
  No text changes. Add `"R-1E79V"` and `"R-0NRH2"` to `implements_rules` in the manifest of
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, which owns the file that now sends the notification.
- **R-75PZX**, `crates/gui/farhelm-gui/src/session_pane/INTERNALS.md`, PR 6. Current: "The recovery card drops it,
  parked or not, since nothing attaches behind that card (R-S4T8H)." Add: "The pane follows the store for its parked
  sessions too, so a parked set goes as soon as the store shows its session gone, retired or behind that card
  (R-CZFGC)." Current summary: "the recovery card drops a parked set." Proposed: "it follows the store for its parked
  sessions too, and drops a parked set as soon as the store shows its session gone, retired or in its recovery card."
  Add the new parking test to `enforced_by` of R-75PZX and R-CZFGC. These lines count toward the size gate.

History entries: `spec-lore/HISTORY.md` for R-TK73X; under `spec-lore/crates/`, the
`farhelm-supervisor/src/direct_agent`, `farhelm-supervisor/src/hosts`, `gui/farhelm-gui/src/direct_agent` and
`farhelm-helm-client` histories for the rules of those modules.

### Concerns

Concern triggers:

- R-3BX7G (supervisor wire): no. No message, framing or hello changes. PR 3 changes only how long the app waits.
- R-6D400 (terminal and agent host wire): yes, for replay. PRs 1 and 4 use the existing requests of
  `crates/agent-host/CONTRACT.md` unchanged.
- R-RDJKN (release site and web): no. Nothing is fetched or served differently.
- R-ZM4W8 (persisted state): yes, inspected. PR 2 puts more of the old transcript into the new run's first checkpoint,
  and PR 1 settles messages from the newest state at adoption. No schema, format, layout or meaning changes (R-AE47K,
  R-PS4ZX).
- R-QMPWJ (running sessions): yes, inspected. Agents started by an older Farhelm go through PR 1 at adoption and PR 2 at
  a Restart. They need no new data: a checkpoint without a set-aside transcript behaves as today.
- R-C5698 (installer and updater layout): no.

Path-independent checklist:

- Older or newer component sees a change: no. No message, version, row, format or default that is stored or sent
  changes.
- What survives a restart, or what a running session needs after an update: yes. PR 2 keeps history through a Restart
  that is lost today, and PR 1 settles messages correctly at adoption. The triggers R-ZM4W8 and R-QMPWJ cover it.
- Installer, updater, Mac bundle or release site: no.
- CLI surface agents are taught, or what an agent sees in its terminal: no.
- Outbound connection, credential, trust decision or destructive action: yes, one destructive action. PR 4 ends more of
  a failed launch's own processes, from a pinned and re-checked root (R-KQHJK).
- Per-harness or per-provider branch outside the named places: no. PR 3 chooses by stream kind, not by agent.

## Release note

No release note needed.
