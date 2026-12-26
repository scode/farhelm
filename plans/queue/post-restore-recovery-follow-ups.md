# Recovery after a restored backup: follow-ups

NOTE: This is a plan for an unattended run, not a spec. The module spec tree is authoritative over it, except where this
file carries a rule edit as an explicit step (`## Spec compliance`, "Must change").

You are the executing agent. This file is your goal, and you have no other context from its planning.

## Goal

When someone puts back an older copy of a host's Farhelm database, or the host's folder of past launches cannot be read,
Farhelm has to work out which agents still run and what it may do to them. An earlier plan,
`restored-backup-keeps-newer-work`, made that safe. This plan finishes four things its review left open:

1. An OMP session whose conversation reporter Farhelm cannot verify says so, instead of blaming an older version.
2. A Restart never reuses a launch number that a leftover file on disk already has.
3. A chat agent (a directly integrated one) found after a restored backup is taken over from the check that found it.
   The backup's old status goes away at once, and the real one appears without restarting the background service.
4. An unreadable past-launches folder no longer turns every session on the host unknown. Running agents that Farhelm
   reaches keep working, the others recover on their own once the folder can be read, and Restart asks before it stops a
   chat agent that Farhelm had lost track of and that turns out to be working.

The work is five PRs. The first three are small, the fourth is medium, and the fifth is the largest and riskiest: it
recovers sessions and tabs inside a running supervisor beside whatever the user is doing. Nothing here changes the wire
protocol version, a database schema, a host process or the layout of the app.

### Acceptance criteria

- **Unverified OMP reporter.** A launch with no recorded reporter gets a notice that says Farhelm cannot verify the
  reporter and names no version. The older-version wording appears only for a recorded reporter that is not the current
  one. Restart and **Replace with…** guidance stays. There is still one notice per launch.
- **Launch numbers.** A Restart's new number is higher than the row's own and than that of every launch file of the
  session left on disk (tab records aside). A refused Restart leaves the session's current run and status as they were.
  Numbers stay sequential.
- **Chat agents found after a restore.** Startup probes the found host once. The session lists as unknown at once, also
  over a cached "exited", and shows the real status once the agent answers, with no supervisor restart.
- **Restart of a recovered chat agent.** Without consent, a Restart that finds the agent working stops nothing, keeps
  viewers attached, and leaves the session connected and listed as working, so that the next Restart asks. An idle,
  waiting or ended agent restarts unasked, as before.
- **Unreadable past-launches folder at startup.** Sessions whose agents are reached and still run stay usable. The
  others are unknown while the folder stays unreadable, and recover, tabs included, once it can be read.
- **Nothing is taken over or ended by mistake.** Recovery never connects to an agent, tab or host that a runtime already
  drives, installs nothing after an orderly stop has begun, and runs no start-up sweep.
- **The two weak tests** check Stop and Restart refusals too, and prove that the intended refusal step ran.
- **Undone Restarts.** A Restart that had found a newer launch's agent host and then failed does not lose that newer
  conversation, also after a supervisor restart.
- Every rule edit under `## Spec compliance`, "Must change", is made in the PR named there, and all four `TODO.md`
  entries are gone.

## Where to run

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains your working directory (a `.git` file counts as well as a `.git` directory). Never try an enclosing checkout
after the nearest one fails. Your first action is to confirm that one of that checkout's remotes points at
`scode/farhelm` (an SSH and an HTTPS URL both count). If none does, stop before the resume protocol, write nothing, a
log included, and report that the goal has to be started from a checkout of the project.

Every project path in this file is relative to the root of that checkout. Module paths that start with `service/`,
`direct_agent/`, `store/`, `hosts/`, or that name a bare file such as `direct_agents.rs`, are under
`crates/farhelm-supervisor/src/`, or under `crates/farhelm-supervisor/src/service/core/` where a file of that name
lives.

## Resume protocol

Follow `plans/.agents/executing.md`, "Executing one plan", for the claim, the base, the resume check, pushes, blocking,
delivery and the close. The working log is `log.md` in the directory that
`cargo xtask records path plan/post-restore-recovery-follow-ups` prints, once you hold the plan's claim
(`plans/.agents/outside-files.md`, "Files outside the repository"). It is never a file beside the checkout. Resolve that
path at run time, then invoke the `agent-resumeable` skill with it.

If the log exists, read all of it and resume where the last session left off. Check it against version control and the
open `plan/post-restore-recovery-follow-ups/*` PRs, and trust GitHub over the log for what was pushed. If it does not
exist, this is a fresh start. After a compaction, re-read the files `plans/AGENTS.md` names for an executor before your
next action.

## Depends on

`keep-typed-messages.md` has to be on `main` before this plan starts. It rewrites how a chat agent's Restart reads the
old agent's conversation (`CarriedRun`, `KnownRun`, `read_host_run`), and it removes Restart's refusal while a `/clear`
holds prompts (`clear_holds_refusal`, `clear_holds_restart`, `clear_holds_prompts`), a part of R-BQ832.

NOTE: This plan was written before that landed, from `main` at `b24bb245b`. Code names, rule text and test names below
are from then. Read each as it stands when you get there. A rule whose wording moved keeps its other clauses, and the
edit planned here is applied to the new wording. If a name is gone, find what does its job now. PR 4 uses the shared
consent guard (`restart_may_close`) with whatever it then checks.

Other plans edit some of the same rules and are not prerequisites: `direct-agent-codex`,
`bulk-action-prompts-and-marks`, `durable-launch-records-and-force-delete` and `close-and-delete-frozen-shell-tabs`. If
one of them is already in your base, work from its text. In particular, `bulk-action-prompts-and-marks` makes Replace
ask as well for a status that is no longer known, and its R-CR7XB text counts the causes. If it is there, keep the full
list of causes, and let Replace's question cover the two causes this plan adds, since both rest on the same flag.

## How to work

### Execution mode: no-workhorse

The maintainer chose this mode explicitly.

- Send no unit of your own decomposition to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active when you
  start, this file is the maintainer's instruction to stop it.
- Sub-agents at your own model and effort are fine. Consider them when they would finish the work sooner at the same
  quality. Concurrent agents that could conflict may use separate worktrees or jj workspaces, placed as
  `.agents/machine.md` says, and you merge the results. You own the stack and every PR.
- Launch a sub-agent natively where you can, with model and effort set explicitly, and otherwise through the
  `scode-harness-shellout` skill.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from any limit on
delegation here. None goes through galaxy-brain:

- the resume check (`plans/.agents/executing.md`, "Executing one plan", step 7);
- the cold read of a Blocked question (step 10) and of the delivery report (step 11);
- the spec-compliance review (steps 8 and 11), on your own model, one per shard when the routing is split;
- the final user-facing text review (step 11), which is fixed to `gemini-4-neon` at `high` effort via Antigravity.

The review gate below keeps the model and effort it demands. Scope reassessment runs at your own model and effort.

### Resource watchdog

Mandatory. Start it right after the resume protocol and before the first delegation or large build, and keep it running
until the plan closes. Unattended runs fill disks and run out of memory, and the only sign is then a dead session.

Use the watchdog that ships with the `scode-build-goal` skill, `scripts/watchdog` beside that skill's `SKILL.md`. Find
the skill at run time and resolve symlinks, so that every harness uses the same file. Write no watchdog of your own. The
script's module docs describe each subcommand's output.

- **Status file.** `farhelm-plan-post-restore-recovery-follow-ups-watchdog.json` in the parent directory of the
  executing checkout, found as `scode-build-goal`, "Placing the files", derives it. Never put it in the plan record's
  directory. Resolve it to an absolute path when you start.
- **What it watches.** Pass each as `--path` to `sample`: the checkout's root, the home directory, the system temp
  directory, the directory that holds the status file, your own scratch directory, and any worktree or build directory
  on another filesystem that you create later (restart the sampler with it added). The interval is 60 seconds. Keep the
  script's default alert levels: a filesystem under 5 GiB free (or under a quarter of its size, if smaller than 20 GiB),
  or under 10% free while also under 20 GiB; memory, any cgroup limit included, under 10% available while also under 4
  GiB.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout of 30 minutes.
  Every line either prints is a notification. When one is re-armed or restarted, stop the other and arm both again,
  observer first, then run `check`. An expiry notice is routine. A monitor that exits is a monitoring failure.
- **Codex.** Arm `watchdog observe --status <file> --exit-on-event`, then the sampler, as two runs through the
  `skillette-codex-wake-on-exit` mechanism (load `skillette` and follow that entry), then run `check` and keep working.
  The observer exits with status 10 on the first event or on a stale heartbeat: acknowledge it, arm a fresh one, run
  `check`, and act. After a `STALE`, also stop the hung sampler through its handle, act on any alert in its
  `stdout.log`, and arm a new one.
- **Verification, in each session, before the real monitors.** On throwaway status files in your scratch directory with
  `--interval 5`, run the same way as the real ones: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler
  killed through the `pid` in its status file is reported as an exit; and a sampler with `--stall-after 2`, watched by
  an observer armed first, gives `STALE` within two intervals of the sample it missed. Then stop them.
- **Fallback.** If the harness has neither mechanism, or verification fails, say so in the log, run the sampler as a
  plain background process, and rely on `check`. Do not poll the file on a timer or lengthen the interval. Without
  `deno` there is no watchdog, which counts as a dead monitor: launches wait until it is installed.
- **Acting on it.** Run `watchdog check --status <file>` before every delegate and every large build or test run, and at
  natural boundaries. On a shortage (`ALERT`, `WORSE`, or `check` reporting one), launch nothing new, remove worktrees
  and build caches this run owns, wait for or stop the delegate most likely responsible, and go on once `check` passes.
  If nothing you own can free enough, log a blocker and follow `plans/.agents/executing.md` for a disk alert that cannot
  be cleared. On a monitoring failure (`STALE`, `ERROR`, an exit, an unreadable source), pause launches, stop a hung
  sampler before starting another so that two never write the same file, and restore monitoring. A sampler that dies
  again before its first sample is logged as a blocker and not retried before the next boundary. `RECOVERED` and `FRESH`
  need only the `check`.
- **Lifecycle.** Log the monitor handles, the status file, the watched paths and the delivery mechanism, and carry them
  in every handoff note. If the heartbeat is fresh when a session starts, an earlier session's monitors still run: stop
  them through the logged handles, or else through the `pid` in the status file, before starting your own. Ignore
  callbacks from runs you did not arm. A resumed session runs `check` before its first launch. Stop your monitors at the
  close (`plans/.agents/executing.md`, step 12).

### Pull requests

