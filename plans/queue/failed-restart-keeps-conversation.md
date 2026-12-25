# A failed restart keeps the conversation

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/failed-restart-keeps-conversation` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/failed-restart-keeps-conversation/` pull requests. If it does not
exist, this is a fresh start.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists.
For each finding, read its ledger entry and its feedback file. The code has moved since the triage: confirm each problem
still exists before fixing it, and put a problem that is already gone in the report instead of inventing work.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine, and worth considering
  where they finish the work sooner at the same quality. Agents that could conflict can work in separate worktrees or jj
  workspaces, and you merge the results. You own the stack and every pull request. Launch a model you cannot reach
  natively through `scode-harness-shellout`.
- The reviews this file and the plans flow require are not delegation of your work and are exempt from that rule: the
  review gate, the scope reassessment (at your own model and effort), and the sub-agents `plans/AGENTS.md`, "Sub-agents
  this file requires", lists, the spec-compliance review among them.
- Build a linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. One draft pull request per triage outcome, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires, with the bookmarks given
  under "Pull requests". When a pull request turns out wrong, restructure it instead of stacking a correction on top.
  Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-failed-restart-keeps-conversation-watchdog.json` in the parent directory of the executing
  checkout (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the outcomes, the current diff, what you want to change and why, and the simpler
alternative you ruled out, with this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal
and acceptance criteria, and this charter in full. When tests or fixtures changed, include the whole text of
`.agents/test-authoring.md`.

> Review the changes of one pull request in the range you are given. Look for general correctness (bugs, unhandled
> cases, broken invariants, behavior that departs from the goal's acceptance criteria), design (whether the shape of the
> change fits the codebase and the goal, and whether a simpler shape would do) and idiomatic code for the languages
> involved. For changed tests, also apply the checklist included in this prompt. Report findings to the named file, most
> severe first, each with the file, the quoted code, what is wrong and the smallest fix. Say so when you find nothing.
> Edit nothing and touch no version control state.

Address the findings before moving on. Then run the spec-compliance review on every pull request that needs one, as
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, no turn that ends waiting for a reply. Decide a fork that stays within the agreed scope yourself and
log it. If a decision only the maintainer can make is missing (a real change of scope, a weakened guarantee, dropped
behavior, or a rule change that needs them and that this file does not list), finish what does not depend on it, then
block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. Things worth knowing and possible
follow-ups go in the report as statements.

## Goal

When restarting an agent in Farhelm's chat view fails, the old conversation stays. Today a restart that fails, and whose
cleanup cannot be confirmed, leaves the session with an empty history, and the next restart deletes Farhelm's copy
(`trailing-ambiguous-restart-loses-transcript.md`). A restart that fails, and then cannot save that it was undone,
leaves a session that will not open, stop or restart (`refused-restart-undo-wedges-session.md`). After this plan the
next restart brings the history back, and the session stays usable while Farhelm on that host keeps running.

Restart/Replace on marked sessions also stops starting an ended session over when that session had a conversation
Farhelm had not saved yet (`trailing-bulk-replace-loses-unpublished-conversation.md`).

## Acceptance criteria

A failed restart whose cleanup could not be confirmed (`trailing-ambiguous-restart-loses-transcript.md`):

- The next Restart shows the old conversation above the separator, the same as after a restart that worked. Output the
  agent produced just before the failure is included.
- If that Restart fails too, the one after it still brings the conversation back. The same holds after Farhelm on that
  host was restarted in between.
- Messages that were waiting for the old agent are each named in the new run as not delivered, as in an ordinary
  Restart.
- If the old conversation cannot be read in time, Restart refuses before it stops or deletes anything, and says to try
  again. If its saved state is unreadable, Restart refuses in the same way, and the error says to update Farhelm on that
  host (when a newer Farhelm wrote it) or to delete the session, which works on such a session.
- A Restart that names no conversation never shows one conversation's history above another. It is refused, and the
  error names the saved conversation. Restart with, naming that conversation, then goes ahead with the history, as it
  does today for a running session.

A failed restart whose undo could not be saved (`refused-restart-undo-wedges-session.md`):

- "After a failed restart that also can't be saved, the session can still be opened, stopped and restarted, and keeps
  its old conversation." It can be stopped and restarted once the database accepts writes again.
- Limit: it can be opened until Farhelm on that host restarts. After that it cannot be opened or stopped. Restart still
  works and brings the old conversation back.
- After a failed Restart with, the old agent's model and effort choices are not saved for the new launch settings.
- The error shown for that Restart also says that the undo could not be saved.

Restart/Replace on marked sessions (`trailing-bulk-replace-loses-unpublished-conversation.md`):

- An ended session whose agent had named a conversation that Farhelm has not saved is refused with a line on its row,
  and nothing is created or deleted for it. This holds when the connection to the agent went while Farhelm was still
  catching up, and after a failed Delete or Restart reopened the session.
- The session's own Replace still works.
- An ended session that never named a conversation is still replaced.

## Settled decisions

### Decided by the maintainer

- One answer settled all three, on 2026-12-24, "Nothing typed or shown is lost silently": "A failed restart keeps the
  old conversation."
- "rare circumstances that are very high complexity burden to actually fix and that don't matter too much would be
  acceptable as exceptions." Each entry adds: "If this turns out to need a lot of complexity for something rare that
  matters little, block and bring it back."
- First finding: "Read the old conversation before ending its host", "shared with the next one".
- Third finding: "Refuse when there is an unsaved conversation".
- Not chosen: keeping unfinished drafts after the app closes.
- 2026-12-24, on the planning page, two limits are accepted when an undo cannot be saved: Stop and Restart work again
  only once Farhelm can save, and if Farhelm on that host restarts first, the session cannot be opened until the user
  presses Restart, which brings the conversation back.

### Repository constraints

- Each agent host has exactly one owning connection in the supervisor (R-K6QFQ). A host's transcript is read over the
  connection Restart already holds, never a second one.
- Restart never shows one conversation's transcript above another (R-BPTZ2, R-BQ832).
- An unreadable checkpoint is refused and its host left untouched (R-HADPJ). Every older format stays readable
  (R-AE47K).
- Only a definitive failure restores the previous launch (R-C0AHZ).
- A failed operation shows an error the user can act on (R-0GZCQ).
- A conversation read from a run still catching up is never saved (R-K32D7), and neither is a cleared one that no
  checkpoint holds (R-BWGME).
- No new start-up sweep (R-7NVTN), and no branch on a particular agent in shared code (R-48XTJ).
- Test changes follow `.agents/test-authoring.md`.

### The planner's choices

- **Read the newest recorded host that is still there.** Every launch starts from a checkpoint that already carries the
  earlier transcript, so the newest one holds everything before it. Reading several and joining them would show things
  twice.
- **Read the checkpoint and the output after it.** The checkpoint can be a moment old. Reading only that would lose the
  last lines.
- **Use the runtime's own catch-up code.** A second way to rebuild a transcript would drift from the first.
- **The host whose transcript is carried ends only after the new agent is running.** This is what makes a second failure
  safe, and it is how Restart treats the host of a running session.
- **Read an old host only when the session's current launch was never confirmed, and no run Farhelm followed can give
  the transcript.** That is the state a failed Restart leaves. In any other state, an older host that is still recorded
  would bring back a history without the last run's part, with no sign of the hole.
- **A conversation mismatch names the saved conversation.** An ordinary Restart can say "try again shortly", because the
  running session will save its conversation. Nothing will here. As today, only a Restart that names no conversation is
  refused.
- **A lost connection or a timeout refuses with "try again". A checkpoint this Farhelm cannot read refuses with the
  existing advice for such a host.** Going on with an empty history is the silent loss being fixed. Delete is a real way
  out: it checks only the host's tag, never its checkpoint. Replace works too, since it deletes the old session.
- **When the undo cannot be saved, show the session as the database still has it:** under the new launch number, as
  launching, but connected to the old agent host. Memory and database then agree. If Farhelm on that host restarts
  first, it does not pick the old host up again, because it only follows the current launch's own host (R-HQJ57,
  R-1PMHJ). Changing that would mean guessing between launches at startup. The next Restart brings the conversation back
  through PR 1.
- **The marked Replace check remembers one more value in memory,** the last conversation a run named before its state
  was dropped. It is not shown and not saved, so R-K32D7 holds.

### Fallbacks

- If restoring the checkpoint and applying events cannot be shared without changing the runtime's behavior, block with
  the evidence. Do not start an ordinary runtime on the old host to read it: it would send the agent waiting messages
  and store checkpoints before Restart has decided anything.
- If keeping the host alive through the start turns out to break the sweep of its processes, keep only the host and
  still sweep its agent. The host holds the transcript, and the agent must be gone before the conversation is resumed.
- If only one of the two reopened-session cases in the third finding needs more than carrying the one value, fix the
  other and block on that one with the evidence.

## Implementation outline

All code is in `crates/farhelm-supervisor/src/`. No protocol change, no new stored state, no helm or desktop change.

**Where it goes wrong.** `restart_direct_session` in `service/core/direct_agents.rs` takes the transcript from the
session's runtime (`restart_carry`). After a failed start whose sweep could not be confirmed,
`publish_ambiguous_direct_restart` leaves the session without a runtime. The next Restart then finds nothing to carry.
`settle_earlier_agent_hosts` still finds and holds a connection to the old host, and `end_earlier_agent_hosts` ends it.

**Reading the old host.** Between settling and ending:

- Do this only when the session's current launch was never confirmed, which is when its row has no address (R-HSF8C),
  and it has no runtime or one that never adopted its host and has no transcript. Don't test for `Launching`: a Stop
  after an undo that could not be saved records an exit and still leaves the address empty. Take the settled host with
  the newest generation. Settling has stopped nothing yet, so a refusal here leaves everything as it was.
- Read it over its kept connection (`hosts/agent_client.rs`: `info`, `start_read`, `next_event`), after its child has
  been pinned, with a time limit. Send no input and store no checkpoint. Then drop the connection, so that nothing holds
  an unread stream through the new start. Keep the host's process identity from it.
- The replay in `serve` in `direct_agent/runtime.rs` restores a core from the stored checkpoint and applies the output
  after it. Share only those two steps: restoring the core and reconciling it with the host's `Info`, and applying one
  event. The wakes, close checks, lost-input warnings and `after_supervisor_restart` stay in `serve`. Stop where `serve`
  stops, when the core has caught up or is deferred. A deferred core waits for messages to be sent, which this read
  never does, so waiting for it would refuse every Restart for good. Read the result with `Core::carried_run`. Which
  agent it is comes from the session's own launch, through the existing dispatch.
- The result goes through `restart_carry` with `recordable` answering no, whose existing refusal names the saved
  conversation and applies only to a Restart that names none. Messages the session's own runtime still held are named as
  well.
- Leave that host out of `end_earlier_agent_hosts`. Its agent is still swept with the others before the start. After the
  new host is published, end the old one with `end_agent_host_adopted` and the kept process identity, and remove its
  record, as is done for the host of a replaced runtime. An end that is not confirmed is logged and leaves both to the
  next Restart or Delete. If the new start fails, the host and its record stay for the next Restart.

A runtime dropped after an uncheckpointed `/clear` carries nothing, as R-BWGME says, and that stays.

**When the undo cannot be saved.** `restore_after_failed_direct_restart` only logs an error from `store.abort_relaunch`,
and the closed runtime stays in place, so every later action is refused. Tell the two failures apart. "The row is gone"
stays as it is. On an error, return it, so that `restart_direct_session` adds it to its reply and publishes through
`publish_ambiguous_direct_restart`. That function already publishes what the store then holds (the claimed generation,
its launch and scope, `Launching`) with a runtime on a given socket. Replace its `child` parameter with a `KnownRun`,
and pass the old runtime's socket and `known_run()`. Without an old runtime there is nothing to reopen.
`reopen_previous_runtime` does not change. A terminal session's failed Restart in `service/core.rs` already publishes
`Launching` in this case.

After a Restart with, the row holds the new launch and no model or effort choices, but the old run's checkpoint still
names its own. The runtime must not save them there. Start it with `committed_config_overrides` set to the pair in
`known_run()`, so that `commit_direct_config_overrides` treats it as handled, also after the runtime adopts the old host
and reads the same pair again. After a plain Restart the row still has the pair, so nothing is lost.

**Marked Replace.** `check_bulk_replace` in `service/core.rs` compares the conversation in `DirectAgentHandle::reading`
with the saved one. `retire` already keeps the last conversation in the status it publishes. Two gaps are left: a core
dropped in `serve` while catching up never published one, and `KnownRun`, which carries facts to a reopened runtime,
leaves it out on purpose. Keep one value in the runtime's shared state for these two. Take it from the core's status,
which withholds a cleared conversation no checkpoint holds, never from `carried_run`. Never overwrite it with nothing.
`known_run` hands it on, and `reading` falls back to it. The existing check then refuses. Give the case where the agent
named a conversation the row lacks its own words, because trying again may never help: "The original session has a
conversation Farhelm hasn't saved, so it wasn't replaced. Try again, or use the session's own Replace to start over
without it." The other refusals of `check_bulk_replace` keep their words.

**Out of scope:** unsent messages beyond naming them as today (another plan), terminal sessions, a host that died with
its transcript (after a reboot, say), and reading more than one old host.

## Pull requests

1. **`plan/failed-restart-keeps-conversation/01-carry-from-old-host`**,
   `fix(supervisor): keep the chat history after a failed restart`
   - Finding: `trailing-ambiguous-restart-loses-transcript.md`.
   - Sharing the restore and event steps, reading the newest settled host, and ending it only after the new one runs.
   - Rules: R-BQ832, R-RZ3CE, R-KTME5, R-NKQG2, R-817Q5, R-E956A, R-5S878, R-KZ016, R-8Y3CF, R-BPTZ2, R-05KGH.
   - Tests in `service/core/tests/direct_agents.rs`, extending
     `a_failed_restart_whose_sweep_fails_keeps_the_replacement_and_says_why` and its helper: the next Restart carries
     the transcript, including output after the last checkpoint; a second failed start keeps it; so does a supervisor
     restart in between; a host in another conversation is refused with nothing stopped, and a Restart with naming the
     saved conversation then succeeds; a host whose core is deferred is carried, not refused; reading leaves the host's
     input position and checkpoint number as they were; an unreadable checkpoint is refused with its host left running,
     and Delete then removes the session; a session whose last run was confirmed does not read an older host that is
     still recorded. `a_restart_with_no_runtime_settles_the_rows_own_launch_first` and the runtime's adoption tests stay
     as they are.
2. **`plan/failed-restart-keeps-conversation/02-undo-not-saved`**,
   `fix(supervisor): keep a session usable when undoing a restart fails`
   - Finding: `refused-restart-undo-wedges-session.md`.
   - Rules: R-DCCV6, R-BQ832, R-C0AHZ, R-KMFRF, R-K32D7.
   - Test in the same file: a start fails and a database trigger refuses the undo's write, as existing tests there do;
     the session attaches with its transcript, the reply names both errors, Stop works, and once writes succeed a later
     Restart carries the conversation. One more pass restarts the supervisor after the failed undo: the session has no
     runtime then, and Restart carries the conversation from the old host. The same with a Stop between the failed undo
     and the supervisor restart. A Restart with a different model, whose undo is refused, leaves the row's model and
     effort choices empty after the ticker has run.
3. **`plan/failed-restart-keeps-conversation/03-bulk-unsaved-conversation`**,
   `fix(supervisor): refuse a bulk replace over an unsaved conversation`
   - Finding: `trailing-bulk-replace-loses-unpublished-conversation.md`.
   - Rules: none change (R-M429Y and R-CH7N8 already require it). The comment on `KnownRun` that explains the omission
     is corrected.
   - Tests: beside `bulk_replace_refuses_an_ended_run_whose_conversation_was_never_recorded`, the same for a session
     reopened after a failed Delete. In `direct_agent/runtime/tests.rs`, a host lost while catching up leaves its
     conversation in the reading but not in the published status. Both refusals show the new words, which get the
     user-facing text review. A run that named none is still replaced.

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request that settles or changes a rule below by the maintainer's decision also adds one dated entry to that
rule's `HISTORY.md` under `spec-lore/`: the rule IDs, what the maintainer decided and on which date, and the triage
outcome as the source. The date is 2026-12-24 unless this file gives another. Where the history already records a
confirmation or a choice this replaces, the entry says so (R-SMCM7, R-4DGJ9).

### Must honor

- R-0GZCQ (`CONTRACT/global.md`): every refusal and failed undo shows an error the user can act on.
- R-S4PS3 (`CONTRACT/global.md`): a broken host may cost availability, never other hosts' data.
- R-ZHVGQ, R-2AHS7, R-TK73X (`CONTRACT/sessions-restart.md`): when Restart asks, the check at the moment of the restart,
  and what a carried transcript looks like.
- R-XJFA6, R-5CAC5 (`CONTRACT/durability-and-upgrades.md`): two rare faults together may be accepted; lasting damage is
  not.
- R-6EZDQ, R-A2RY0 (`CONTRACT/process-cleanup.md`): Restart reaps the old agent's processes before the new start, and
  fails visibly when it cannot confirm that.
- R-VVYHG, R-ATSYP (`CONTRACT/direct-agents.md`): the transcript stays in memory only; the prompt queue.
- R-RXD4A (`CONTRACT/sessions-lifecycle.md`) and R-ZRWZT (`crates/farhelm-supervisor/src/store/CONTRACT.md`): Restart
  with clears the model and effort choices.
- R-HSF8C (`crates/farhelm-supervisor/src/store/CONTRACT.md`): an empty address means the launch was not confirmed.
- R-Y0HXW (`CONTRACT/sessions-lifecycle.md`): Stop is refused on an unconfirmed launch that nothing reads. After PR 2's
  failed undo a runtime reads the previous host, so Stop works; after a supervisor restart it is refused.
- R-RG0ME (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`): a named Restart with goes ahead, transcript
  included.
