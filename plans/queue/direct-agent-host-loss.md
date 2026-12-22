# Keep a direct agent's state and its real process when its host goes away

You are the executing session. This file is the whole goal: you have none of the conversation that produced it. The work
runs unattended, inside a checkout of `scode/farhelm`.

## Goal

When the process hosting an agent dies, stops responding or loses its connection, Farhelm should neither forget what the
user did last nor lose track of the process it has to clean up. Today it sometimes does both. A model picked just before
the host died can be gone after Restart, Replace on several marked sessions can delete one whose agent is still
starting, and a failed Restart can leave agent processes behind.

A "directly integrated agent" below is one Farhelm drives over a protocol and shows as a conversation. Each run lives in
its own host process.

Acceptance criteria:

1. A model or effort choice the agent had accepted survives its host going away, even if Farhelm hadn't saved it yet,
   and also when a failed Delete put the session back in between. The next plain Restart uses it.
2. When a directly integrated agent never got started, the error keeps quoting the agent's last error output after its
   host has gone.
3. The transcript is still dropped when the host goes, on purpose. A Restart then starts with an empty transcript and
   one warning per undelivered prompt, whatever moment it reads the run, and also when a failed Delete put the session
   back in between.
4. Replace on marked sessions keeps the original, and stops nothing, in two cases it misses today: the session shows a
   launch error while its run has neither ended nor failed, or the host is gone and the agent had named a conversation
   Farhelm could record but hasn't. A cleared conversation that was never saved ended with its host (R-BWGME) and
   doesn't count.
5. After a failed Restart or Delete has put a session back on its earlier host, a Delete that may stop the agent can
   still end that host's process when it no longer answers. Restart still refuses while Farhelm can't tell whether the
   agent runs (R-BQ832).
6. A Restart that fails partway sweeps the new agent's process tree even when ending the new host fails.

## Runs after

- `bulk-replace-direct-agent-snapshot`. It makes a marked Replace read a directly integrated agent once, under one lock.
  PR 2 extends that reading, so the TODO's "one reading" is that plan's work and the rest is this one's.
- `refused-direct-agent-closed-ended`. With it, a runtime that was closed always answers "can't tell" when asked whether
  its agent runs. PR 2 lets `close_if` read a recorded exit again after the run was dropped. Without that plan, a closed
  runtime could then answer "not running" and let through a Restart that is refused today.

Confirm at the start that both have landed on `main`.

These queued plans touch the same places, but either order works:

- `exited-unusable-direct-agent-unknown` adds a lasting mark that a host was refused for good, set where the runtime
  handles `Ended::Unusable`. If it landed first, `retire` sets that mark in the same step and `close_if` carries it into
  its reading. It also rewords R-05KGH's sentence on the listed status, which isn't the one quoted below, and the text
  of R-1PMHJ and R-N0Z5E.
- `guarded-clear-gap-fail-closed` rewords R-BWGME, which this plan only honors.
- `readoption-placeholder-adopted-process` handles terminal sessions whose reconnect failed. Nothing here depends on it.

## Where the requirements come from

- **The maintainer's request**, verbatim TODO entry:
  > **Keep a direct agent's state consistent when its host goes away.** Bulk Replace must decide a deletion from one
  > reading of the session. Unsaved model and effort choices and the last error output must survive. Stop, Delete and
  > Restart must keep reaching the process Farhelm adopted. Items 4 and 7.
- **The maintainer's decisions** (2026-12-22): no full host-state machine; the transcript stays dropped on purpose; the
  queued findings named under `## PRs` are in scope; the parts other queued plans already cover stay with those plans,
  terminal sessions that stopped responding among them; every PR is reviewed by an Opus agent at high reasoning effort.