- Use the `jjstack` skill for one linear stack. Bookmarks are `plan/post-restore-recovery-follow-ups/<nn>-<short-name>`,
  with the names given under "The PRs".
- PRs stay drafts. Never mark one ready and never merge one: the landing monitor does that.
- The base is the one `plans/.agents/executing.md`, "Executing one plan", step 6, sets up: `main@origin`, or this plan's
  own open PRs on a resume, and never another plan's. Do not rebase onto `main@origin` between PRs or before delivery.
  If `main` moves in a way that affects the stack, note it for the report.
- A PR that needs correcting is restructured, not corrected by a later PR. That holds for every open PR of this plan,
  including ones an earlier session made. Code added in one PR and deleted in a later one means the stack is shaped
  wrong.
- Before every push of a bookmark, do what step 9 there says: confirm your claim and push the records first.
- Never edit `plans/`. Never edit `website/src/content/docs/` or `scripts/docs-shots/`. The one docs page a plan may
  touch, `custom-agent-contract.md`, is not affected here. A short factual note in `website/docs-notes.d/` about the
  changed Settings help and Stop's new refusal is optional.
- Commit messages and PR titles, changelog fragments, and the choice and recording of checks follow `AGENTS.md`,
  "Conventional Commits", "Changelog fragments" and "Tests and validation", and the files those name, as they stand when
  you run. All five PRs fix behavior a user can see.
- In a Claude Code session, shell commands follow `AGENTS.md`, "Claude Code shell commands". Slow builds and tests run
  where `plans/.agents/outside-files.md`, "The maintainer's settings", says.

### TODO and review-queue cleanup

The stack's last code PR (PR 5) removes all four covered entries from `TODO.md`, in "Plan follow-ups". Leave them until
then, although earlier PRs finish some of them. They are identified by title under "Covered TODO entries".

No item in `review_feedback_queue/` is cited by these entries, and none is meant to be fixed here. In particular,
`review_feedback_queue/unreadable-terminal-keeps-old-status.md` describes a terminal that stays unreadable for other
reasons, and stays queued. If a PR nevertheless turns out to fix a queued item, that PR removes the item, or narrows it
when the fix is partial (`review_feedback_queue/AGENTS.md`).

### Review gate

Before you finish any PR, have its changes reviewed by one fresh-context agent. The maintainer demands this reviewer:
model **`opus`**, effort **`high`**, no skill, never replaced by another model or effort. Launch it natively or through
`scode-harness-shellout`, which owns the launch mechanics.

The prompt names the root of your checkout, the commit range or bookmark to review, this goal file (its acceptance
criteria, the section on the PR and "Must change"), the scratch file the findings go to, and this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Every PR here changes tests, so also give the reviewer the full text of `.agents/test-authoring.md`, as `AGENTS.md`,
"Tests and validation", requires. For PRs 4 and 5, also name the lock-order table in `service/core.rs` as something to
check the change against.

Fix or answer every finding before you move on, and log the ones you reject with the reason. Finish this gate before you
launch the PR's spec-compliance review (`plans/.agents/executing.md`, step 8), so that code fixes do not invalidate it.

### Decisions

Log each design decision in the working log when you make it, labeled `DECISION`, with the alternatives. The maintainer
later asks for them in order to revisit them, so an unlogged decision is a hidden one.

### Scope reassessment

Before you build a substantial departure from the outline below, have a fresh-context agent at your own model and effort
review it. Examples are a new parser, registry, recovery protocol or compatibility layer, a new mechanism that does the
job of an existing one, or a generalization that is not planned here. Repeated corrective reviews of the same component
also call for it, before another round of repairs. Give the agent the TODO entries and the maintainer's decisions, this
outline, the current diff and the proposed departure: what changed, why it is needed, and which simpler alternative you
ruled out. Name a private findings file, and use this charter in full:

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

A close choice between reuse and duplication that this plan did not foresee is a routine fork when every option stays
within the agreed scope: decide it after the reassessment and log it as `DECISION`. Use an existing review or delegation
checkpoint for this where one can answer the question. Give a sub-agent a bounded unit within the outline. If it finds
that it needs a mechanism not approved here, it leaves that part unbuilt and says so in its report, with its checks and
unfinished work stated honestly.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation: no question, no offer of more work, no menu
of next steps, no approval prompt, no harness question tool, and no turn that ends waiting for a yes. A question asked
there is one that nobody answers. Every fork goes one of two ways.

- **You decide it.** This covers routine implementation choices within the agreed scope. Take the option that best fits
  this plan, its Decisions and the specs, log it as `DECISION`, and carry on. Remove machinery this plan proposed when
  the requested behavior and the repository's rules hold without it.
- **It is a block.** This covers a material widening of scope, a weakened guarantee, required behavior left out, or a
  rule change that needs the maintainer and is not listed here, when no fallback below settles it. Pause only the work
  that depends on it, finish and push what is independent and consistent, and then block per
  `plans/.agents/executing.md`, "Executing one plan", step 10. A review finding or a log entry is never authorization
  for such a change.

Things the maintainer should know, and possible follow-ups, go into the delivery report as statements. If the maintainer
later narrows the scope in a `## Decisions` entry, remove the code and checks that it excludes.

Agreed fallbacks:

- If moving a session to a found agent's launch cannot be recorded, a refused Restart only refuses. Nothing is attached,
  and the next Restart checks again.
- If a session is busy when the folder becomes readable, it waits for the next try.
- A single later host that cannot be read stays out of the recovery, and waits for the next supervisor start as today.
- If PR 2's terminal case (two later launches, see "PR 2") cannot happen in the code as you find it, prove that in the
  log, build the undo exception for chat agents only, and narrow the rule texts that cover both kinds.

### Done criterion

The goal is done when every PR of the stack exists as an open draft and has passed its review gate, together the PRs
meet the acceptance criteria, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Merging
is not your job. Delivering the report (`plans/.agents/executing.md`, steps 11 and 12) is your closing step after that,
not part of the goal.

## Requirements, by source

### Covered TODO entries

These are the maintainer's words from `TODO.md`, "Plan follow-ups". The labels are used only in this file and never go
into the repository; cite an entry by its title there.

- **A. Unverified OMP reporter (PR 1).** "**Reword the OMP post-restore notification when the conversation reporter
  cannot be verified.** Whenever Farhelm has no verification record for the conversation reporter an OMP session started
  with (such as after restoring an older backup or an unrecorded launch), state plainly that Farhelm cannot verify the
  session's conversation reporter and can no longer follow conversation switches instead of blaming an older version —
  keeping the existing Restart and **Replace with…** guidance and reserving the older-version wording for when Farhelm
  actually sees an older reporter. From plan `restored-backup-keeps-newer-work`."
- **B. Unreadable folder and Restart's check (PRs 4 and 5).** "**Narrow unreadable past-launches folder failures,
  recover automatically, ask before Restart stops a working recovered chat agent, and tighten the two weak safety
  tests.** When a host's past-launches folder is unreadable at startup, keep reachable running agents working normally
  instead of turning every session on the host unknown, keep ended or unanswered sessions unknown only while the folder
  stays unreadable, and recheck the folder automatically after startup so unknown sessions recover without a manual
  service restart. Always check live working status inside direct-agent Restart before stopping a recovered, previously
  unknown chat agent and ask first if it is actively working. In the same follow-up, tighten the two weak safety tests
  added in `#6182` (`assert_shows_unread_launch` in `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs`
  and its refusal sibling) so they verify Stop and Restart refusals too (not just Delete) and confirm the intended
  refusal step actually ran. From plan `restored-backup-keeps-newer-work`."
- **C. Verified chat agents (PR 3).** "**Reuse verified post-restore chat agents at startup instead of probing twice and
  keeping stale status.** When startup discovers a newer directly integrated chat agent after a restored backup, pass
  that already-verified host straight through instead of discarding it and probing the same socket a second time, drop
  the backup's old status immediately, show the session as unknown until the newer agent reports its status, and retry
  the connection automatically without requiring a service restart. From plan `restored-backup-keeps-newer-work`."
- **D. Launch numbers (PR 2).** "**Advance each Restart's launch number past any surviving launch files on disk.** When
  Restart starts a new run of a session, choose a launch number higher than the highest number used by any surviving
  launch file left on disk for that session (not only `.host` files), without modifying the session's current run or
  status beforehand. Keep sequential launch numbers rather than switching to random identifiers so upgrade-compatible
  recovery ordering stays intact. From plan `restored-backup-keeps-newer-work`."

The council record behind them is `product-council/decisions/2026-12-25-restored-backup-keeps-newer-work-review.md`.

### Maintainer decisions

Settled on 2026-12-26. Do not reverse them.

1. No-workhorse mode, and `opus` at `high` as the review gate.
2. No release note.
3. The plan runs after `keep-typed-messages.md`.
4. Spec updates that follow from this plan are authorized. That covers every edit under "Must change".
5. The defaults below were put forward by the planner and accepted as proposed:
   1. **A Restart that refuses because the recovered agent is working reconnects that agent.** The entry says "ask
      first". The question opens only on a row that reads working, and a row that reads unknown sends no consent even
      with confirmations skipped (`asks` and `direct_consent` in `session_list/restart.rs`). With a refusal alone, every
      click would meet the same refusal until the supervisor restarts, the app would never ask, and Stop would not work
      either. R-2AHS7 and R-SBZ3E also promise that the next attempt asks. Reconnecting stops nothing and weakens no
      guard.
   2. **Delete asks while a newly found agent has not reported its status**, also with **Skip session confirmations**
      on. That is what the existing "unknown, and the supervisor means it" flag does, and entry C needs the flag,
      because the helm otherwise keeps the backup's status (R-PR742). It only adds a question, in a rare and short
      state, and the row shows no status then (R-MSEN9). A separate signal would need a protocol bump.
   3. **While a session's tabs could not be read, a Stop from a view that shows no tabs is refused.** Farhelm cannot
      tell whether tabs are open, and R-JGQCF already requires this. So the app's plain Stop does not work on such a
      session until the folder can be read, while typing, prompts and viewing do. A Stop that may close tabs goes ahead,
      says that tabs could not be checked, and leaves any open one running. Stop and suspend then stops the agent and
      does not suspend, since any Stop notice withholds suspension (R-CCZG5).
   4. **A session kept running is not moved to another launch when the folder becomes readable.** Restart stops the old
      agent's process tree before it starts the new agent (`sweep_before_direct_restart`), so an agent whose own program
      still runs was not replaced. For terminals, the socket scan also has to show no newer live host.
   5. **A kept session whose agent ends while the folder is still unreadable lists as unknown until the folder can be
      read.** Its exit is stored. Its tabs are unknown, and listing it as ended with no tabs would let Uninstall go
      ahead over live shells (R-K8PV2).
   6. **An undone Restart that had kept a newer launch's host leaves the session waiting to be looked at again**, not at
      the backup's old outcome. Otherwise the next supervisor start would not find the newer conversation (R-KZ016).
   7. The Settings help says "whose last known status is no longer reliable" instead of "permanently lost".
   8. A late Stop notice is titled "Stop may have left tabs open on …", which is also true when no tab is known.
   9. The marked Restart/Replace question says of an agent with unknown status that Restart stops it unless it is found
      working.