- R-FYA95, R-JTD92, R-2ABHP (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`): Delete ends a host tagged for
  this session; Stop refuses an unconfirmed launch nothing reads.
- R-HADPJ, R-AE47K, R-BWGME, R-ACCKR, R-650Q4, R-PS4ZX (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`):
  unreadable and older checkpoints, what a clear leaves, naming undelivered prompts, no input sent while reading, and
  output that waits for room.
- R-1PMHJ, R-K32D7 (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): who may contact a host, that no earlier
  launch's host is adopted at startup, and which conversations are saved.
- R-K6QFQ, R-6JZWR (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`): one owning connection per host, and a new one
  takes the host over.
- R-KQHJK (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`): sweeps root at the host's pinned child.
- R-SQ6T4, R-ZWW0Y, R-HQJ57 (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`): launch records and
  leftover hosts; a direct agent's row gets no fallback to an earlier launch.
- R-M429Y (`crates/farhelm-proto/CONTRACT.md`) and R-CH7N8 (`CONTRACT/session-list.md`): a marked Replace refuses a
  source that can resume or cannot be verified. PR 3 makes the code comply.
- R-7NVTN, R-48XTJ (`INTERNALS.md`): no new start-up sweep; no per-agent branches in shared code.

### Must change

- **R-BQ832** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), PRs 1 and 2.
  - Current (1): "Such a Restart has no run to carry a transcript from, so settling that host takes nothing it would
    keep, and no status that reads as working, so it asks no consent to stop that agent"
  - Planned (1), PR 1: "Such a Restart has no status that reads as working, so it asks no consent to stop that agent"
  - Current (2): "A runtime whose host is gone carries no transcript
    (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, R-KTME5), only the prompts its dropped core
    still held"
  - Planned (2), PR 1: "A runtime whose host is gone has no transcript of its own to carry, only the prompts its dropped
    core still held". A new paragraph follows the one on settling: "When the row's launch was never confirmed (it has no
    address, R-HSF8C, whatever outcome a later Stop recorded), there is no runtime or one that never adopted its host,
    and another recorded host is settled, Restart reads the newest such host's checkpoint and the output after it over
    the kept connection, before anything stops. It sends the host no input, stores no checkpoint, and drops the
    connection after reading. It carries that transcript, and names the prompts waiting there besides any the runtime
    still held. Output that waits for room (R-PS4ZX) is not waited for: what was read up to there is carried. A Restart
    that names no conversation is refused when that host is in another one than it would resume, and the refusal names
    the saved conversation as the one to name; a Restart that names one goes ahead (R-RG0ME). If the host cannot be read
    in time, Restart is refused, saying to try again. An unreadable checkpoint is refused with its host untouched
    (R-HADPJ), and the refusal names Delete, and updating Farhelm when a newer one wrote it. A clear whose unsaved
    conversation went with its host still carries nothing."
  - Current (3): "Only once the sweep is confirmed is each settled host shut down over its kept connection, and its
    record, like a gone launch's, removed"
  - Planned (3), PR 1: adds "except the host whose transcript is carried: it ends, and its record goes, only once the
    new host is published, so a failed start leaves it for the next Restart. Its end not being confirmed then is logged
    and leaves both to the next Restart or Delete (R-5S878)".
  - Current (4): "Only a definitive failure, no new host left and the sweep confirmed
    (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`, R-C0AHZ), restores the previous run, whose host goes back
    with a fresh runtime under the claimed generation"
  - Planned (4), PR 2: adds, after the sentence that begins "Otherwise the session stays on the new generation" and ends
    "the Restart's error names what could not be confirmed", "If the failure is definitive but the store refuses to
    restore the previous run, the session stays on the claimed generation as launching, with the fresh runtime on the
    previous host all the same, and the Restart's error says the undo was not saved. After a Restart with, that runtime
    does not save the model and effort choices the previous run already had, since the row keeps the replacement launch
    (R-ZRWZT). A supervisor that starts later has no address to follow and starts no runtime (R-HQJ57): the session then
    cannot be opened or stopped (it lists as unknown, or as exited if it was stopped before), and the next Restart
    settles and reads the previous host as above."
  - Planned summary, PR 1: "starts a fresh host carrying the transcript, conversation" becomes "starts a fresh host
    carrying the transcript (after an unconfirmed launch with none in the runtime, the newest settled host's),
    conversation".
  - Follows from the settled decision; the ledger names the rule.
- **R-RZ3CE** (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`), PR 1.
  - Current: "Nothing reads that host, and a Restart with no runtime carries no transcript, so settling it takes nothing
    the Restart would keep."
  - Planned: "Nothing else reads that host, so Restart reads the transcript it would carry from the newest settled host
    before ending it (R-BQ832)."
  - Follows from the settled decision.
- **R-KTME5** (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`), PR 1.
  - Current: "A directly integrated agent's Restart carries a transcript only from a runtime that has adopted its host:
    with the host gone or never adopted, the new agent host starts with no carried transcript and no separator, only a
    warning for each prompt a runtime here still held when the host went (…, R-ACCKR). Prompts held only by a host this
    supervisor never adopted (after a reboot, say) go with that host, unnamed."
  - Planned: "A directly integrated agent's Restart carries a transcript from a runtime that has adopted its host, or
    else, when its launch was never confirmed, from the newest recorded host still running, which it reads before ending
    it (R-BQ832). With neither, the new agent host starts with no carried transcript and no separator, only a warning
    for each prompt a runtime here still held when the host went (…, R-ACCKR). Prompts held only by a host that is gone
    and that this supervisor never adopted (after a reboot, say) go with that host, unnamed."
  - Current summary: "Beyond R-8Y3CF, only a running runtime gives a seed: a session whose host ended while the
    supervisor ran, or with no old runtime, restarts with an empty terminal."
  - Planned summary: "Beyond R-8Y3CF, only a running runtime gives a terminal's seed: a terminal session whose host
    ended while the supervisor ran, or with no old runtime, restarts with an empty terminal. A directly integrated
    agent's transcript can also come, after an unconfirmed launch, from the newest recorded host still running
    (R-BQ832)." Title: "Only a running runtime gives a terminal seed".
  - Follows from the settled decision.
- **R-NKQG2** (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`), PR 1.
  - Current summary: "After a Restart that failed ambiguously in a running supervisor, the next Restart from it starts
    empty while the old host, with the history, runs on until superseded or deleted."
  - Planned summary: "After a terminal agent's Restart that failed ambiguously in a running supervisor, the next Restart
    from it starts empty while the old host, with the history, runs on until superseded or deleted; a directly
    integrated agent's next Restart reads the old host first (R-BQ832)." The detail adds "A directly integrated agent's
    session holds no runtime then, or one on the new host when that host may remain."
  - Follows from the settled decision.
- **R-817Q5** (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`), PR 1.
  - Current detail: "it copies the transcript from its runtime's state before it stops the agent, so a supervisor stop
    cannot interrupt a read in progress."
  - Planned: adds "When it reads one from a settled host instead (R-BQ832), that also comes before anything stops, so an
    interrupted read leaves every host and record as it was."
  - Follows from the settled decision.
- **R-E956A** (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`), PR 1.
  - Current summary: "direct agents copy their runtime's transcript before stopping with no wait (detail)." Current
    detail: "A directly integrated agent's Restart instead copies its runtime's transcript before the stop and waits for
    nothing (R-KTME5)."
  - Planned: the summary says "direct agents copy their runtime's transcript before stopping with no wait, or read the
    newest settled host's within a time limit (R-BQ832)." The detail adds "After an unconfirmed launch with none to
    copy, it reads the newest settled host's before the stop, within a time limit (R-BQ832)."
  - Follows from the settled decision.
- **R-5S878** (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`), PR 1.
  - Current detail: "The old host is ended through its runtime's `Shutdown`, else by the verified signal to the process
    the runtime adopted."
  - Planned: adds "A host whose transcript Restart read has no runtime (R-BQ832): it is shut down over a new connection
    that checks its tag again, else by the verified signal to the process it was read from."
  - Follows from the settled decision.
- **R-KZ016** (`CONTRACT/sessions-restart.md`), PR 1.
  - Current summary: "If the new terminal does not start, a failed start Farhelm confirms has ended keeps the previous
    terminal for another Restart; an unconfirmed one leaves the session with no terminal." Current detail: "A session
    left with no terminal starts an empty one at its next Restart."
  - Planned summary: adds "; a directly integrated agent's next Restart still brings the old conversation back
    (detail)". The detail adds "After a directly integrated agent's failed Restart, the next one shows the old
    conversation while the process holding it runs. If Farhelm can't read it, Restart is refused with nothing stopped,
    saying what to do, rather than start without it."
  - Follows from the settled decision.
- **R-8Y3CF** (`CONTRACT/sessions-restart.md`), PR 1.
  - Current summary: "Restart starts with an empty terminal when the old scrollback cannot be read or copied, or when
    the old terminal is gone."
  - Planned summary: adds "; a directly integrated agent's Restart is refused instead while its old conversation is
    still there but cannot be read (R-KZ016)". The detail adds that sentence too.
  - Follows from the settled decision.
- **R-BPTZ2** (`CONTRACT/sessions-restart.md`), PR 1.
  - Current detail: "that is a mismatch, and an unnamed Restart refuses it, to try again shortly (the supervisor's
    direct-agent rules)."
  - Planned: adds "When the transcript comes from the host of an earlier failed Restart, that refusal names the saved
    conversation instead, since nothing will record the other one." The summary stays.
  - Follows from the settled decision.