- **Repository rules**: see `## Spec compliance`.
- **Planner's choices**, open to challenge:
  - A marked Replace's Delete doesn't check for a new conversation again as it closes the runtime. This departs from the
    assessment, whose item 4 says "the close must recheck". The recheck was meant for a conversation named after the
    last check, and apart from two harmless exceptions nothing the check accepts can name one:
    - An agent that exited: the host sends its exit after the output it drained (R-W8GJX). `Core::on_exited` ends the
      driver, whose `on_end` forgets every outstanding request, and later output is passed over.
    - A failed run: `AcpDriver::fail` or `on_end` has forgotten every request, a late answer is ignored, and `/clear` is
      refused (R-N0Z5E). A closed output can bring no answer either.
    - A host that is gone: there is no run left to read.
    - The driver names a conversation only when a request to open one is answered. Lifecycle work is excluded by the
      claim Delete holds.
    - A reconnect in between replays the same output from the host's checkpoint, so it reaches the same conversations.
      Two exceptions remain, both starts that failed before a checkpoint recorded it. Both are accepted, because neither
      loses work:
      - The agent's input broke, and the host connection drops within about two seconds of the failure. The replay can
        then find the conversation the start was opening. It is empty: a start fails this way only before it is ready,
        and no prompt is sent before that.
      - Output was lost before the first checkpoint of the start was accepted, and the connection drops in the instant
        between publishing that failure and marking the link lost. The replay can then start over and open a
        conversation. It opens after the check, just before Delete ends the agent, so it holds nothing from before the
        click.
    - One case was left: a launch error recorded beside a run that is still going, which lists as Error and so counts as
      ended. PR 2 refuses it in the check, before anything is stopped.
  - A reopened runtime doesn't carry a conversation Farhelm hadn't recorded. If its host is gone too, a later marked
    Replace can't see that conversation. Today has the same gap. It takes a failed Delete, a dead host, and either a
    failing store or a conversation named in the last moment before the runtime closed, because the ticker keeps saving
    conversations while Delete runs. Such coinciding faults are accepted (R-XJFA6).

Background, evidence and rejected alternatives: `lore/2026-12-22-structural-improvement-assessment.md`, items 4 and 7.
That file is a dated record. Where it and this file differ, this file wins.

## Out of scope

- A `Serving | Retired | Empty` state machine for the runtime, or merging `Shared::state` and `Shared::status` into one
  lock. Changing both under the existing lock is enough.
- Keeping the transcript of a run whose host died (R-KTME5 says why).
- Terminal sessions and shell tabs whose reconnect failed.
- Any change to when reconnects are tried, to Stop's refusal while a host can't be read, to what the session list shows,
  or to what the desktop app sends.
- The queue items `sweep-roots-misses-host-ended`, `delete-skips-live-direct-host-without-record`,
  `restart-fallback-stale-queued-warnings` and `trailing-entry-info-launch-error-drops-failed-run`. They are neighbors,
  not this work.

## Implementation outline

Paths are under `crates/farhelm-supervisor/src/`. Line numbers are left out because they move; find the functions by
name.

### PR 1: drop the run and mark the host gone in one step

Now, `run` in `direct_agent/runtime.rs` handles `Ended::Gone` and `Ended::Unusable` by calling `set_link` and then
`drop_core_and_viewers`. The first writes the status watch without the state lock, so a reader in between finds a gone
host with a full transcript. The drop then discards the core, keeping only `continues_none` and `dropped_queue`.

- Replace the pair with one function, `retire(shared, link)`. Holding the state lock, it saves what outlives the core,
  drops the core, replaces the viewers' channel (`end_receivers`) and sets the link. State lock first and then the watch
  is the order `publish_status` documents. Never take the state lock while holding a watch borrow.
- In the same watch update that sets the link, set the published `status.core` to the dropped core's final status. Today
  it can trail the core: a checkpoint can make a cleared conversation reportable just before a send fails, and the
  connection then ends before the next publish. PR 2 reads that conversation once the core is gone. `Core::status`
  carries the YOLO marker, exit and error too, and still withholds a conversation no checkpoint holds (R-BWGME). Only a
  published core is ever in the state, so R-K32D7 holds. With no core to drop, leave the published status alone.