### Repository constraints

- OMP logic stays in `service/core/vendor/omp.rs` and `ReporterMismatch`. Shared code branches on `TerminalKind` and
  `StreamKind` only (R-48XTJ; `AGENTS.md`, "Code rules").
- Recovery of the past-launches folder runs no `reclaim_orphaned_hosts`, `reclaim_orphaned_agent_hosts`,
  `end_superseded_hosts` or `sweep_launch_dir`, and adds no lock between processes (R-7NVTN).
- Changed Rust tests and helpers pass `scripts/check-test-sleeps.py` (`docs/test-sleep-check.md`).
- PR 5 changes what users read about Stop, and PRs 1, 3 and 4 change wording too, so the text review at step 11 applies.
- Everything under `## Spec compliance`.

### Planner's implementation choices

You may replace these when something simpler meets the requirements above. Log it as `DECISION`.

- One small enum on `RunCells` holds the post-restore states, not three booleans, since a session is in at most one of
  them. "Tab records not read" is a separate mark on the session, because kept sessions have it too and it survives a
  Restart.
- PR 4 reuses `ClosingReading`, `restart_may_close` and `restart_close_refusal`. No second struct or guard.
- PR 5 extends `ReadoptSchedule`, and reuses the reload's inner attribution and reconciliation steps. It does not reuse
  the whole reload, which runs before the socket is bound, replaces the session map and ends superseded hosts.
- The startup probe of a chat agent shares its tag and checkpoint check with `runtime.rs`.
- The late Stop title and the exact sentences below are starting points for the text review. Their facts are settled.

## The PRs

Every PR adds its new tests to `enforced_by` of the rules they check, writes lasting decisions into the matching
`HISTORY.md`, and leaves a changelog fragment.

### PR 1: `01-omp-unverified-reporter-notice` (entry A)

**Today.** `service/core/vendor/omp.rs` passes `ReporterMismatch::OlderReporter` also when `omp_reporter_asset` is
`None`, so a session with no record is told that its reporter came from an older version.

**Build.**

- Add `ReporterMismatch::UnverifiedReporter` in `service/notifications.rs`. `vendor/omp.rs` maps `None` to it, and
  `Some(_)` other than the current asset to `OlderReporter`. The notification kind, the one-per-launch rule and the wire
  shape stay. The recorded reporter is still judged before the installed file is read.
- Text, following the existing pairs:
  - conversation known: "Farhelm can't verify which conversation reporter this OMP session was started with, so it no
    longer follows which conversation the session is in. Restart starts it again with the current reporter and resumes
    the conversation Farhelm last knew."
  - none known: "Farhelm can't verify which conversation reporter this OMP session was started with, so it can't follow
    which conversation the session is in, and Restart will not be able to resume it. Replace with starts it again with
    the current reporter, in a new conversation."
- The doc comments on `notify_omp_reporter_mismatch` and `NotificationKind::ReporterMismatch`, and that kind's line in
  the module docs, say that the reporter "does not match this build". They gain the unverified case.

**Tests.** Both texts. `None` against an older recorded asset. `omp_report_for_a_launch_without_provenance_fails_closed`
and `omp_reports_from_a_launch_found_after_a_restore_are_refused_and_notify` expect the new text. For a launch recorded
with this build's reporter, a missing or unreadable installed file still records nothing.

**Specs.** R-KK4K6, R-KX083, R-EZETZ.

### PR 2: `02-advance-restart-launch-number` (entry D)

**Today.** `begin_relaunch_named` computes `generation + 1`. Only a carried `.host` record of a chat agent moves the row
first, which changes the session's stored run before the Restart has claimed anything.

**Build.**

- One helper in `service/session_hosts.rs` lists a session's launch files in one `read_dir`: the `.host` records, and
  the highest generation of any `LaunchFileOf::Launch(generation)` that `launch::parse_launch_file_name` recognizes. Tab
  records do not count. `launch_records_of` uses it. A folder that cannot be listed in full still refuses.
- `settle_outstanding_launches` (terminal) and `settle_earlier_agent_hosts` (chat) return that number.
  `SessionStore::begin_relaunch_named` takes it as `min_generation_floor: Option<i64>` and opens
  `opened_from.max(floor).checked_add(1)` inside its own transaction. An overflow refuses the Restart with an error.
- Remove the `adopt_later_launch` call before the claim in `restart_direct_session`, and that function's `keep_choices`
  flag, which only that call sets.
- **What a refused or undone Restart leaves.** A refused one leaves the row at its old run. So does an undone one,
  unless the Restart had kept the host of a launch later than the row's: a chat agent's carried host, or a terminal host
  that the settle left in place. Then change `PriorRun`, before `abort_relaunch`, to what `stand_for_later_launch`
  describes: launching, no address, `failed_before_host` and `launch_boot_ended` clear. The launch, conversation, and
  saved model and effort are restored as usual, and the entry keeps its "not read" state. The claimed number is now
  above that launch's, and `abort_relaunch` never lowers it, so the next start would otherwise neither find that launch
  nor keep its host.

NOTE: The terminal half of that exception comes from reading the code and was not reproduced. A restored backup can have
two later launches. If the newer one's host is unreadable at the start and gone by the re-adoption retry, the session
has no terminal, Restart goes ahead, and the settle leaves the older later launch's live host in place. After an undo
that puts back the backup's address, `superseded` ends that host at the next start. The terminal test below is the
reproduction. Write it first and watch it fail.

**Existing tests.** Three block the next launch's spec file before Restart, which the new number would step over:
`named_restart_clears_and_restores_capture` in `service/core.rs`, and
`a_fresh_start_that_goes_wrong_still_names_the_conversation` and
`a_fresh_start_that_fails_before_spawning_keeps_the_old_capture` in `tests/claude_restart.rs`. Create the file in the
`restart_stopped` hook instead, after the settle.

**New tests.**

- Surviving `.json`, `.status`, `.waypoint`, `.host` and `.codex-profile` files, for both kinds of agent. Tab files are
  ignored. A leftover `.status` of a crashed launch does not mark the new run as failed after a reload.
- A refused Restart leaves the row's run and status, and so does an undone one that kept no later launch's host.
- Chat agent: a Restart that carried a later launch fails and is undone, the supervisor restarts, and the next Restart
  still carries that launch's transcript.
- Terminal agent: two later launches, the newer one's host gone by the re-adoption retry and the older one's alive. A
  Restart fails and is undone, the supervisor restarts, and the session still shows that host's screen.

**Specs.** The new launch-number rule, R-N0C8H, R-H47Y8, R-C0AHZ, R-6EKEX (launch-number and undo sentences), R-BQ832
(undo exception). `spec-lore/crates/farhelm-supervisor/src/store/HISTORY.md` answers its 2026-12-24 entry, which says
that a Restart "makes the same move … keeps the pair", and says why the undo differs after a later launch. The host
launch manifest claims `crates/farhelm/tests/e2e/host_relaunches.rs`.

### PR 3: `03-reuse-verified-post-restore-chat` (entry C)

**Today.** `later_direct_launch` drops the `RecordedHost` it has just verified, and `reload_sessions_with_hosts` probes
the same socket again. Until the agent answers, the helm keeps the backup's status.

**Build.**

- `later_direct_launch` returns the verified `RecordedHost` with its generation, as the terminal version does. The chat
  `bring_up_to_date` returns an enum (`Unchanged`, `Adopted(RecordedHost)`, `Unreadable`), and
  `reload_sessions_with_hosts` confirms the launch and starts the runtime from it, without `reloaded_launch_host`.
- Replace `RunCells::later_launch_unread` with one enum, whose name is yours: none, a later host that could not be read,
  and "adopted, waiting for its first status". PR 5 adds the unreadable-folder variant. `HostDiscovery` carries it as
  one map instead of `later_unread`, so that `serve`'s second reload keeps it, and `reopen_previous_runtime` carries it
  as it carries the flag today. Readers ask it through methods, so that existing checks keep their meaning.
- `service/status.rs` reports authoritative unknown in the waiting state while the runtime has restored no core and has
  not found its host gone. The state ends at the first core, at a gone host, or at a permanent refusal. It changes only
  which unknown is reported, never the evidence: a gone host is still absence, so `entry_evidence_with_direct` must not
  return `Unattributed` for it, as it does for today's flag. Later disconnects read provisional unknown as usual.
- `DirectAgentHandle` already retries. Write no new retry code.
- `session_list/delete.rs`: rename `status_lost_for_good` to `last_status_unreliable`. Its logic stays. The module
  header and `always_asks` say "its last known status is no longer reliable". The paragraph about a session waiting for
  its first status becomes: "A session whose supervisor merely restarted does not count: the helm keeps its last status
  until the next look at its agent. A later launch found after a restored backup does count until it first reports,
  because the kept status belongs to an older launch (R-N0Z5E)."
- The Settings help in `crates/gui/farhelm-gui/src/environment_ui.rs`, its doc comment, and the assertion in
  `settings/transfer_tests.rs` get the new words.
- Comments that become false:
  - `unknown_authoritative` in `crates/farhelm-proto/src/lib.rs`: "`true` only on a listed `Unknown` that the supervisor
    means as its answer (its causes, and which of them end without another supervisor start: R-PR742). The agent may
    still be running, so …"
  - `merged_status` in `crates/farhelm-helm/src/session_cache.rs`: "The exception is an `Unknown` the supervisor marks
    authoritative (`SessionInfo::unknown_authoritative`; its causes: R-PR742): some of them last as long as the
    supervisor runs, so "briefly stale" could too."
  - The two in `session_list/tests.rs` that explain the flag: "said that this session's last known status is no longer
    reliable (R-CR7XB)".
  - The phrase "lost for good" in `bulk_tests.rs`, `menu_tests.rs`, `lifecycle_tests.rs`, `bulk_start_tests.rs`,
    `session_pane/header_tests.rs` and `settings/transfer_tests.rs`.

**Tests.** One probe. Unknown at once over a cached `Exited` when the host goes quiet right after it was verified. The
real status after the host answers, without a supervisor restart. A later host that ends before its first state lists as
ended. Provisional unknown on a later disconnect. The state survives the second reload. Single, bulk and header Delete
ask with confirmations skipped, while Replace and Restart do not. After a plain supervisor restart, an ordinary
session's Delete is still skipped.