- **R-KMFRF** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), PR 2.
  - Current detail: "after a Restart that failed definitively, the row keeps the generation it claimed while its address
    names the previous host (R-BQ832), as terminal rows adopt such a host."
  - Planned: adds "When that undo could not be saved, the row has no address, and the running supervisor's runtime reads
    the previous host all the same (R-BQ832)."
  - Follows from the settled decision.
- **R-05KGH** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), PR 1.
  - Current detail: "a Restart then carries no transcript"
  - Planned: "a Restart then has no transcript to carry from this runtime"
  - Follows from the settled decision, as R-KTME5 does.
- **R-K32D7** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), PR 2.
  - Current detail: "A new launch's runtime never gets it."
  - Planned: adds "After a Restart with whose undo could not be saved, the pair the previous run already had is not
    written, before or after the runtime adopts the previous host, since the row keeps the replacement launch
    (R-BQ832)." The summary stays.
  - Follows from the settled decision and R-ZRWZT.
- **R-DCCV6** (`CONTRACT/global.md`), PR 2.
  - Current detail: "Do not add complexity to recover from or bound those problems solely to keep the affected host
    making progress; the outcomes are accepted, not defects. A full disk is included, and accepted outcomes include
    losing durable state, such as a Resume offer whose restoration after a failed Restart with also fails."
  - Planned: adds "One case is not accepted: when a directly integrated agent's Restart fails and undoing it cannot be
    saved, the session keeps its old conversation, can still be opened while that supervisor runs, and can be stopped
    and restarted once the database accepts writes again. If the supervisor restarts first, the session can no longer be
    opened or stopped, only restarted, replaced or deleted, and that Restart still brings the conversation back
    (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832)."
  - Planned summary: "with no recovery machinery added" becomes "with no recovery machinery added (one exception in
    detail: a directly integrated agent's failed Restart whose undo cannot be saved)".
  - The exception is the maintainer's decision: `TRIAGE_OUTCOMES.md`, `refused-restart-undo-wedges-session.md`,
    2026-12-24, which names this rule. Its limits are those of the acceptance criteria, which the maintainer accepted on
    the planning page on 2026-12-24.