- Add two fields to `SharedState` beside `dropped_queue`: the pair `settled_config_overrides()` would have returned (the
  core's settled pair, else its `before_clear`), and the text `stderr_tail_text()` would have returned. Both are `None`
  until a core is retired, and stay `None` when the runtime never had one.
- `settled_config_overrides` and `stderr_tail_text` read the core when there is one, else the retained value. The pair
  keeps its acceptance position, so `commit_direct_config_overrides` and the store's position check need no change. The
  caller of `stderr_tail_text` (`append_launch_excerpt`) already waits for the processed exit, which the published
  status still holds. Correct the docs of `settled_config_overrides`, which say only the published core can supply the
  pair, and of `stderr_tail_text`, which say it is `None` while the runtime holds no core.
- `carried_run` has a branch for a core with an unsaved cleared conversation and a gone link. A gone link now always
  means no core, so remove the branch and let the `None` arm answer. Update its docs. Do the same in the snapshot helper
  from `bulk-replace-direct-agent-snapshot` if it has a copy of that exception.
- Lost and refused-for-now connections keep their core and keep using `set_link`.

Ordering to preserve: an attach during retirement is refused with the host's own reason. It takes the same lock, so it
sees either the running state or the retired one.

### PR 2: refuse the marked Replaces and name the runs the snapshot still misses

`bulk-replace-direct-agent-snapshot` gives `DirectAgentHandle` a helper that returns the status, the conversation and
whether the agent can continue one, all read under the state lock, and `check_bulk_replace` in `service/core.rs` uses it
throughout. Extend that helper and check. Don't add a second one.

- **The conversation.** With no core the helper has none to name. Fall back to the published core status's conversation,
  so one whose save failed before the host went still refuses the Replace. That status already withholds a cleared
  conversation not yet saved, so R-BWGME holds.
- **A launch error beside a run that is still going.** Last in `check_bulk_replace`, after `bulk_replace_refusal` has
  allowed the row, return the existing `uncertain()` refusal if the snapshot says the agent is running and its run has
  no error of its own. Such a row counts as ended only because of the launch error recorded beside it. Two ways to get
  there: Stop recorded the failure before the runtime read the agent's exit, or a restarted supervisor connected to a
  run whose remaining output is deferred. Both pass once the exit is read. Checking last keeps the existing refusals for
  sessions that are plainly running. Correct the comment there that says "Error by itself is fine, even with a live
  process", citing R-M429Y rather than repeating it. This applies to a marked Replace only: an ordinary Delete or
  Replace of such a row still stops the run it names (R-9BG71).
- **`close_if`.** With no core, its reading falls back to the published core status. `run_id()` then again requires both
  identities to agree (R-KMFRF), and Restart's refusal says when Delete is blocked too. `clear_holds_prompts` still
  comes from the core alone. `restart_may_close` and `restart_close_refusal` keep their rules. Check each against the
  fallback: a gone host must still let Restart go ahead, and a stopped or closed one must still refuse. If the snapshot
  helper and `close_if` now build the same status, share one private function between them. Correct its docs, which say
  the reading never comes from the published status.
- Both halves of a marked Replace go through this check, before creation and again before Delete tears anything down.
  Teardown itself doesn't change. `## Where the requirements come from` says why it needs no check of its own.

### PR 3: direct agents keep both process identities

Read `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` first (R-SQ6T4 and its neighbors).

- Add `adopted_host: Option<HostProcess>` to `RuntimeConfig` beside `pinned_child`, and seed `SharedState::host` from
  it. The next adoption overwrites it. Update the docs of `SharedState::host`, `adopted_process` and `pinned_child`.
- Also let `RuntimeConfig` seed what the closed runtime still knew: the settled model and effort pair, the held prompts,
  and whether the agent can continue a conversation. They fill the fields PR 1 retains, and a core, once adopted,
  answers instead. A choice not yet saved then survives a failed Delete whose host is gone: Delete never saves the pair,
  and the ticker doesn't while Delete runs. The next Restart also still names each prompt that was never sent.
  - `retire` replaces these fields only when it drops a core. With no core it leaves the seeds alone. A reopened runtime
    whose host is gone gets there without ever having had one, and today's `drop_core_and_viewers` would wipe them.
  - Don't seed the error output. It is quoted only after a processed exit, which a reopened runtime with no core never
    has.
  - Correct the docs of `SharedState::dropped_queue` and `continues_none`, which say they are empty until a core is
    dropped.
- `start_direct_runtime_as` in `service/core/direct_agents.rs` takes these beside the pinned child. Only
  `reopen_previous_runtime` passes them, read from the closed handle, for the same socket. New launches, startup
  adoption and recovered creates pass none. In particular, the pair must not reach a run started by Restart with, which
  clears saved choices (R-RXD4A).
- A verified signal already rechecks the start identity and the `--socket` argument, so an old identity can't hit a
  process that reused the number.
- `end_agent_host_rooted` now loses the root it pinned when `shut_down_agent_host` fails. On that failure, look once
  more with `agent_host_confirmed_gone`. If the host is gone, return success with the root. Otherwise return the error
  together with the root.
- Its caller, the failed-start unwind in `restart_direct_session`, sweeps with that root in both cases and passes it to
  `publish_ambiguous_direct_restart`, which starts its runtime with it as the pinned child. Without a pinned child (the
  host never answered) everything stays as it is.

## Expected complexity

Local, but the race tests are most of the work. The plan extends mechanisms that exist: the runtime's state lock and
what it keeps after dropping a run, the readings the snapshot helper and `close_if` make, the pinned identity a reopened
runtime carries, and the verified signal.

- **New state, in memory only:** two retained values in `SharedState`; on `RuntimeConfig`, the adopted host and seeds
  for the model and effort pair, the held prompts and whether the agent can continue.
- **New types:** none, beyond a small struct where a tuple would be unclear.
- **New wire messages, refusal texts, saved fields, protocol changes, tasks, locks, timers or waits:** none.
- **Code:** `direct_agent/runtime.rs`, `service/core.rs`, `service/core/direct_agents.rs` (the unwind's lost root among
  it) and their tests.
- **Specs:** the files named under `### Must change`, `enforced_by` lines, and one manifest line in the `direct_agent`
  contract (PR 2).
- **Most likely to grow:** the test setups in PR 3 that have to lose a host at the right moment.

Signs that it has gone past the plan:

- The runtime needs a new state enum, a second lock, or a status channel carrying more than it does now.
- Callers have to remember to call something after `retire`, or to choose between two readings to be safe.
- The Replace check needs a second snapshot or a retry loop.
- Teardown needs its own conversation check, or the check needs to wait for output.
- An identity has to be written to the database or the launch record.
- Ordinary Delete, Stop or the session list changes behavior to make a test pass.

## PRs

Every PR is a `fix` with a changelog fragment of `kind: fixed`, and deletes the queue files named here together with
their lines in `review_feedback_queue/INDEX.md`. Before deleting one, check that the finding was still true at the base
and that the PR fixes it. New tests follow `.agents/test-authoring.md`. For each test meant to prove a fix, confirm that
it fails at the PR's base.

1. **`plan/direct-agent-host-loss/01-retire-in-one-step`**: `fix: keep unsaved model choices when an agent's host dies`
   - Contains: outline, PR 1.
   - Tests in `direct_agent/runtime/tests.rs`:
     - Retiring a run whose agent accepted a switch keeps the pair and its position. Repeat for a switch followed by an
       unanswered `/clear`, and for a run with no switch, which keeps none.
     - Retiring keeps the error output, and a runtime that never had a run still gives none.
     - Retiring a run whose status changed since the last publish publishes that final status together with the link.
       With no run to drop, the published status stays.
     - A reader woken by the gone link finds no transcript and still finds the queued prompts. Drive it through `retire`
       with a status subscriber, so it proves there is no moment in between.
     - Change `a_cleared_conversation_lost_with_its_host_lets_restart_go_on` to retire the run rather than install a
       core under a gone link, which can't happen any more. Extend
       `a_dropped_core_still_says_its_agent_continues_no_conversation` to the new function.
   - Test in `service/core/tests/direct_agents.rs`: an accepted switch that no tick has saved, then the host killed,
     then a plain Restart. The restarted agent gets the choice.
   - Spec edits: R-05KGH, R-K32D7, R-A6JEC.
   - Fragment `host-loss-model-choice.md`: a model or effort choice made just before a directly integrated agent's host
     ended could be forgotten by Restart.
   - Removes `trailing-carried-run-link-gone-window.md`, `trailing-drop-core-discards-config-overrides.md`,
     `trailing-drop-core-discards-stderr-tail.md`.
2. **`plan/direct-agent-host-loss/02-replace-running-launch-error`**:
   `fix: keep sessions that may still be running in a bulk replace`
   - Contains: outline, PR 2.
   - Test in `direct_agent/runtime/tests.rs`: after retirement, `close_if`'s reading keeps the published core status.
     With a retained run A and a stopped host that identifies run B, its `run_id()` is `None`. A closed runtime with a
     retained exit still can't tell whether its agent runs.
   - Tests in `service/core/tests/direct_agents.rs`:
     - The check refuses a session whose host is gone and whose agent had named a conversation that never got saved. The
       check tries to save it again first, so the test has to keep that write failing.
     - A recorded launch error beside a run that is still opening its conversation: the row lists as Error, and the
       check refuses with the `uncertain()` text. The same row is accepted once the run has exited, and also when the
       run itself has failed while its process still runs, if the guard names that run.
     - A Restart refusal for the A and B case says that Delete is blocked.
     - `an_agent_that_can_continue_nothing_withdraws_restart_and_keeps_the_capture` and
       `restart_waits_for_prompts_a_clear_holds_only_while_its_agent_runs` keep passing.
   - Spec edits: R-M429Y, and add the new tests to its `enforced_by`. Add `implements_rules = ["R-CH7N8"]` to the
     manifest of `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
   - Fragment `replace-launch-error-running.md`: Replace on several marked sessions could delete one that showed a
     launch error while its agent was still starting.
   - Removes `trailing-direct-close-if-drops-retained-core-status.md`.
3. **`plan/direct-agent-host-loss/03-keep-process-identities`**: `fix: clean up agent processes after a failed restart`
   - Contains: outline, PR 3. As the last PR it removes the TODO entry "Keep a direct agent's state consistent when its
     host goes away."
   - Test in `direct_agent/runtime/tests.rs`: extend
     `a_carried_pin_roots_a_runtime_whose_host_is_gone_until_the_identity_changes` to the host process, which is kept
     while nothing serves the socket.
   - Tests in `service/core/tests/direct_agents.rs`:
     - Extend `a_failed_delete_reopens_a_runtime_it_closed_before_its_link_says_so`, or add a sibling with a real host:
       the reopened runtime knows the old host process. After that host is suspended, a no-tabs Delete ends that
       process. Before the fix it kept the session. An unconditional Delete doesn't prove anything here, because it
       already signals whatever it finds at the socket
       (`an_unconditional_delete_signals_a_stopped_host_its_runtime_never_adopted`).
     - A failed Delete whose host has then gone, with a choice accepted but never saved and a prompt still held: the
       next plain Restart uses the choice and names the prompt. An agent that can't continue a conversation still isn't
       offered Restart.
     - A runtime reopened on a live host offers the carried pair before it adopts the host, and the restored core's own
       pair afterwards.
     - A Restart whose new host started and can't be confirmed ended (`agent_host_shutdown_fault`): an unmarked child
       that ignores the hangup is swept, and the published runtime starts with that child as its pin. Check this where
       no adoption can come first, for example with the new host suspended, since adopting it replaces the pin. A second
       case has the new host die after its child was pinned. The Restart then unwinds to the previous run.
   - Spec edits: R-KQHJK, R-FYA95, R-K32D7, R-A6JEC, R-BQ832.
   - Fragment `failed-restart-cleanup.md`: a failed Restart of a directly integrated agent could leave agent processes
     running, or a session that Delete refused.
   - Removes `trailing-reopened-direct-runtime-drops-adopted-process.md`,
     `trailing-failed-direct-restart-drops-pinned-child.md`.

## Validation

Per `.agents/test-evidence.md` and `.agents/validation.md`, through `python3 scripts/record-test-run.py`.

- While working, run the named tests of the PR. Before finishing a PR, run its modules in `farhelm-supervisor`:
  `direct_agent::runtime::tests` and `service::core::tests::direct_agents`.
- Run `direct_agents::` e2e tests whose names contain `restart` once, at the tip, plus
  `bulk_replace_keeps_a_session_whose_first_report_is_waiting_at_exit`.
- Repeat a new test that holds a race open or kills a host about ten times. Read retained output for `SKIPPED`.
- Formatting, clippy for `farhelm-supervisor`, the changelog format check, and `python3 -B scripts/spec-for check` for
  each PR, since each edits specs. Run `scripts/check-test-sleeps.py` as `docs/test-sleep-check.md` describes.
- Don't run the GUI, website, installer, provisioning, Podman, real-agent or full workspace suites. Nothing here reaches
  them.
- All hosts and supervisors used in tests come from the test harness. Never touch the live install.

## How to run this goal

- **Checkout.** Confirm that the nearest checkout is one of `scode/farhelm`. If not, stop and write nothing. Paths here
  are relative to its root.
- **Resuming.** Your working log is the record `plan/direct-agent-host-loss`: find its `log.md` with
  `cargo xtask records path plan/direct-agent-host-loss` once you hold the claim. If it exists, read it, check it
  against the open PRs and resume. Follow the `agent-resumeable` skill with that file.
- **Setup, blocking and closing** follow `plans/.agents/executing.md`, "Executing one plan". Never edit `plans/`.
- **Execution mode.** Do the work at your own model and effort. Don't send any of it to a weaker model or a lower
  effort, and don't load `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is active, stop it. Sub-agents
  at your own model and effort are fine where they save time. The sub-agents in `plans/AGENTS.md`, "Sub-agents this file
  requires" are exempt from this rule, the spec-compliance review among them.
- **PRs.** Use the `jjstack` skill for one linear stack on `main@origin`, or on this plan's own open PRs when resuming,
  never on another plan's. PRs stay drafts, and you never merge. Reshape a PR that needs correcting instead of adding a
  correction on top.
- **Review gate.** Before finishing a PR, have it reviewed by an Opus agent at high reasoning effort, in a fresh
  context, with this charter: review the PR's changes for correctness (bugs, unhandled cases, broken invariants, wrong
  behavior against this goal's acceptance criteria), design (whether the shape fits the codebase and the goal, and
  whether a simpler one would) and idiomatic code; report findings to a named file, most severe first, each with the
  file, the quoted code, what is wrong and the smallest fix; edit nothing and touch no version control. Give it the
  checkout root, the commit range, this file and the findings path. For test changes also give it
  `.agents/test-authoring.md` verbatim. Launch it natively or with the `scode-harness-shellout` skill. Address the
  findings before moving on.