**Specs.** R-N0Z5E, R-BDDCN, R-8F034, R-PR742, R-A2A3P, R-6BT3F, R-4MQ7F, R-HQJ57, R-1PMHJ, R-T4JF9, R-CR7XB, R-BTHWQ,
R-0CP42.

### PR 4: `04-direct-restart-working-check-and-tests` (entry B, first part)

**Today.** `read_newest_settled_host` returns only a `CarriedRun`. Restart of a session with no runtime therefore stops
an agent without ever looking at whether it is working.

**Build.**

- `read_host_run` also returns a `ClosingReading` built from the replayed core: the link is connected, and the exit is
  taken from `Info.child_exit` when the replay stopped before it. `restart_direct_session` passes it to
  `restart_may_close` and `restart_close_refusal`.
- The check comes directly after the read, before `restart_carry` compares conversations, and before viewers are
  detached or anything stops. Otherwise a working agent that ran `/clear` after the backup would be refused for the
  changed conversation on every try and never reconnected. An idle agent in another conversation is still refused as
  today.
- On that refusal, reconnect the agent, then return the refusal. Nothing is stopped.
  - The host belongs to a later launch: move the row with `adopt_later_launch` (with the reload's meaning, so the saved
    model and effort are cleared), then confirm it as running. Its runtime starts in PR 3's waiting state.
  - It belongs to the row's own launch: confirm it as the reload does.
  - Then publish the entry with a runtime under the session map's lock, refusing once a stop has begun, and hint the
    session list. `recover_unconfirmed_direct_launch` and `publish_ambiguous_direct_restart` already do these steps.
    Factor out what they share instead of writing a third version.
  - Every connection the settle kept is dropped before the runtime starts (R-K6QFQ). The YOLO latch follows
    `agent_host_driven_here`, as in `recover_unconfirmed_direct_launch`.
  - If the row cannot be moved, the refusal stands, nothing is attached, and the next Restart tries again. A host of an
    earlier launch than the row's takes this path too. No way to a working agent there is known:
    `restart_direct_session` claims the new number only after `sweep_before_direct_restart` succeeded, and an undo can
    go unsaved only after that claim, so the earlier agent has exited. It gets no code of its own.
- App, `session_list/restart.rs`: the bulk Restart/Replace question sends no consent for an unknown row, so its sentence
  may not promise a stop. New, for every agent: "Status unknown — the agent may still be running. Restarting stops it
  unless it is found working, then resumes the conversation:". `direct_consent`'s docstring and the module docs name the
  exception (R-2AHS7).
- Command line, `crates/farhelm/src/main.rs`: the help of `farhelm agent restart --stop-if-running` becomes "Permit
  stopping the target's agent if it is working when the owning supervisor handles this request; without it, an agent
  found working is refused, even if its status was unknown, while an idle or waiting one, or one whose status stays
  unknown, is stopped and restarted anyway."
- `crates/farhelm/src/agent_instructions.rs`: after "Restart stops an idle, waiting, or unknown-status target's agent
  without asking", add "The host checks again when it handles the request, so a target listed as unknown can be refused
  as working."

**The two weak tests.**

- `assert_shows_unread_launch` also sends Stop and Restart, checks each refusal's own reason, and checks that the row is
  unchanged. Where the chat host is readable and only the row's move is blocked by the `refuse_generation` trigger,
  Restart takes another path, so that caller states the refusal it expects.
- `a_restart_carries_a_later_launch_that_was_unread_at_the_start` accepts any error today. It asserts "refused
  generation", so that the claim is what failed.
- `a_failed_restart_keeps_the_history_of_a_session_the_start_could_not_judge` asserts its spawn failure.

**New tests.** An unconfirmed Restart of a working recovered agent stops nothing, keeps viewers, and lists the session
as working, for a later launch and for the row's own. The same when the agent is in another conversation than the row's.
The next Restart with consent works and carries the transcript, and so does a first Restart with consent. An idle or
ended one restarts unasked. A blocked row move only refuses. A reconnected later launch reads authoritative unknown
until its first state. The YOLO latch is judged as at a first adoption only for a host this supervisor had not driven.
`farhelm agent restart` without `--stop-if-running` is refused. `a_bulk_restart_row_says_whether_it_stops_the_agent`
expects the new sentence.

**Specs.** R-9BG71 (the Restart exception), R-SBZ3E, R-ZHVGQ, R-2AHS7, R-CYAAA, R-CRBR1, R-BB0YW, R-BQ832, R-6EKEX (the
refusal sentence), R-ZRWZT, R-N0C8H, R-N0Z5E (a citation), R-3CZP5, R-1PMHJ. The direct agent manifest adds `"R-CRBR1"`
to `implements_rules`. The direct agent history records that a refused Restart reconnects the agent, and why (default
1).

### PR 5: `05-narrow-unreadable-launch-dir-and-recover` (entry B, second part)

**Today.** `host_handover::later_launch` and `direct_agents::later_direct_launch` mark every session unknown when
`RecordedLaunches::of` returns `None`, and `readopt_pass` never looks at the folder again.

**At startup, when `launch/` cannot be listed in full:**

- Terminal rows that are not `Error`: first check that `HostRegistry::scan` saw no live agent host of this session with
  a generation above the row's. If it did, the session is unknown. Otherwise keep the row's own live host, or the
  earlier one at its address, when its child has not exited, and check again after adoption. If it died in between, mark
  the session unknown and record no exit.
- Chat rows that are not `Error` and have an address: probe that one socket after `checked_agent_socket`, skipping
  `held_agent_sockets`. Keep the session when the tag and checkpoint pass and the child has not exited. That check is a
  small helper shared with `runtime.rs` (`tag_refusal`, `NO_CHECKPOINT`). Drop the probe's connection before the runtime
  starts. Never scan the `agents/` folder of the state directory.
- Every other row takes the "folder unreadable" variant: authoritative unknown, nothing durable written. A terminal row
  in it, including one whose host died between the two checks, holds the unavailable placeholder that `later_launch`
  uses today, never no terminal. With no terminal it would report `terminal_missing`, and the marked bar would offer
  Restart/Replace for it.
- No row moves to a later launch while the folder is unreadable.
- When a kept agent ends, or is stopped, while the folder is still unreadable, its exit is recorded as usual, but the
  session lists as authoritative unknown until its tabs are known.

**Tabs.** `tab_records` in `host_tabs.rs` returns nothing for an unreadable folder, so a kept session would look as if
it had no tabs.

- It reports that it could not list in full. Each session loaded then is marked as having unread tabs, on its session
  cells, and `serve`'s second reload keeps the mark. A session created later is never marked. The mark goes when that
  session's own tab records were read.
- While a session is marked, its Stop with `refuse_if_tabs_open` refuses before it signals anything: "Farhelm couldn't
  read this host's folder of past launches, so it can't tell yet whether this session has open terminal tabs. Nothing
  was stopped. Try again once the folder can be read."
- Its Stop without that guard goes ahead, closes the tabs Farhelm knows, and returns in `SessionStopped.notice`: "The
  agent stopped, but Farhelm couldn't read this host's folder of past launches, so it couldn't check for open terminal
  tabs. Any that were open are still running." Tabs that failed to close are named as well. The first words matter: for
  `farhelm agent stop`, this notice is the command's whole error text.
- A plain Stop's late notice is titled "Stop could not close every tab on …", which is false when no tab is known. In
  `rail_notices.rs` the title becomes "Stop may have left tabs open on ", true in both cases. The comments that say the
  notice is about tabs that could not be closed say "closed or checked": `SessionStopped` and `notices.rs` in
  `farhelm-proto`, `sessions.rs` and `notices.rs` in the helm.

**Recovery, in `readopt_pass`.** Add `ReadoptKey::LaunchDir` to `ReadoptSchedule`, with the existing backoff (1 s
doubling to 1 min), wake and stop handling. Only a supervisor that owns the state directory does it. Once the folder
lists:

1. Try-claim, without waiting, the sessions in the "folder unreadable" variant and those with unread tabs, as one batch.
   A busy one stays marked for the next try. Load their rows afresh from the store.
2. Take `host_adoption`, then `host_scan` exclusively, and only then read `sessions` to collect the sockets to skip:
   agent terminals, tabs (`restarting_tabs` included) and gone sockets. This order keeps a concurrent spawn from
   appearing between the list and the scan. A session in a Restart is off `sessions`, and its old terminal host is in
   neither place, so if `restarting_rows` is not empty at that moment, release both locks, scan nothing, and try again
   on the backoff. A Restart that starts later still had its entry in `sessions`, and its spawn waits for the lock. Chat
   records skip `held_agent_sockets`.
3. Run the claimed rows that are unknown through `attribute_host_rows`, `direct_agents::bring_up_to_date`, and a per-row
   reconciliation helper taken out of `reload_sessions_with_hosts` whole, so that it keeps the lookup that sets
   `agent_ended` for a chat Error with no host (R-CF6Z6). One agent scan serves the batch. Settling reservations,
   `end_superseded_hosts` and sweeps stay in the startup path.
4. Install each entry under the `sessions` lock after checking again: no stop has begun, same generation, still marked.
   Keep `entry.session`. Register new chat runtimes as the reload does. A later chat launch found here gets PR 3's
   waiting state.
5. Then the tabs of the claimed sessions with unread tabs, still under `host_scan`. Read those sessions' held tabs, list
   their tab records, and scan only sockets that no session holds. Pass `adopt_tab_hosts` the claimed sessions and only
   their held tabs, since it aborts the held tabs of a session it is not given. Under the `sessions` lock, after
   checking that no stop has begun and that the entry still holds the same tab cell, add only the newly found tabs and
   clear that session's mark. A runtime that is not installed is stopped, leaving its host as it was.
6. Hint the session list only when a listed value changed. The key stays due while any session was left for a later try.

Watch for these:

- `attribute_host_rows` and `adopt_tab_hosts` take `host_scan` themselves when given `no_spawns`. Recovery already holds
  it, so it passes none, or it deadlocks.
- The lock table in `service/core.rs` says that nothing else is taken under exclusive `host_scan`, that the hosts to
  skip are read before it, and that re-adoption does not take it. All three need updating.
- The keyed create retry in `launch_reserved` also takes an entry off `sessions` around a relaunch. Confirm that no
  driven terminal host can be on it, or cover it as in step 2, and log which.
- Settling an interrupted tab start under the lock can hold up creates, tab opens and Restarts for tens of seconds
  (R-NCAFY). Terminals, status and the list are not held up (R-N7GHQ, R-EMX7P).