- **R-C0AHZ** (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`), PR 2.
  - Current summary: "Only a definitive relaunch failure (nothing outside the database left running) restores the
    previous launch; every other outcome keeps the replacement."
  - Planned: the summary stays. The detail adds "A definitive failure whose undo the database refuses also keeps the
    replacement as launching; a directly integrated agent's session then still reads its previous host (R-BQ832)."
  - Follows from the settled decision.

Each rule's `enforced_by` list gains the PR's new tests.

### Concern answers

- R-3BX7G (supervisor wire): no. Refusals use existing error kinds, and no message changes.
- R-6D400 (terminal and agent host wire): no change to the format. The supervisor uses existing requests (info, read,
  shutdown) at a new moment. Contracts to read: `crates/agent-host/CONTRACT.md`,
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md`.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no new or changed format. Launch records and hosts already kept after a failed restart are
  now read, and one stays recorded longer. The old run's model and effort choices are kept out of the new launch's row.
  Contracts: `CONTRACT/durability-and-upgrades.md` and `crates/farhelm-supervisor/src/store/CONTRACT.md` (R-ZRWZT).
- R-QMPWJ (running sessions): yes. A host started by an older Farhelm may hold the checkpoint that is read. Older
  formats stay readable (R-AE47K), and a newer or damaged one is refused with the host left running (R-HADPJ).
  Contracts: the running-sessions shared contract, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no.
- What survives a restart: yes, in effect. After a failed restart, the next Restart can carry the conversation after
  Farhelm on that host restarts, from the host and record that already survive. The session cannot be opened or stopped
  before that Restart. Contract: `CONTRACT/durability-and-upgrades.md`.
- Installer, updater, bundle or release site: no.
- Commands agents are taught, or what an agent sees: no.
- Outbound connection, credential, trust decision or destructive action: yes. Restart ends an old agent host later than
  before, and a marked Replace refuses more. Neither ends anything new. Contracts: `CONTRACT/process-cleanup.md`,
  `CONTRACT/sessions-restart.md`.
- A branch per harness or provider outside its place: no. The agent's kind goes through the existing dispatch.

### Routing

- `scripts/spec-for crates/farhelm-supervisor/src/service/core/direct_agents.rs crates/farhelm-supervisor/src/service/core.rs crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/hosts/agent_client.rs crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`
- `scripts/spec-for --part sessions-restart`
- `scripts/spec-for --part direct-agents`
- `scripts/spec-for --part sessions-lifecycle`
- `scripts/spec-for --part durability-and-upgrades`
- `scripts/spec-for --part process-cleanup`
- `scripts/spec-for --part session-list`

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 994aba).
>
> ### What is done
>
> This plan makes three problems in Farhelm's chat view (Antigravity (Farhelm) sessions) go away: a failed Restart could
> lose the old conversation, a failed Restart that also couldn't be saved left a session nobody could open, stop or
> restart, and Restart/Replace on several marked sessions could start over a session whose conversation Farhelm hadn't
> saved yet. On 2026-12-24 you decided that a failed restart keeps the old conversation.
>
> All of it is built, in three draft pull requests: [#6140](https://github.com/scode/farhelm/pull/6140/changes),
> [#6154](https://github.com/scode/farhelm/pull/6154/changes) and
> [#6163](https://github.com/scode/farhelm/pull/6163/changes). The tests pass, and the code reviews and the
> spec-compliance review are finished. The delivery report is written.
>
> ### What is missing
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account. So nobody but the author has reviewed the new
> messages below for wording, except where noted.
>
> - On a session's row, after Restart/Replace on marked sessions left it alone (this one was approved with the plan):
>   "The original session has a conversation Farhelm hasn't saved, so it wasn't replaced. Try again, or use the
>   session's own Replace to start over without it."
> - In the same place, when the agent's process ended too early to tell: "The original session's agent ended before
>   Farhelm had read all of its output, so Farhelm can't tell whether the session can resume. Use the session's own
>   Replace to start over."
> - When Restart can't read the old conversation: "the agent host holding this session's conversation could not be read
>   (it did not finish within 10 seconds), so nothing was restarted; try again". The part in parentheses varies.
> - Added to a failed Restart's error when undoing it couldn't be saved: "and undoing the restart could not be saved
>   (the reason); restart the session again once Farhelm can save on this machine".
>
> ### The question
>
> How should the wording review be settled?
>
> 1. **Sign in to Antigravity on the machine that runs the plans, then answer that it is done.** The next agent to take
>    this plan runs the review, applies what it finds and delivers. This costs you one sign-in, which later plans with
>    new on-screen text on that machine will use too.
> 2. **Accept the wording as it is above, for this plan only.** The next agent delivers without the review, and the
>    report says so. The risk is limited to clumsy wording in four rare error messages, which can be changed later.
>    "Agent host" in the third one is a term users may not know, though older messages already use it.
>
> Recommendation: the first, because later plans need that sign-in too. If it can't happen for a while, the second is
> reasonable, because the fixes prevent lost conversations and shouldn't wait long for wording.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The wording review is done, so nobody has to sign in for this plan, and nothing is waived.** The landing monitor's
machine is signed in to Antigravity. The monitor ran the review there as `.agents/user-facing-text-review.md` requires:
on `gemini-4-neon` at `high` effort, over the whole stack as pushed (`d2fbecbdb..3eb13ec51`, #6140, #6154 and #6163).
Its findings follow. Treat them like the findings of a review you ran yourself: take what is right, keep the meaning,
and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- Change words only. Which errors are refusals, which can be tried again, and what a caller gets as the kind of error
  must stay as they are. Where a sentence is also used elsewhere, check that the new words fit there too.
- Where a test, a rule or a changelog draft quotes a sentence you change, change it too. The rules' meaning stays as it
  is.

### Findings

1. Restart when the old conversation can't be read (`crates/farhelm-supervisor/src/service/core/direct_agents.rs`).
   - Before: "the agent host holding this session's conversation could not be read ({why}), so nothing was restarted;
     try again"
   - After: "Farhelm couldn't read this session's conversation history ({why}), so nothing was restarted. Try again."
   - Why: users know a host as a machine, so "agent host" sounds as if the remote machine had failed.
2. One reason in those parentheses (`crates/farhelm-supervisor/src/direct_agent/runtime.rs`).
   - Before: "the host went away"
   - After: "the process holding it ended"
   - Why: the same confusion with a machine.
3. Another reason in those parentheses (same file).
   - Before: "it did not finish within {} seconds"
   - After: "timed out after {} seconds"
   - Why: "it" is unclear.
4. A Restart that failed, and whose undoing couldn't be saved either
   (`crates/farhelm-supervisor/src/service/core/direct_agents.rs`).
   - Before, as the user sees it: "starting the restarted agent's host: and undoing the restart could not be saved (the
     reason); restart the session again once Farhelm can save on this machine: (the first error)"
   - After: "Farhelm couldn't start the agent again (the first error) and couldn't save that the restart was undone (the
     reason). Restart the session again once Farhelm can save on this host."
   - Why: the pieces are joined in the wrong order, so the sentence starts with "and" after a colon, and the first error
     stands behind the advice. This needs the message to be put together in one place instead of wrapped twice. Keep the
     kind of the first error, and keep both reasons in what is logged.
5. A Restart that can't read the session from Farhelm's database (same file).
   - Before: "reading whether this session's last launch was confirmed"
   - After: "reading this session's saved state"
   - Why: "confirmed" here is an internal term.

The two sentences for Restart and Replace on marked sessions need no change. The first is the one approved with the
plan.