- **Complexity gate.** `## Expected complexity` says what this work should take. When finishing it appears to need
  significant complexity beyond that, stop building that part and block for the maintainer's assessment. Judge by kind,
  never by line count: a new mechanism or persistent state, a new protocol or saved-format change, a compatibility
  layer, a second copy of something that exists, a rule that every caller now has to remember, a change spreading into
  modules the outline doesn't name, or repeated review findings on the same part. More code of the expected kind isn't a
  reason to block, and neither is a small helper. Before blocking, have a fresh-context sub-agent at your own model
  check that the need is real and that no existing facility or simpler design would do; if one would, use it and log a
  DECISION. The block says what the plan expected, what turned out to be needed and why, the simplest way to do it, what
  a smaller version would leave out, and your recommendation. Finish independent parts first. **This block needs the
  maintainer's own authorization** (`AGENTS.md`, "Unattended runs"). Say so in its first line. The landing monitor must
  leave it for the maintainer (`plans/.agents/landing.md`, "Answering blocks").
- **Resource watchdog.** Before the first delegation or build, start the `scode-build-goal` skill's `scripts/watchdog`
  as that skill's "Resource watchdog" section describes. Put its status file at
  `farhelm-plan-direct-agent-host-loss-watchdog.json` in the parent directory of the checkout. Run its `check` before
  each heavy launch, act on shortages, and stop it at the end.