**Tests.**

- Running terminal and chat sessions stay usable while the folder is unreadable. Ended, unanswered and `Error` rows are
  unknown, then recover their stored outcome. An unknown terminal row does not report `terminal_missing`.
- A kept agent that ends meanwhile lists as unknown with its exit stored, then as exited with its tabs. Uninstall
  refuses in between.
- A later launch is found after the repair, chat and terminal. A newer live terminal in the scan makes the session
  unknown.
- Guarded Stop refuses. Unguarded Stop closes the known tabs and gives the notice. That notice, late, reaches the bell
  under the new title. Stop and suspend with it suspends nothing.
- The tab comes back after the repair. With one session busy, another session's tabs are adopted and its guarded Stop
  works, and the busy one follows on a later try with its held tabs still connected. A tab opened or closed during
  recovery keeps its state.
- Recovery takes over no agent, tab or chat host already driven, also between another session's Restart claim and its
  new host's start. Nothing is installed after a stop began. No sweep runs.

**Specs.** R-CZ0W6, R-6BT3F, R-A2A3P, R-PR742, R-4MQ7F, R-6EKEX, R-WQRM7, R-06A3M, R-PJ6RK, R-S1W5K, R-T4JF9, R-HQJ57,
R-1PMHJ, R-JNRMR, R-ZRWZT, R-N0C8H, R-N0Z5E (a citation), R-3CZP5, R-9BG71 (the Stop line and summary), R-R9KTJ,
R-PHXYW, R-068V0, R-W8CDF, R-DCCV6. R-CR7XB already covers the folder since PR 3: check it and change nothing. The host
handover manifest adds `"R-CR7XB"` and `"R-4MQ7F"` to `implements_rules`.

**Cleanup.** Removes all four covered entries from `TODO.md`.

## Spec compliance

This section records the planning-stage review against the module spec tree. During execution the review runs again per
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11. Every PR of this stack edits a spec file, so each
gets one at step 8. What happens after findings are fixed is decided by `.agents/spec-compliance-review.md`, "Repeating
a review", and by nothing in this file.

A rule change that this section does not list, and that meets `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", is a block. One that does not meet that bar is made in the same work and reviewed on its merits. Verified
local corrections of text and specs do not restart ordinary code review, scope reassessment, or runtime checks they do
not affect.

### Must honor

**Root and product parts**

- R-7NVTN, R-CH45P, R-NVVVC: no new start-up sweep, inter-process lock or ownership marker.
- R-48XTJ, R-Y8JWQ, R-RVEBF, R-S6GA7, R-CWTPV: no per-harness branch in shared code; honest wire meaning; one
  transaction for the launch number; server-owned Restart and recovery.
- R-F64VS, R-SMCM7, R-4DGJ9: confirmed decisions change only with approval, together, and with a history entry.
- R-STXSN, R-765KA: an exception users see is stated in a product part.
- R-0GZCQ, R-KJ5VF, R-T55JR: every refusal says concretely what happened, with its real cause, on every way to act.
- R-MSEN9, R-7KJS4, R-A4QZ1, R-2SRFP: consent covers only what the screen showed.
- R-HXPNJ, R-KZ5JW, R-D49ES, R-1PRZX, R-X4PSX, R-G7ACS, R-MVW5B: what Skip session confirmations never skips, and bulk
  rows that say truthfully what happens to each agent.
- R-75ND8, R-3XDE5, R-TK73X, R-KZ016, R-8Y3CF, R-BPTZ2, R-Q6EV7, R-H4XZZ, R-6HGQG, R-S249S, R-0ASFV, R-NWSAY, R-KTME5:
  Restart keeps the conversation and its transcript, also after an undone Restart and a supervisor restart.
- R-0STE1, R-RRTQ6, R-0HQSX, R-ATSYP, R-GB343, R-VVYHG, R-KS6WW, R-8SQ2T, R-CZFGC, R-48NJ4: direct agents, their waiting
  prompts and their view survive supervisor restarts.
- R-1K60C, R-C5WEG, R-B6ZV0, R-94YRK, R-CBH9A, R-Y0HXW, R-6S5D7, R-19H3A: what Stop does, and that everything is
  validated before anything stops.
- R-1TMAS, R-W9PAV, R-BV9CM, R-DR3QM, R-RS0C3, R-46B1R: tabs outlive Restart and close as today.
- R-DEXZZ, R-FYHV7: one lifecycle action per session at a time.
- R-B9YFG, R-XSZ2K, R-WEFWM, R-YJHT6, R-K9R36, R-MQNF3, R-ZZXEG, R-CY42M, R-PQZDH, R-2RM4X, R-QK3AE, R-NBH5C, R-MBTTZ,
  R-66SF7: the agent command line keeps its flags, output and checks.
- R-CH7N8, R-4B1FS, R-HEN3Y, R-3V5KZ, R-12H9H, R-08Z5Q, R-M9ES0, R-VFSWX, R-5939G, R-P529B, R-M29V6, R-86HKJ, R-9H18Q:
  list, bulk and guard behavior.
- R-4ANQM, R-GK71Z, R-HSP22, R-6Z7RJ, R-Q4M6Z, R-2FVZK, R-GPJJR, R-3RDST, R-4WQD3, R-KAMR0, R-ZXCRA: what a status
  decides and how it recovers.
- R-0AT2H, R-AM9XZ, R-CCZG5, R-J29DE, R-G5ZC9, R-H0WDZ, R-8SEYK, R-K8PV2: a Stop notice withholds Suspend, and unknown
  never counts as ended.
- R-KNZ9K, R-S25PS, R-7WX44, R-W6C2T, R-7SHMM, R-92FCZ, R-2S0ZX, R-C7QWK, R-AX2Y8, R-X8YP0, R-1E79V, R-0NRH2, R-NE68J,
  R-EYYXD, R-KZNCQ, R-C75GB: one actionable OMP notice per launch; other notices and which reports are accepted do not
  change.
- R-T8V44, R-P951M, R-30RW7, R-FFRWB, R-EQPCR, R-3CS6X, R-07RYQ: YOLO questions and latch, alerts and escaping.
- R-N7GHQ, R-R9RPJ, R-1QVQG, R-NX4XQ, R-EMX7P: recovery never holds up terminals, status or the list.
- R-A2BX8, R-KGEXY, R-SNEXS, R-PR8CE, R-6W088, R-ZD671, R-V6CP2: numbers stay sequential `i64`; running sessions stay
  compatible.

**Modules**

- R-399SH, R-M429Y, R-2VW0Z, R-GHG95, R-BHMV9, R-62WE3, R-MA1F7, R-MG4R6, R-6A50T, R-5B6V2, R-DGZFS, R-V4HZN, R-B2QVC:
  no wire change, no protocol bump; an unreadable host never reads as a missing terminal.
- R-66XZH, R-906SP, R-57NB0, R-X6EM7, R-AY60M, `crates/terminal-host/SPEC.md`; R-FNSZQ, R-00SKY, R-P9XSW, R-BEYC2,
  R-7ZG3F, R-D5JYH; R-5JYNS, R-VTYRT, R-N0G1M: host protocols, checkpoints and snapshots do not change.
- R-TA0BV, R-YT575, R-7GN8N: the OMP reporter asset is frozen, and its column is written as today.
- R-0XRKW, R-K6QFQ, R-9K9QQ, R-QQJMH, R-SS40A, R-5ZC3K, R-30NDZ, R-263MH: who may scan and connect; never two clients
  for one host; an unavailable host proves nothing.
- R-KMFRF, R-45HRB, R-HADPJ, R-BWGME, R-ACCKR, R-650Q4, R-2G0T3, R-A6JEC, R-K32D7: which tags a runtime adopts, and what
  it resumes from a checkpoint; held prompts as those rules stand when this plan runs.
- R-RZ3CE, R-J75PP, R-CMP9H, R-JB9SF, R-VYRDE, R-B1H60, R-NKQG2, R-D2PVJ, R-HSF8C: settle before stopping; only a
  definite failure is undone; an empty address means "not confirmed".
- R-SC37A, R-X4F82, R-R68CG, R-9QPBX: which older hosts are superseded or left alone.
- R-JGQCF, R-2ABHP, R-EY962: Stop's guards refuse on that session's uncertainty.
- R-DCQ1C, R-QNMRT, R-M9NRD, R-JTD92, R-FYA95, R-1P2ZG, R-NNGTQ, R-FECXS, R-MARCS: Delete works from records and refuses
  while they are unreadable.
- R-NN9S9, R-NCAFY, R-5W1TM, R-WBJ5C, R-YDVED, R-BWNEN, R-MT8AT, R-HHQBD, R-W9XEF, R-7KBNE: tab records, order, tags and
  closes; one host per tab.
- R-4TAK1, R-MMB7S, R-YDY4Q, R-HVSQB, R-HGFB5, R-XDD1K: nothing is published once an orderly stop collects runtimes;
  what re-adoption does not retry; exits missed while down.
- R-XA5BZ, R-ZBTJ4, R-T57RJ, R-ZS4XF, R-3PDFZ, R-QGMNC, R-S9BVK, R-CKFZJ, R-T7E3N: start-up reclaim does not change.
- R-HWJTJ, R-7W50T, R-1C96D, R-K3WHQ, R-39ZW1: files of one launch never affect another.
- R-CEY1Z, R-V41AF: a moved row's recorded scope keeps the full sweep when the scope is not seen.
- R-DDMCR, R-WBQ3F, R-QCJ51, R-CF6Z6, R-4WRGJ, R-JPCEW, R-2Q321, R-KPMHA, R-MQYER: notification kinds stay private;
  `agent_ended` needs proof; hint only on a real change.
- R-NMG3V: what `terminal_missing` means.
- R-YP71A, R-8F135, R-WKWRY: grid placeholders and crate rules.

### Must change

How to read this list:

- **[confirmed]** marks a rule in a category that needs the maintainer. The maintainer's authorization of 2026-12-26 for
  the spec updates that follow from this plan covers it. **[routine]** marks a change that follows directly from the
  TODO entries and the settled decisions.
- "Current" is the text at `b24bb245b`. Long rules are given as the part that changes. Everything else in the rule
  stays.
- PR numbers are instructions to you, never rule text.
- Histories live under `spec-lore/`. A confirmed change gets a maintainer confirmation there (R-SMCM7), dated
  2026-12-26. Cite `TODO.md` entries there by title, since the labels A to D exist only here.

#### Consent and Restart

1. **R-9BG71 [confirmed]**, `CONTRACT/destructive-consent.md`, PRs 4 and 5.
   - PR 4, detail. Current: "Exception: as for a Restart with no prompt, an idle, waiting or unknown agent is still
     stopped unasked (R-ZHVGQ)." New: "Exception: as for a Restart with no prompt, an idle, waiting or unknown agent is
     still stopped unasked (R-ZHVGQ), except that Restart of a directly integrated agent that Farhelm had lost track of
     reads that agent's live status before stopping it, and refuses without consent if it is working."
   - PR 5, detail. Current: "a Stop whose click showed no tabs is refused if any tab is open;" New: "a Stop whose click
     showed no tabs is refused if any tab is open, or if the supervisor cannot tell whether one is (R-JGQCF);"
   - PR 5, summary. Current: "verified no-tabs on Delete/Replace showing no tabs". New: "verified no-tabs on
     Stop/Delete/Replace showing no tabs".
   - `CONTRACT/index.md` has a summary allowance for this part that names a byte count ("11 bytes past"). Each PR that
     changes the length of the part's summaries updates it.
   - History, PR 5: "R-9BG71 now says for Stop what R-JGQCF already required: a Stop that showed no tabs refuses when
     the supervisor cannot tell whether a tab is open."
2. **R-SBZ3E [confirmed]**, same file, PR 4.
   - Summary. Current: "and Restart's settle may end stray earlier launches before its final check)". New: "and Restart
     may end stray earlier launches before its final check, or reconnect a working agent it found)".
   - Detail. Current: nothing on this. New, after "leaves the current agent and tabs untouched.": "When Restart refuses
     because a directly integrated agent that Farhelm had lost track of is working, it reconnects the session to that
     agent, stopping nothing, so the session shows as working and the next Restart asks. If the session cannot be moved
     to that agent's launch, it stays unknown and the next Restart checks again (R-2AHS7)."
3. **R-CR7XB [confirmed]**, same file, PR 3. The folder clause is already true then, since an unlisted folder counts
   today as an unreadable later launch.
   - Detail. Current: "while a target's status is unknown because the supervisor refused its agent's host for good
     (R-N0Z5E, R-A2A3P) or cannot read a later launch's host (R-6EKEX);" New: "while a target's last known status is no
     longer reliable (R-A2A3P): the supervisor refused its agent's host for good (R-N0Z5E), cannot read a later launch's
     host or, for now, the launch folder (R-6EKEX), or found a later launch of a directly integrated agent that has not
     reported its status yet (R-N0Z5E);"
4. **R-BTHWQ [confirmed]**, same file, PR 3. Summary and detail. Current: "whose status is lost for good (R-CR7XB)".
   New: "whose last known status is no longer reliable (R-CR7XB)".
5. **R-0CP42 [confirmed]**, same file, PR 3. Detail. Current: "deleting a session whose status Farhelm has lost for good
   (R-CR7XB)". New: "deleting a session whose last known status is no longer reliable (R-CR7XB)". The Settings help
   changes with it.
6. **R-ZHVGQ [routine]**, `CONTRACT/sessions-restart.md`, PR 4.
   - Summary. Current: "an idle, waiting or unknown live agent is stopped and relaunched unasked (exceptions in
     detail)." New: "an idle, waiting or unknown live agent is stopped and relaunched unasked, except a directly
     integrated agent that Farhelm had lost track of and finds working (exceptions in detail)."
   - Detail. Current: nothing on this. Add: "Before Restart stops a directly integrated agent that Farhelm had lost
     track of, it reads that agent's live status, and refuses without consent if the agent is working (R-2AHS7)."
7. **R-2AHS7 [routine]**, same file, PR 4.
   - Summary. Current: "The supervisor applies the same working rule from its own reading at the moment of the restart,
     so an agent that began working after an unconfirmed click is refused, not stopped." New: "The supervisor applies
     the same working rule from its own reading at the moment of the restart, also to a directly integrated agent it had
     lost track of, so an agent found working after an unconfirmed click is refused, not stopped."
   - Detail. Current: "The next attempt asks, unless session confirmations are skipped." New: "The next attempt asks,
     unless session confirmations are skipped. For an agent Farhelm had lost track of, the refusal reconnects the
     session to it, so that it shows as working. If that cannot be recorded, the session stays unknown and the next
     Restart tries again."
8. **R-CYAAA [routine]**, `CONTRACT/session-status-row.md`, PR 4.
   - Summary. Current: "An unclassified session restarts without asking, like any agent not reading working, even though
     its terminal may be live." New: "An unclassified session sends Restart without a question, like any agent not
     reading working, even though its terminal may be live; a directly integrated agent found working is then refused,
     not stopped (R-2AHS7)."
   - Detail. Current: "There is no Restart confirmation, as for any agent that does not read working (R-ZHVGQ)." Add:
     "Restart of a directly integrated agent then checks the agent it finds (R-2AHS7)."
9. **R-CRBR1 [routine]**, `CONTRACT/agent-cli-core.md`, PR 4. Detail. Current: "An idle, waiting or unknown target is
   stopped without `--stop-if-running`, as in the GUI." New: "An idle, waiting or unknown target is stopped without
   `--stop-if-running`, as in the GUI, except a directly integrated agent that Farhelm had lost track of and finds
   working (R-ZHVGQ)."
10. **R-BB0YW [routine]**, `service/core/host_launch/CONTRACT.md`, PR 4. Detail. Current: nothing on a Restart with no
    runtime. Add: "With no runtime to close, Restart applies the same check to the newest settled host it reads, before
    anything stops, and a refusal reconnects the session to that host (R-BQ832)."
11. **R-BQ832 [routine]**, `direct_agent/INTERNALS.md`, PRs 2 and 4. `keep-typed-messages` rewrites other parts of it.
    - PR 2, detail. Current: a definitive failure "restores the previous run, whose host goes back with a fresh runtime
      under the claimed generation …(R-KMFRF)." Add after that sentence: "Exception: when the Restart had carried the
      host of a launch later than the row's, the row stays launching with no address, so that a later supervisor's
      Restart still reads that host (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, R-6EKEX)."
    - PR 4, summary. Current: "settles all other recorded agent hosts (and current launch when no runtime),". Insert
      after it: "refuses without consent when the newest settled host it has to read shows a working agent, and
      reconnects the session to it,".
    - PR 4, detail. Current: "Such a Restart has no status that reads as working, so it asks no consent to stop that
      agent (`CONTRACT/sessions-restart.md`, R-ZHVGQ: an unknown one is stopped unasked)." New: "Such a Restart has no
      runtime to ask for a status. It takes the agent's status from the host it reads for the transcript (below); an
      agent it does not read there is unknown and is stopped unasked (`CONTRACT/sessions-restart.md`, R-ZHVGQ)."
    - PR 4, detail. Current: "It sends the host no input, stores no checkpoint, and drops the connection after reading."
      Add after it: "If the agent there is working and the request brings no consent, Restart is refused at once, before
      the conversation is compared and before anything stops (`CONTRACT/sessions-restart.md`, R-2AHS7). It then
      reconnects the session to that host: a later launch's moves the row to it, and the row's own is confirmed. If the
      row cannot be moved, everything stays as it was and the next Restart tries again."
12. **R-3CZP5 [routine]**, `direct_agent/CONTRACT.md`, PR 4, completed in PR 5. Summary unchanged.
    - Detail. Current: "and in the runtime a refused Restart reopens." New: "and in the runtime a refused Restart
      reopens on a host this supervisor already drove."
    - Detail, the parenthesis after "the starting supervisor's first adoption of the host". Current: "(its startup
      reload's, or a keyed create retry's recovery of a launch an earlier supervisor left unconfirmed, R-1PMHJ)". New:
      "(its startup reload's, a keyed create retry's recovery of a launch an earlier supervisor left unconfirmed,
      R-1PMHJ, a refused Restart's reconnection to a host this supervisor had not driven, R-BQ832, or launch-directory
      recovery's, R-WQRM7)". PR 4 leaves out the last item.
13. **R-C0AHZ [routine]**, `service/core/CONTRACT.md`, PR 2. Summary unchanged. Detail. Current: "A definitive relaunch
    failure restores the previous launch with the rest of the previous run." New: "A definitive relaunch failure
    restores the previous launch with the rest of the previous run (except the outcome and address when Restart had kept
    the host of a launch later than the row's, R-6EKEX)."
14. **R-H47Y8 [routine]**, `service/core/host_launch/INTERNALS.md`, PR 2.
    - Summary. Current: ends "once an orderly stop has gathered the terminals, a placeholder goes back instead." Add:
      "When Restart had kept the host of a launch later than the row's, the row stays launching with no address
      (R-6EKEX)."
    - Detail. Current: ", which reload takes as the row's own." Add after it: "When Restart had kept the host of a
      launch later than the row's, the outcome and address are not restored (R-6EKEX), so that the next start takes that
      newer host instead of ending it as superseded (R-SC37A)."

#### Unknown status

15. **R-N0Z5E [routine]**, `direct_agent/CONTRACT.md`, PR 3; citations in PRs 4 and 5.
    - Summary. Current: "and authoritative Unknown once refused for good unless Error applies (a gone host reads
      Exited)". New: "and authoritative Unknown once refused for good, or while a later launch found after a restored
      backup has yet to report its first state, unless Error applies (a gone host reads Exited)".
    - Detail. Current: "…reads provisional Unknown even while it keeps the core it served before, so the session list
      changes when the connection does." Add after it: "Exception: a runtime started for a later launch than the
      restored row's (R-HQJ57) reads authoritative Unknown until it has restored its first state from the host or found
      that host gone, so the backup's status is dropped at once. Later disconnects read provisional Unknown as usual."
      PR 4 adds R-BQ832 to that citation and PR 5 adds R-WQRM7.
16. **R-BDDCN [routine]**, `service/status/CONTRACT.md`, PR 3. Detail, exception (3). Current: "…the session reads
    provisional Unknown and keeps the recorded stop annotation (R-N0Z5E)." Add after it: "While such a runtime was
    started for a later launch and has neither restored its first state nor found its host gone, its Unknown is
    authoritative (R-N0Z5E)."
17. **R-8F034 [routine]**, `crates/farhelm-proto/CONTRACT.md`, PR 3, with a history entry that says there is no wire
    change. Summary. Current: "(from a permanently refused host, or a later launch's host that cannot be read (R-6EKEX),
    whose". New: "(from a permanently refused host, a later launch's host or a launch folder that cannot be read
    (R-6EKEX), or a later launch of a directly integrated agent that has not reported its status yet (R-N0Z5E), whose".
18. **R-PR742 [routine]**, `crates/farhelm-helm/src/session_list/CONTRACT.md`, PRs 3 and 5.
    - PR 3, summary. Current: "(an authoritative `unknown`, from a permanently refused host or a later launch's host
      that cannot be read (R-6EKEX), replaces any prior status)". New: "(an authoritative `unknown`, from a permanently
      refused host, a later launch's host or a launch folder that cannot be read (R-6EKEX), or a later launch of a
      directly integrated agent that has not reported its status yet (R-N0Z5E), replaces any prior status)".
    - PR 3, detail. Current: "An `unknown` marked authoritative (`crates/farhelm-proto`, R-8F034) is the supervisor's
      answer for an agent whose host it refused for good (`crates/farhelm-supervisor/src/direct_agent`, R-N0Z5E), or
      whose later launch has a host it cannot read (R-6EKEX). No later refresh betters it until the supervisor looks at
      that host again, as its next start does." New: "An `unknown` marked authoritative (`crates/farhelm-proto`,
      R-8F034) is the supervisor's answer for an agent whose host it refused for good
      (`crates/farhelm-supervisor/src/direct_agent`, R-N0Z5E), for a session with a later launch's host or a launch
      folder that it cannot read (R-6EKEX), or for a later launch of a directly integrated agent that has not reported
      its status yet (R-N0Z5E). The last ends once that agent reports or its host is found gone. For the others, no
      later refresh betters it until the supervisor looks at that host again, as its next start does."
    - PR 5, detail. Current (from PR 3): "The last ends once that agent reports or its host is found gone." New: "The
      last ends once that agent reports or its host is found gone, and one that rests only on the unreadable launch
      folder ends once the folder can be read (R-WQRM7)."
    - PR 3, history: "(R-PR742, R-DGZFS): an authoritative `unknown` got a third cause, a later launch of a directly
      integrated agent that has not reported its status yet. As a provisional one it would have left the restored
      backup's status on screen. Unlike the first two causes it ends without another supervisor start."
19. **R-A2A3P [routine]**, `CONTRACT/session-status-row.md`, PR 3, completed in PR 5.
    - PR 3, summary. Current: "One whose status is lost for good (the supervisor refused its agent's host for good, or
      cannot read a later launch's host) also shows none". New: "One whose last known status is no longer reliable (the
      supervisor refused its agent's host for good, cannot read a later launch's host or the launch folder, or found a
      later launch that has not reported yet) also shows none".
    - Detail. Current: nothing on these cases. PR 3 adds: "The same holds for a directly integrated agent found after a
      restored backup, until it first reports its status (R-N0Z5E)." PR 5 adds: "The same holds while an unreadable
      launch folder leaves an ended or unanswered session unknown, until it can be read again (R-6EKEX)."
20. **R-4MQ7F [routine]**, `CONTRACT/agent-integration.md`, PR 3, completed in PR 5. Detail. Current: "If the supervisor
    refuses an agent's host for good, or cannot read a later launch's host (R-6EKEX), the helm drops the last known
    status instead." New, in its final form: "If the supervisor refuses an agent's host for good, cannot read a later
    launch's host, cannot read the launch folder and does not find the session's agent running (R-6EKEX), or found a
    later launch of a directly integrated agent that has not reported its status yet (R-N0Z5E), the helm drops the last
    known status instead." PR 3 leaves out "and does not find the session's agent running", which is not true before
    PR 5.
21. **R-6BT3F [routine]**, `CONTRACT/durability-and-upgrades.md`, PRs 3 and 5. Current: nothing on these cases.
    - PR 3, summary, add: "A directly integrated agent found this way shows as unknown until it reports its status."
    - PR 3, detail, add: "Farhelm drops the backup's status as soon as it finds such an agent, and keeps trying to reach
      it without a supervisor restart."
    - PR 5, detail, add: "While the launch folder cannot be read, agents that Farhelm reaches and that still run keep
      working, and other sessions are unknown until it can be read again."
22. **R-CZ0W6 [routine]**, same file, PR 5. Detail. Current: "The same holds for any agent when the supervisor cannot
    read a later launch's host, or cannot list its launch records in full (R-6EKEX)." New: "The same holds for any agent
    when the supervisor cannot read a later launch's host, or, for a session whose agent it does not find running, while
    it cannot list its launch records in full (R-6EKEX)."

#### Launch numbers and stored rows

23. **New rule [routine]**, `service/core/host_launch/INTERNALS.md`, "Restart's sequence", PR 2. No current rule. Mint
    its ID as the spec tree's conventions say.
    - Summary: "Restart's new launch number is higher than the row's and than that of every launch file of the session
      still on disk, and is chosen in the transaction that opens the launch, without changing the row first."
    - Detail: "Every recognized file of a launch counts, not only its `.host` record; tab records do not. Leftovers of a
      launch that a restored older database does not know then cannot collide with the new launch or be read as its
      failure (R-HWJTJ). Numbers stay sequential, since recovery orders launches by them, and running hosts carry them
      in their tags (R-HQJ57, R-PJ6RK)."
24. **R-N0C8H [routine]**, `store/CONTRACT.md`, PR 2 with a history entry; additions in PRs 4 and 5.
    - PR 2, detail. Current: "at a reload, or right before a Restart claims the next one
      (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, R-6EKEX), writes 0 too and saves nothing:
      a Restart that then fails puts back that 0." New: "at a reload
      (`crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`, R-PJ6RK;
      `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`, R-HQJ57), writes 0 too and saves nothing.
      When a failed Restart had kept the host of a launch later than the row's, its undo leaves the row launching, with
      no address and 0, instead of restoring the earlier launch's outcome and address, so the next start still looks at
      that launch (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, R-6EKEX)."
    - Where that sentence says when a row moves, PR 4 adds "when a refused Restart reconnects a later launch (R-BQ832)",
      and PR 5 adds "when the launch folder can be read again (R-WQRM7)".
    - Summary. Current: "(R-PJ6RK, R-HQJ57, R-6EKEX)". New: "(R-PJ6RK, R-HQJ57)" in PR 2; PR 4 adds R-BQ832 and PR 5
      adds R-WQRM7.
25. **R-ZRWZT [routine]**, same file, PR 4, completed in PR 5.
    - Summary. Current: "reload's move of a row to a later launch (R-HQJ57)". New: "moving a row to a later launch that
      runs (R-HQJ57, R-BQ832, R-WQRM7)". PR 4 leaves out R-WQRM7.
    - Detail. Current: "Reload's move of a row to a later launch clears the pair". New: "Moving a row to a later launch
      that runs clears the pair".

#### Recovery

26. **R-6EKEX [routine]**, `service/core/host_handover/CONTRACT.md`, PRs 2, 4 and 5. Summary unchanged.
    - PR 2. Current: "carries its transcript, after moving the row to its launch so that the new launch takes a later
      number." New: "carries its transcript."
    - PR 2. Current: "A Restart that is refused, or that fails definitively and is undone (R-C0AHZ), leaves the session
      treated the same." New: "A Restart that is refused, or that fails definitively and is undone (R-C0AHZ), leaves the
      session treated the same, also after a supervisor restart: when it had kept the host of a launch later than the
      row's, the undo leaves the row launching with no address, since that launch's number is then no longer above the
      row's (R-KZ016)."
    - PR 4, add after that: "A Restart refused because the agent it found is working reconnects the session to that
      agent instead (R-BQ832)."
    - PR 5. Current: "A launch directory that cannot be listed in full counts as such a launch for every session, since
      the listing may have missed the newest record." New: "While the launch directory cannot be listed in full, it
      counts as such a launch for every session except one whose own agent is reached and still runs: Restart stops the
      old agent before it starts the new one, so a running agent was not replaced. A terminal agent is excepted only if
      the scan also shows no live host of a later launch of its session. The other sessions recover once the directory
      can be listed (R-WQRM7). An excepted session is not looked at again then. When its agent ends before that, its
      exit is recorded, but the session lists as unknown until the directory can be listed, since its tabs are unknown
      too (R-06A3M)."
27. **R-WQRM7 [routine]**, same file, PR 5.
    - Summary. Current: "retries hosts it could not adopt, for passing reasons,". New: "retries hosts it could not
      adopt, for passing reasons, and a launch directory it could not list at startup,".
    - Detail. Current: nothing on the directory. Add: "A launch directory that could not be listed is read again on the
      same backoff. Sessions left unknown for that reason alone (R-6EKEX) and tabs whose records were missed (R-06A3M)
      then recover, without a start-up sweep (R-7NVTN). A single later host that cannot be read stays out of this."
28. **R-06A3M [routine]**, same file, PR 5. Current: nothing on an unlisted directory.
    - Summary, add: "While the launch directory could not be listed, a session's tabs are unknown, not absent (detail)."
    - Detail, add: "When the launch directory could not be listed in full at startup, the tabs of the sessions loaded
      then are unknown until recovery has read that session's tab records (R-WQRM7). Until then Stop's no-tabs guard
      refuses (R-JGQCF), and a Stop that may close tabs says that some could not be checked (R-R9KTJ)."
29. **R-PJ6RK [routine]**, `service/core/host_handover/INTERNALS.md`, PR 5. Detail. Current: "Re-adoption does not move
    a row, so such a host is adopted only by the next supervisor start, even if it becomes readable earlier (accepted,
    R-XJFA6)." New: "Re-adoption of one host does not move a row, so such a host is adopted only by the next supervisor
    start, even if it becomes readable earlier (accepted, R-XJFA6). Recovery of an unreadable launch directory does move
    rows (R-WQRM7)."
30. **R-S1W5K [routine]**, same file, PR 5.
    - Summary. Current: "A re-adoption try takes the lifecycle claim without waiting, re-checks the handle and
      generation, looks only at the handle's socket, and never installs after an orderly stop began." New: "One host's
      re-adoption try takes the lifecycle claim without waiting, re-checks the handle and generation, looks only at the
      handle's socket, and never installs after an orderly stop began; launch-directory recovery keeps the same fences
      over many sessions (detail)."
    - Detail. Current: nothing on recovery. Add a last paragraph: "Launch-directory recovery (R-WQRM7) works on many
      sessions at once, so it differs in what it looks at, not in its fences. It claims each session without waiting,
      also one it only finds tabs for, and leaves a busy one for its next try. It takes `host_adoption`, then
      `host_scan` exclusively, and only then reads which sockets the supervisor holds, so that no host started meanwhile
      is taken over. While a Restart has a session off the session map, its old host is not among them, so recovery
      scans nothing and tries again later. It installs a session or tab under the session map only after checking again
      that no stop has begun and that nothing replaced or adopted it meanwhile; a runtime it does not install is
      stopped, leaving the host as it was. It settles no reservation, ends no superseded host and sweeps nothing
      (R-7NVTN)."
31. **R-T4JF9 [routine]**, same file, PR 3, completed in PR 5. Detail. Current: nothing on this. PR 3 adds: "The second
    reload also keeps why a session's status is unknown." PR 5 makes it: "The second reload also keeps why a session's
    status is unknown and which sessions' tab records could not be listed."
32. **R-HQJ57 [routine]**, `service/core/host_launch/INTERNALS.md`, PRs 3 and 5. Detail.
    - PR 3. Current: "a host whose tag names its launch moves the row to that launch, which then awaits confirmation as
      below". New: "a host whose tag names its launch moves the row to that launch, and reload confirms the launch and
      adopts that host from the same check, without asking the socket again".
    - PR 5. Current: "A launch directory that cannot be listed in full leaves every session's later launches unknown,
      which R-6EKEX covers." New: "R-6EKEX covers a launch directory that cannot be listed in full."
33. **R-1PMHJ [routine]**, `direct_agent/INTERNALS.md`, PRs 3, 4 and 5.
    - PR 3, detail. Current: "Before that, reload brings a row that an older database left behind up to its newest
      verified later launch (R-HQJ57)." New: "Before that, reload brings a row that an older database left behind up to
      its newest verified later launch, and adopts that launch's host from the check that verified it (R-HQJ57)."
    - PR 4, summary. Current: "(using the confirmed socket, or a launch record under R-HQJ57 when the launch is
      unconfirmed or a later one is recorded)". New: "(using the confirmed socket, a launch record under R-HQJ57 when
      the launch is unconfirmed or a later one is recorded, or the host a refused Restart read, R-BQ832)".
    - PR 4, detail. Current: nothing on this. Add after "it retries only input the host never accepted.": "A Restart
      refused because the agent in the host it read is working adopts that host the same way (R-BQ832)."
    - PR 5, detail, add after that: "While the launch directory cannot be listed in full, reload asks a confirmed row's
      socket once, under the same folder, tag and checkpoint checks, and starts a runtime only if the host reports its
      agent still running (R-6EKEX). Once the directory can be listed, recovery finds hosts as a reload does (R-WQRM7)."
34. **R-JNRMR [routine]**, `service/core/host_launch/CONTRACT.md`, PR 5. Detail. Current: "(today `serve`'s reload and
    the startup reclaim, R-ZBTJ4)". New: "(today `serve`'s reload, the startup reclaim, R-ZBTJ4, and launch-directory
    recovery, R-WQRM7)".
35. **R-DCCV6 [confirmed]**, `CONTRACT/global.md`, PR 5. The case of an unsaved undo keeps its text.
    - Summary. Current: "(one exception in detail: a directly integrated agent's failed Restart whose undo cannot be
      saved)". New: "(two exceptions in detail: a directly integrated agent's failed Restart whose undo cannot be saved,
      and a launch folder that cannot be read when the supervisor starts)".
    - Detail. Current: "One case is not accepted: when". New: "Two cases are not accepted. First, when". Add after that
      paragraph: "Second, when the supervisor cannot read its launch folder at its start, the running agents it still
      reaches keep working, and it goes on trying to read the folder, so that the other sessions recover without another
      supervisor restart (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, R-6EKEX, R-WQRM7).
      This asks for no recovery from any other filesystem failure."
    - History, `spec-lore/HISTORY.md`: "2026-12-26 (R-DCCV6): the maintainer approved a second exception to the
      healthy-filesystem allowance, amending the 2026-12-24 entry that made a failed Restart's unsaved undo the only
      one: a launch folder that cannot be read at a supervisor start no longer makes every session unknown until the
      next start; source: the `TODO.md` entry "Narrow unreadable past-launches folder failures, recover automatically,
      …", plan `post-restore-recovery-follow-ups`."

#### Stop's notice about tabs

36. **R-R9KTJ [routine]**, `service/sweep/CONTRACT.md`, PR 5.
    - Summary. Current: "Stop includes dead-but-unreaped tabs, tries the remaining tabs after a close failure, and
      returns unresolved cleanup in `SessionStopped.notice`, shown by the GUI." New: "Stop includes dead-but-unreaped
      tabs, tries the remaining tabs after a close failure, and returns unresolved cleanup, or that open tabs could not
      be checked (R-06A3M), in `SessionStopped.notice`, shown by the GUI."
    - Detail. Current: nothing on this. Add after the first sentence: "When the session's tab records could not be
      listed at startup (R-06A3M), a Stop without the no-tabs guard closes the tabs it knows and says in the same notice
      that others could not be checked."
37. **R-PHXYW [routine]**, `CONTRACT/sessions-lifecycle.md`, PR 5.
    - Summary. Current: "the reply names the failed tabs". New: "the reply names the failed tabs, or says that open tabs
      could not be checked".
    - Detail. Current: nothing on this. Add: "When Farhelm could not read a host's folder of past launches, it cannot
      tell which tabs a session has until it can (R-06A3M). A Stop that may close tabs then still stops the agent and
      closes the tabs Farhelm knows of. Its notice says that other open tabs could not be checked, without naming any.
      Those keep running, and are listed again once the folder can be read."
38. **R-068V0 [routine]**, `crates/farhelm-helm/src/notices/CONTRACT.md`, PR 5.
    - Summary. Current: "about tabs it could not close". New: "about tabs it could not close or check".
    - Detail. Current: "saves its notice of tabs it could not close the same way". New: "saves its notice of tabs it
      could not close or check the same way".
    - Detail. Current: "A late Stop that closed every tab adds nothing." New: "A late Stop with no such notice adds
      nothing."
39. **R-W8CDF [routine]**, `CONTRACT/terminal-tabs.md`, PR 5. Summary unchanged. Detail. Current: nothing on this. Add:
    "If the host's launch folder cannot be read when the supervisor starts, a session's earlier tabs keep running but
    are not listed until it can be read again. They then come back without another supervisor restart (R-06A3M)."

#### OMP notice

40. **R-KK4K6 [routine]**, `service/status/INTERNALS.md`, PR 1.
    - Summary. Current: "Record OMP reporter notices when recorded reporter is older or differs; missing/unreadable
      files record nothing." New: "Record OMP reporter notices when the recorded reporter is absent or older, or the
      installed file differs; a missing or unreadable file alone records nothing."
    - Detail. Current: "the kind is recorded for an OMP launch whose recorded reporter is older than this build's, or
      whose installed reporter file is there with different contents. A missing or unreadable reporter file records
      nothing." New: "the kind is recorded for an OMP launch with no recorded reporter (the notice then says that
      Farhelm cannot verify it, and blames no version), one whose recorded reporter is older than this build's, or one
      whose installed reporter file is there with different contents. For a launch recorded with this build's reporter,
      a missing or unreadable reporter file records nothing."
41. **R-KX083 [routine]**, `CONTRACT/harness-omp.md`, PR 1.
    - Summary. Current: "An OMP launch whose conversation reporter does not match the running Farhelm gets a
      session-tracking notification; it is the only refused conversation report that notifies." New: "An OMP launch
      whose conversation reporter does not match the running Farhelm, or was not recorded (such as after restoring an
      older backup), gets a session-tracking notification; it is the only refused conversation report that notifies."
    - Detail. Current: nothing on this. Add: "For a launch with no recorded reporter it says that Farhelm cannot verify
      the reporter. For any other launch, a missing or unreadable reporter file does not notify."
42. **R-EZETZ [routine]**, `CONTRACT/notifications-notices.md`, PR 1.
    - Summary. Current: "(exception: the OMP reporter mismatch, R-KX083)". New: "(exception: OMP's unverified or
      mismatched reporter, R-KX083)".
    - Detail. Current: "The one refused report that notifies is OMP's reporter mismatch (R-KX083, in the harness-omp
      part)." New: "The one refused report that notifies is one from an OMP launch whose reporter is unverified or
      mismatched (R-KX083, in the harness-omp part)."

#### Manifests

All routine.

43. `service/core/host_launch/CONTRACT.md`, PR 2. Currently claims `host_restarts.rs` and `host_tabs.rs` but not
    `host_relaunches.rs`. Add an `[[owns]]` entry with `path = "crates/farhelm/tests/e2e/host_relaunches.rs"`,
    `tag = "permanent"`, and the `reason` its sibling `host_restarts.rs` has.
44. `direct_agent/CONTRACT.md`, PR 4: add `"R-CRBR1"` to `implements_rules`.
45. `service/core/host_handover/CONTRACT.md`, PR 5: add `"R-CR7XB"` and `"R-4MQ7F"` to `implements_rules`.

### Planning checklist of concerns

Check each answer against the real diff, and look into any new "yes".

- **R-3BX7G, supervisor wire: yes, meaning only.** `unknown_authoritative` gets a new cause, and `SessionStopped.notice`
  a second kind of content. No shape or version changes, and protocol 113 and later already read both. Opened:
  `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-helm/src/session_list/CONTRACT.md`,
  `crates/farhelm-helm/src/notices/CONTRACT.md`.
- **R-6D400, host wire: yes, adoption only.** PRs 3 to 5 change when a host is probed, adopted and replayed. No frame,
  tag, checkpoint or snapshot changes. Opened: `crates/terminal-host/SPEC.md` and its CONTRACT,
  `crates/agent-host/CONTRACT.md`, `hosts/CONTRACT.md`.
- **R-RDJKN, release site and web: no.**
- **R-ZM4W8, persisted state: yes.** `sessions.generation` can jump, rows move in recovery and on a refused Restart, and
  an undone Restart can leave a row launching. No schema change. Opened: `store/CONTRACT.md`, the launch module's
  CONTRACT, `CONTRACT/durability-and-upgrades.md`.
- **R-QMPWJ, running sessions: yes.** Matching, reuse, the live check and numbering. Opened:
  `SHARED/running-sessions.md`, the host handover, host launch and direct agent specs, `CONTRACT/harness-omp.md`, the
  terminal-host and agent-host CONTRACTs.
- **R-C5698, installer and updater: no.**
- **What survives a restart: yes.** R-6BT3F, R-CZ0W6 and R-T4JF9.
- **Command line and what agents see: help and manual text only.** No new command or flag. `farhelm agent restart` can
  be refused in one more case (R-CRBR1).
- **Destructive action: yes.** Restart gets a stricter check, Delete one more reason to ask, and Stop one more refusal.
  Opened: `CONTRACT/destructive-consent.md`, `CONTRACT/sessions-restart.md`, `CONTRACT/sessions-lifecycle.md`,
  `service/sweep/CONTRACT.md`.
- **Outbound connection, credential or trust decision: no.**
- **Per-harness or per-provider branch in shared code: no.**

## Release note

No release note needed.