- **Decisions.** Log each consequential choice in the working log as DECISION, with the alternatives.
- **No questions.** Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
  and log a fork that stays within this goal. When something needs a decision only the maintainer can make (a wider
  scope, a weaker guarantee, a rule change not listed below), block as `plans/.agents/executing.md` describes. Things
  worth knowing and possible follow-ups go in the report.
- **Conventions.** Commit messages, changelog fragments, code rules and documentation follow `AGENTS.md`. Don't edit
  user docs pages. Leave a pointer in `website/docs-notes.d/` only for something a docs writer could miss.

## Done

Every PR above exists as a draft, has passed its review gate, and together they meet the acceptance criteria. The latest
`## Decisions` entry, if any, is satisfied. Delivering the report is your closing step, not part of the goal.

## Spec compliance

Checked again during execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). Follow-ups to a
review go by `.agents/spec-compliance-review.md`, "Repeating a review". A rule change that isn't listed here and needs
the maintainer is a block.

### Must honor

- R-KTME5: a host that ended gives Restart no transcript, only a warning for each prompt still held.
- R-BQ832: Restart's checks at the close, its refusals and their wording, and its unwind order. It refuses a runtime
  still connecting or reconnecting. Its text already asks for the sweep PR 3 repairs ("rooted at that child (R-KQHJK),
  also when a new host may remain").
- R-ACCKR, R-VVYHG, R-0HQSX, R-RRTQ6, R-ATSYP: prompts lost with a host are named by the next Restart, and when the
  transcript and the queue stay or go doesn't change.
- R-BWGME: a cleared conversation that was never saved ends with its host.
- R-ZRWZT, R-QHC43: a choice is saved only at a strictly later acceptance position, and survives a plain Restart.
- R-RXD4A: Restart with clears saved choices. A retained pair from the old run must not be saved after that.
- R-HADPJ, R-JGQCF, R-KMFRF: a refused checkpoint permits no input, and a run is named only when both identities agree.
- R-1PMHJ: what a retired link, or a closed runtime, may claim about whether the agent runs.
- R-3CZP5: the YOLO marker outlives the dropped run.
- R-NB4RF, R-2SM19: the error output is quoted only for this launch, once its exit was processed.
- R-ZE9PQ, R-6A50T: an attach during retirement gets the link's reason, and an attach still gets one snapshot, then live
  events.
- R-CF6Z6, R-NMG3V, R-MQYER, R-N0Z5E, R-KS6WW, R-2VW0Z, R-PR742, R-46TP5, R-1DHJ0: the listing's status, evidence,
  Restart offer and change hints stay as they are.
- R-CH7N8, R-Q6EV7: a session that can resume is never started over, and no conversation is lost unnoticed.
- R-N0Z5E, R-W8GJX: a failed run stays failed and ignores late answers, and an agent's exit comes after the output
  drained with it. Together they are why a marked Replace needs no check at teardown.
- R-M429Y, R-BYFGV: when each half of a marked Replace checks, and Delete's order for direct agents. R-BYFGV's text
  doesn't change; R-M429Y's is under `### Must change`.
- R-T6SEX, R-399SH, R-HEN3Y, R-3V5KZ: which marked sessions are eligible, and what Delete's guard promises.
- R-2AHS7, R-ZHVGQ, R-RZ3CE, R-BB0YW: Restart refuses an agent that began working without consent, from its own reading,
  and checks again right before the stop. PR 2 changes what that reading is built from.
- R-V4QDG: whether a conversation counts is still checked with `accepts_reported_conversation`.
- R-3XDE5, R-0ASFV: Restart is offered only when it can resume, and a valid offer never becomes a fresh start. What a
  dropped or reopened run knew about that is kept.
- R-BPTZ2, R-TK73X: Restart reads the conversation and its transcript together, and a run that left no transcript
  carries only its warnings.
- R-5ET5A, R-WBB7X: when the second half of a marked Replace is refused, both sessions stay and the reply names both.
- R-SBZ3E, R-MSEN9: a consent refusal stops nothing. PR 2 refuses only before anything is stopped.
- R-K3WPG, R-W1MDY, R-1N89H, R-5ZTSZ, R-NGMQG: what a failed Delete may leave behind, and that it never restarts an
  agent.
- R-GPRZM, R-6BWN3: Delete's separate time budgets, and when viewers hear of it.
- R-K6QFQ: never open a second connection to a host a runtime holds.
- R-SCC4F, R-BY6RJ, R-ESHTV, R-J8B55: a host counts as ended only once its process is seen gone, a missing or refusing
  socket is judged as today, and each signal rechecks identity and follows the same steps.
- R-9K9QQ: no contact with a host while its socket directory is refused, PR 3's second look included.
- R-HQRVS, R-X6EM7: a socket isn't gone while a live process names it, and an unreadable host is never treated as gone.
- R-EEMBV, R-1THJK: a host of another terminal makes Delete refuse, and a host nobody adopted keeps its own rules.
- R-FECXS, R-QNMRT: a tab at the socket counts, and Delete works from records without scanning.
- R-DCQ1C, R-MARCS: Delete ends every host of the session and settles every record no runtime holds.
- R-AZJV7: a remembered process is always pid plus start identity, never a bare number, and is never stored.
- R-6EZDQ, R-A2RY0, R-TMNM3, R-C0AHZ, R-SB991, R-VWAAM: sweeps own the whole tree, programs that ignored the hangup
  included, and only a confirmed failure restores the previous run.
- R-MP3CE: no significant complexity for programs that ignore the hangup. PR 3 only returns a root it already had.
- R-SQ6T4: what a failed Restart's launch record leaves for the next Restart or Delete.
- R-T55JR, R-7KJS4, R-A4QZ1: which prompt is shown, and what it covers.
- R-YJHT6, R-WEFWM, R-2RM4X, R-NE49M: agent and environment Deletes keep their guards.
- R-0GZCQ: every refusal says what happened and what to do.
- R-9BG71, R-NNGTQ: destructive actions keep their consent. A no-tabs Delete may already end a main host it can't read
  when the runtime knows the process it adopted. PR 3 only keeps a reopened runtime from forgetting that process.

### Must change

- R-05KGH, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, PR 1. Current text: "A host that is gone sends
  nothing more either, so the runtime drops the core and replaces the channel once its link reads gone, and an attach is
  refused from then on". New text: "A host that is gone sends nothing more either, so the runtime drops the core,
  replaces the channel and marks its link gone in one step, and an attach is refused from then on". After that sentence,
  which goes on to say what a Restart carries, add: "A host refused for good is retired in the same one step. What a
  later read still needs is kept: the queued prompts, the last accepted model and effort, the agent's last error output,
  and whether it can continue a conversation." Follows from the settled behavior.
- R-K32D7, same file, PR 1. Current text: "Only a published core with the driver in `Phase::Ready` and no unsaved
  conversation opening can supply a new pair. A switch accepted before a clear remains available through setup and
  failure, even if the last tick missed it." New text: the same, followed by "The pair a published core could supply
  when its host went, or was refused for good, stays available too." Follows from the settled behavior.
- R-A6JEC, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 1. Current text: "The last settled pair remains
  available during a clear and after its failure (R-K32D7)." New text: "The last settled pair remains available during a
  clear, after its failure, and after the run's host is gone or refused for good (R-K32D7)." Follows from the settled
  behavior.
- R-K32D7, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, PR 3, on top of PR 1's text. New text: after
  "stays available too." add "A runtime reopened on the same host after a failed Delete, or after a Restart that did not
  complete, also offers the closed runtime's pair until it adopts the host. A new launch's runtime never gets it."
  Follows from the settled behavior; the store still takes only a strictly later position (R-ZRWZT).
- R-A6JEC, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 3, on top of PR 1's text. Current text: "The
  last settled pair remains available during a clear, after its failure, and after the run's host is gone or refused for
  good (R-K32D7)." New text: "The last settled pair remains available during a clear, after its failure, after the run's
  host is gone or refused for good, and in a runtime reopened on the same host until it adopts that host (R-K32D7)."
  Follows from the settled behavior.
- R-BQ832, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, PR 3. Current text: "only the prompts its dropped
  core still held, which the Restart names". New text: "only the prompts its dropped core still held, or, when it was
  reopened after a failed Delete or Restart and never adopted the host, those the closed runtime held, which the Restart
  names". Follows from R-ACCKR and R-KTME5.
- R-M429Y, `crates/farhelm-proto/CONTRACT.md`, PR 2. Current text: "Before each half of Replace it drains pending
  conversation reports and refuses a resumable or unverifiable source." New text: the same, followed by "A directly
  integrated agent's session listed as Error only for a recorded launch error, while its run is still going and hasn't
  failed, is unverifiable: the agent can still name a conversation. It is refused even where the Delete guard allows
  stopping that run (R-9BG71)." Follows from R-CH7N8 and the approved scope.
- Manifest of `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 2: add `implements_rules = ["R-CH7N8"]`,
  since the snapshot that decides whether a marked session can resume lives there.
- R-KQHJK, `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, PR 3. Current text: "A runtime reopened on its
  host after a Restart that did not complete or a failed Delete keeps the closed runtime's pin until it adopts the host
  again, so a host that died meanwhile still leaves a root." New text: the same, followed by "It keeps the closed
  runtime's adopted host process as well (R-FYA95). A runtime started on a failed Restart's new host keeps the child
  that Restart pinned until it adopts that host." Follows from the settled behavior.
- R-FYA95, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, PR 3. Current text: "the verified signal goes to
  the adopted process, or, when the runtime never adopted one, on an unconditional Delete to the process found serving
  its socket (R-JTD92)". New text: "the verified signal goes to the adopted process (for a runtime reopened after a
  failed Restart or Delete, the one the closed runtime had adopted, until it adopts the host itself), or, with neither,
  on an unconditional Delete to the process found serving its socket (R-JTD92)". Follows from the settled behavior.

Add each PR's new tests to the `enforced_by` list of the rule they pin.

### Concern checklist

- R-3BX7G, supervisor wire: no. No message, field or version changes. An existing refusal is given in two more cases.
  Opened `crates/farhelm-proto/CONTRACT.md` for it.
- R-6D400, terminal and agent host wire: no. The hosts are asked nothing new.
- R-RDJKN, release site and web: no.
- R-ZM4W8, persisted state: no format change. An existing stored value (the model and effort pair) is now written in a
  case that used to miss it, through the same call and position check. Opened the supervisor's `direct_agent` and
  `store` contracts.
- R-QMPWJ, running sessions: no. Everything new lives in the supervisor's memory. After a supervisor restart nothing is
  carried, as today, and hosts started by older builds need nothing.
- R-C5698, installer and updater layout: no.
- What an older or newer component sees: no.
- What survives a restart: no change, as above.
- Installer, updater, Mac bundle or release site: no.
- The command line agents are taught, or what an agent sees in its terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: yes. PR 2 refuses a marked Replace in
  more cases, before anything is stopped. PR 3 makes Delete and Restart end processes they already owned but lost track
  of, which includes a no-tabs Delete on a reopened session. Opened the hosts/terminal and sweep contracts and
  `CONTRACT/destructive-consent.md`.
- A per-harness or per-provider branch: no.

## Release note

No release note needed.
