# Restoring a backup keeps newer work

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
`cargo xtask records path plan/restored-backup-keeps-newer-work` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/restored-backup-keeps-newer-work/` pull requests. If it does not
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

- Status file: `farhelm-plan-restored-backup-keeps-newer-work-watchdog.json` in the parent directory of the executing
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

When Farhelm's two databases no longer match, the app tells the user to restore both from the same backup. Today that
advice can cost work done since the backup. The next start deletes the files attached to sessions the backup does not
list. An agent restarted since the backup keeps running but is shown as ended, so Restart stops it without asking and
can then fail. After this plan, attachments of unknown sessions stay on disk, and such an agent is found and shown as
running, so the usual questions apply.

The plan also closes a related rare gap: a refused retry of a create can no longer mark a session as failed after the
user restarted it. The findings are `startup-sweep-deletes-attachments-after-db-restore.md`,
`restart-stops-hidden-working-agent-unasked.md` and `refused-retry-marks-running-session-failed.md`.

## Acceptance criteria

- After a start on an older, empty or replaced `supervisor.db`, the attachment folder of every session it does not list
  is still there, unchanged, and the log names it. Restoring the right database makes those files available again.
  (`startup-sweep-deletes-attachments-after-db-restore.md`)
- A folder that a Delete set aside is still removed once its session is gone, and leftovers of interrupted uploads to
  known sessions are still cleaned up. (same finding)
- With a backup older than a session's last Restart, the next start finds the agent that Restart started. The session
  lists its real status, its terminal or chat works, and Restart asks first if the agent is working. This holds for
  terminal agents and directly integrated ones, for a backup several Restarts old, and whatever the backup says about
  the session, running or ended. (`restart-stops-hidden-working-agent-unasked.md`)
- The next Restart of such a session succeeds the first time. (same finding; also the queued
  `restored-db-hides-newer-run-and-fails-restart.md`)
- If something may still run for the newer Restart but cannot be read, the session shows as unknown, whatever the backup
  or the app's last known status says, and nothing is recorded about it. (same finding)
- If the newer agent's host is gone, the session is judged from the backup's record as at any start. One it has as ended
  stays so; one it has as running shows as exited, or as interrupted after a reboot. (same finding)
- A refused retry of a create leaves a session that was restarted meanwhile exactly as it is.
  (`refused-retry-marks-running-session-failed.md`)

## Settled decisions

**Decided by the maintainer** (`TRIAGE_OUTCOMES.md`, 2026-12-24)

- To "Should Farhelm close the rare gaps that leave a secret or permission in place, or destroy files and work?" the
  maintainer chose "Close them all": "Each gets its smallest fix."
- Attachments: "Keep unknown folders and log it".
- Hidden agent: "Recognize the newer running agent at startup". "It also fixes a queued item outside this bucket." "The
  rule states the behavior."
- Refused retry: "One added condition".
- Every fix is "Covered by a test."
- 2026-12-24, on the planning page: a session may show the backup's permission mark until its next Restart, even when
  the running agent's permissions differ.

**Repository constraints**

- No start-up sweep may be added or widened without approval (R-7NVTN). This plan narrows one and adds none. Finding the
  newer agent ends nothing by itself.
- Only the supervisor that owns the state directory contacts hosts (R-5ZC3K, R-1PMHJ). A read-only reload changes
  nothing.
- A host that may run but cannot be used is never treated as gone (R-6EKEX).
- A tag, not a guess, says which session and launch a host belongs to (R-YZJ61). Farhelm never takes a run on uncertain
  evidence and never repeats its prompt (R-1PMHJ).
- Restart may stop an idle, waiting or unknown agent unasked (R-ZHVGQ). That stays.

**The planner's choices**

- _Bring the session's row up to the newer launch, then let the existing recovery do the rest._ A crash in the middle of
  a Restart already leaves a row that names a new launch with no address, and reload already recovers from it, for both
  kinds of agent. Writing exactly that state for a found newer launch needs no second recovery path.
- _Only a live host whose tag names the session and a later launch moves the row._ The newest such launch wins. An older
  live host is then ended by the existing rule for replaced hosts (R-SC37A), as after a crash.
- _The row keeps the backup's launch settings and conversation._ The newer ones are lost with the newer database, so the
  session can show the backup's permission mark until its next Restart, which uses the backup's settings. The running
  agent is unaffected, and the conversation, model and effort it reports are recorded as usual. There are two
  exceptions, because the backup lacks what the later launch recorded about itself. An OMP agent's reports are refused,
  with the usual notification, until its next Restart (R-KZNCQ, R-KX083). And the launch gets no warning if its agent
  never reports a conversation (R-AX2Y8).
- _An unreadable newer host makes the row count as launching, in memory only._ The backup's record describes an earlier
  launch, so none of it may speak: not an exit, a failure or an interruption, nor the marks that say no host is left. A
  launching row with no address already lists as unknown and records nothing, for both kinds of agent, so the rules on
  which status wins need no new case.
- _That unknown is marked authoritative._ For an ordinary unknown the app keeps the last status it knew (R-PR742), which
  can be the "exited" this plan removes. The existing mark makes the app show unknown.
- _Unknown attachment folders are not touched at all_, not even their unfinished uploads. They stay until the right
  database is restored or the user removes them, and each start logs them again.
- _The identity-mismatch message is not changed._ What it advises becomes safe.
- _The Restart consent check is not changed._ With the agent recognized, the check sees its real status.

**Fallbacks**

- If moving the row cannot be saved, or this start may not write, treat the newer host like one that cannot be read:
  unknown, nothing recorded, tried again at the next start.
- If a host's kind (terminal or directly integrated) differs from the row's, leave the row as it is and log it.

## Implementation outline

**Attachments.** `reconcile_at_startup` in `crates/farhelm-supervisor/src/attachments.rs` removes three kinds of
leftovers. Replace the last branch, which deletes a whole folder whose name is not a known session, with a `warn!` that
names the folder and says it was kept. Delete moves the folder into the quarantine folder before it removes the
session's row (`crates/farhelm-supervisor/src/service/teardown.rs`), so an interrupted Delete never leaves such a
folder. `reconcile_quarantine` and `sweep_staging` stay as they are. Rewrite the function's documentation, which names a
restored database as a reason to delete, and the comment at its call in `core.rs`.

**The newer agent.** `reload_sessions_with_hosts` in `crates/farhelm-supervisor/src/service/core.rs` loads the rows,
marks sessions a reboot interrupted, and calls `host_handover::attribute_host_rows`. After the reboot step, and only
when the supervisor owns the state directory:

- _Terminal agents._ `attribute_host_rows` (`crates/farhelm-supervisor/src/service/core/host_handover.rs`) already scans
  every host and reads its tag. For each row, go through its later launches, newest first, by tag and by launch record.
  A gone host is passed over. The first other one decides: a live host whose tag names that launch is the answer, and
  one that may run but cannot be read stops the search.
- _Directly integrated agents._ They have no scan (R-1PMHJ forbids one), so go by launch records, newest first. Ask
  `direct_agents::find_recorded_launch_host` about each later one, without ending anything (`end_starter` false). `Gone`
  moves on to the next, `Matched` is the answer, `Unresolved` stops the search.
- _Listing the records._ Make `earlier_recorded_generations` return all recorded generations of the session's agent,
  newest first, and let each caller keep the earlier or the later ones. A listing that could not be read in full counts
  as "may run, cannot be read".
- _Found._ A new store method sets the row to the state `begin_relaunch_named` leaves behind: the found generation,
  `launching`, no address, and the columns that describe one launch cleared. It keeps the launch and the conversation.
  It clears a direct agent's saved model and effort to SQL `NULL`: the running agent reports its own pair, and one it
  carried from the Restart has position zero, which would never replace a stored pair (R-ZRWZT, R-K32D7). It applies
  only if the row still has the generation that was read. Update the in-memory row too. From there the existing code
  confirms the launch and adopts its host: by tag for a terminal agent, through `awaits_confirmation` and
  `reloaded_launch_host` for a direct one.
- _May run, cannot be read._ Store nothing. In this pass's in-memory copy, make the row `launching` with no address and
  clear `failed_before_host` and `launch_boot_ended`, which describe the backup's launch. A terminal agent gets an
  unavailable handle for the unread socket. A direct agent gets no runtime, and the lookup of its own unconfirmed launch
  is skipped, so that an older host is not adopted instead. Keep one flag for this on the entry's `RunCells`, in memory
  only. `entry_info` in `service/status.rs` sets `unknown_authoritative` for an unknown status when that flag is set, as
  it does for a host refused for good. `session_status` itself does not change. Every reload must reach this answer,
  `serve`'s second one included. That reload loads the backup's row again, keeps the first reload's handle and skips its
  socket (R-T4JF9), so carry over that the handle stands for a later launch, and treat the row the same way again.

`launch_scoped` needs a value for the newer launch, since neither the tag nor the record holds it. Record it as scoped
on Linux and unscoped on macOS, as `Supervisor::scope_selected` decides. An earlier release may have started that launch
on Linux without a scope (R-CEY1Z). Recording one is still safe: a named scope that is not seen live keeps the full
process sweep (R-V41AF).

**The failed Restart.** With the row on the newer generation, the next Restart takes the one after it, so it no longer
meets the running launch's record. Records of later launches whose hosts are gone are already removed by
`settle_outstanding_launches` before the generation is taken. While a newer terminal host cannot be read, its
unavailable handle makes Restart refuse before it takes a generation. A direct agent's Restart ends earlier hosts and
removes their records first (R-BQ832). That closes the queued finding's route, so the unwind in `host_restart.rs` is not
changed.

**Refused retry.** `settle_create_refusal_retaining_session` in `crates/farhelm-supervisor/src/store.rs` checks the
row's outcome but not its generation, unlike `delete_untouched_retry` and `restart_pending_launch`. Add
`AND generation = 0`. A restarted row then matches nothing, and the existing failure path in `retain_failed_create`
(`core.rs`) already keeps the row, the pending reservation and the listed session as they are.

No new stored field, file or message is needed. An unreadable newer host stays so until the next supervisor start, even
if it answers earlier, because the retry adopts only the row's own launch or an earlier one (R-S1W5K).

**Out of scope:** recovering the newer launch settings or conversation, sessions the backup does not list at all (their
agents keep running unlisted, R-QGMNC), offering to clean up kept attachment folders, and any change to the restore
advice.

## Pull requests

1. `plan/restored-backup-keeps-newer-work/01-keep-attachments`:
   `fix(supervisor): keep attachments of sessions the database lacks`
   - Finding: `startup-sweep-deletes-attachments-after-db-restore.md`.
   - Narrows the start-up cleanup as above.
   - Rules: R-FGZ0Q.
   - Tests: in `attachments.rs`, an unknown folder with a file and an unfinished upload survives, including with no
     known session at all, and a parked folder of a deleted session still goes. In
     `crates/farhelm/tests/e2e/attachment_uploads.rs`,
     `startup_reconciliation_sweeps_staging_and_keeps_published_attachments` changes its expectation for the unknown
     folder, and its comment with it. In `attachments.rs`, `reconciliation_removes_orphans_and_quarantined_directories`
     keeps only its quarantine case, with a new name and comment.
   - Changelog fragment (`fixed`), ledger and queue bookkeeping. The queued `attachment-orphan-test-has-no-orphan.md`
     asks that test to prove a deletion that this PR removes. It has no triage outcome. This PR makes it moot, removes
     that file and its index line, and says so in its description.
2. `plan/restored-backup-keeps-newer-work/02-find-newer-agent`:
   `fix(supervisor): find an agent restarted after the restored backup`
   - Finding: `restart-stops-hidden-working-agent-unasked.md`.
   - Moves the row forward and adopts the host, for both kinds of agent, and shows an unreadable one as unknown.
   - Rules: a new rule in `CONTRACT/durability-and-upgrades.md`; R-PJ6RK, R-HQJ57, R-1PMHJ, R-6EKEX, R-PR742, R-DGZFS,
     R-8F034, R-N0C8H, R-ZRWZT.
   - Tests in `crates/farhelm/tests/e2e/host_relaunches.rs`, by copying the closed database aside, restarting the
     session and putting the copy back: the agent keeps its process and lists as running; Restart without consent is
     refused while it works; the next Restart succeeds at once; the same with a backup two Restarts old, and with one
     that lists the session as ended. In `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`: the same
     recovery through the launch record without repeating the prompt, and a gone newer host. For both kinds, an
     unreadable newer host lists as an authoritative unknown when the backup has the session as running, exited,
     interrupted by a reboot and failed to start; a Delete that shows an ended agent is refused; an older live host is
     not adopted instead; and the stored row is unchanged, all checked after `serve`'s second reload. The same when
     moving the row cannot be saved. With two later launches, the newest one that is not gone decides: live moves the
     row, unreadable leaves it unknown. A found launch without a scope is still swept in full. An OMP report on a found
     launch is refused and notifies. A store test that the row moves only from the generation that was read, and clears
     the choices, so that a pair the newer launch carried unchanged, at position zero, is saved.
   - Changelog fragment (`fixed`), ledger and queue bookkeeping. This PR also fixes the queued
     `restored-db-hides-newer-run-and-fails-restart.md`, which has no triage outcome. It removes that file and its index
     line, as `review_feedback_queue/AGENTS.md`, "Lifecycle", requires, and its description says so.
3. `plan/restored-backup-keeps-newer-work/03-refused-retry`:
   `fix(supervisor): keep a restarted session when its create is refused`
   - Finding: `refused-retry-marks-running-session-failed.md`.
   - Adds the generation condition.
   - Rules: none. R-N0C8H and R-CF6Z6 become true in this case.
   - Tests: a store test with a row that a Restart moved to generation 1 and left launching. The refusal changes neither
     the row nor the reservation, while a generation 0 row is still retained as an error.
   - Changelog fragment (`fixed`), ledger and queue bookkeeping.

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

- R-7NVTN (`INTERNALS.md`): no new or wider start-up sweep. PR 1 narrows one.
- R-CH45P (`INTERNALS.md`): kept attachment folders grow only through a rare, explicit user action.
- R-3N6VC, R-A24HN, R-Z73JE (`CONTRACT/attachments.md`): where attachments live, and that Delete removes them.
- R-9BG71 (`CONTRACT/destructive-consent.md`): a Restart whose prompt did not mention a running agent is refused while
  the agent works. PR 2 makes this hold after a restore.
- R-ZHVGQ, R-2AHS7 (`CONTRACT/sessions-restart.md`): Restart asks only about a working agent, by the supervisor's
  reading.
- R-5519D, R-CZ0W6, R-M2A6W, R-5CAC5, R-XJFA6 (`CONTRACT/durability-and-upgrades.md`): agents outlive the supervisor, no
  exit is invented, and no database is damaged.
- R-ZS4XF, R-QGMNC, R-WQRM7 (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`) and R-S1W5K
  (`INTERNALS.md` beside it): an older database costs no running terminal; unlisted sessions' hosts keep running; a
  retry adopts only the row's own launch or an earlier one. Unchanged.
- R-X6EM7 (`crates/terminal-host/CONTRACT.md`): an unreadable host keeps running; its terminal is unavailable, not gone.
- R-CEY1Z, R-V41AF, R-VWAAM (`CONTRACT/process-cleanup.md`): launches from earlier releases may have no scope; any doubt
  keeps the full sweep.
- R-75ND8, R-6HGQG (`CONTRACT/sessions-restart.md`): Restart resumes the conversation the agent last reported, also
  after its row moved.
- R-5ZC3K, R-X4F82, R-PQ01D, R-HR1TV, R-T4JF9, R-S3JXN, R-XA5BZ
  (`crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`): the scan, matching and reclaim rules.
- R-YZJ61, R-RZ3CE, R-BB0YW, R-RDTSP (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`): tags bind a
  host to a launch; Restart settles newer starts and checks consent twice.
- R-H2XE3, R-SC37A (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`): converging after a crash,
  and ending replaced hosts.
- R-BQ832, R-K32D7 (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): a direct agent's Restart settles all
  recorded hosts; a model or effort switch is saved.
- R-HSF8C, R-DS43B (`crates/farhelm-supervisor/src/store/CONTRACT.md`): an empty address means not confirmed; a refused
  create's retained row.
- R-BDDCN, R-CF6Z6 (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`), R-N0Z5E
  (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): which status wins, and that an Error counts as ended only
  on real evidence. Their texts stay: a row whose later launch cannot be read counts as launching, so it has no recorded
  outcome or proof for them to judge.
- R-RNNTW (`crates/farhelm-supervisor/src/installation/CONTRACT.md`): launch marks follow the row's launch.
- R-KZNCQ, R-KX083 (`CONTRACT/harness-omp.md`), R-KNZ9K, R-AX2Y8 (`CONTRACT/notifications-notices.md`): OMP's reports
  need proof of the launch; lost tracking is shown on the session; the silent-hook clock.
- R-CMP9H (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`): columns that describe one launch are cleared.
- R-RATX7 (`CONTRACT/durability-and-upgrades.md`): after a reboot, a session last known running is interrupted.
- R-SZKEH (`crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`): the reclaim leaves every host of a
  known session.
- R-B7Q33, R-PE5YE, R-X3YRS (`CONTRACT/session-status-row.md`): what the permission mark means and what corrects it.

### Must change

- **R-FGZ0Q** (`CONTRACT/attachments.md`), PR 1. The detail is retitled "Stop and start-up keep attachments", and
  `enforced_by` names PR 1's test of an unknown folder.
  - Current summary: "Stop does not remove attachment files."
  - Planned summary: "Neither Stop nor a supervisor start removes a session's attachment files, even if the supervisor's
    database does not list the session (such as an older one restored from a backup)."
  - Current detail: "Only deleting the session removes them."
  - Planned detail: "Only deleting the session removes them. If the supervisor starts with a database that does not list
    a session, for example an older one restored from a backup, that session's attachment folder is kept and logged at
    every start. It stays until the user removes it, or until a database that lists the session is restored and the
    session is deleted."
  - Follows from the settled decision.
- **New rule, in `CONTRACT/durability-and-upgrades.md`**, under "How supervisors come back", PR 2.
  - Planned: "After an older supervisor database is restored, a session whose agent still runs from a later Restart
    shows that agent and its real status, so Restart asks as usual. If something from a later Restart may still run but
    cannot be read, the session shows as unknown, not as ended." Detail: "The session keeps the backup's launch
    settings, so the settings and permission mark shown may not be those of the running agent (R-B7Q33). It keeps the
    backup's conversation until the running agent reports a newer one, so a Restart before that may resume the older
    conversation. An OMP agent's reports are refused until its next Restart, with a notification, because the backup
    lacks the launch facts they are checked against (R-KZNCQ, R-KX083), and a launch found this way gets no silent-hook
    warning (R-AX2Y8). A direct agent's model and effort come from the running agent; if it has none saved, the backup's
    launch settings apply (R-ZRWZT). The newer values were lost with the newer database (R-K25S1). If the later agent's
    host is gone, the session is judged from the backup's record as at any start: one recorded as ended stays so
    (R-CZ0W6), and one recorded as running shows as exited or, after a reboot, as interrupted (R-RATX7). Sessions the
    backup does not list stay unlisted (R-QGMNC)."
  - Follows from the settled decision ("Rules to change: the rules on reloading sessions at startup, next to R-9BG71").
    The maintainer accepted on the planning page on 2026-12-24 that the permission mark can be the backup's (R-B7Q33).
- **R-PJ6RK** (`crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`), PR 2.
  - Current: "Reload matches each host row to a host by tag, else by the socket the row names (its `terminal_address`,
    or its own generation's launch record, never an earlier one's)."
  - Planned: "Reload first looks at a row's later launches, newest first and passing over gone hosts (only a restored
    older database leaves any): a live host with that launch's tag moves the row to it, one that cannot be read ends the
    search and moves nothing; it then matches each host row to a host by tag, else by the socket the row names (its
    `terminal_address`, or its own generation's launch record, never an earlier one's)." Detail: the row is left as a
    Restart leaves it before its confirmation. If the newest later launch that is not gone cannot be read, the row is
    not moved, even when an older later launch is live (R-6EKEX). Re-adoption does not move a row, so such a host is
    adopted only by the next supervisor start, even if it becomes readable earlier (accepted, R-XJFA6).
  - Follows from the settled decision.
- **R-6EKEX** (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`), PR 2.
  - Current summary: "Its unavailable handle records nothing durable, lists an unsettled session as unknown and makes
    verbs refuse."
  - Planned: "Its unavailable handle records nothing durable, lists an unsettled session (or any session, when the host
    is of a later launch than the row's) as unknown and makes verbs refuse." Detail adds: "A row that an older database
    left behind can have a later launch whose host cannot be read. What the row records then describes an earlier
    launch, so the reload treats the row, in memory only, as launching with no address and no proof that a host is gone.
    `serve`'s second reload keeps that treatment with the handle (R-T4JF9). Its unknown is authoritative (R-PR742). A
    direct agent's row is treated the same and gets no runtime."
  - Follows from the settled decision.
- **R-PR742** (`crates/farhelm-helm/src/session_list/CONTRACT.md`) and **R-8F034** (`crates/farhelm-proto/CONTRACT.md`),
  PR 2.
  - Current: both name one cause of an authoritative unknown, "a permanently refused host".
  - Planned summaries: "a permanently refused host, or a later launch's host that cannot be read (R-6EKEX)". R-PR742's
    detail: "An `unknown` marked authoritative (`crates/farhelm-proto`, R-8F034) is the supervisor's answer for an agent
    whose host it refused for good (`crates/farhelm-supervisor/src/direct_agent`, R-N0Z5E), or whose later launch has a
    host it cannot read (R-6EKEX). No later refresh of that run will better it." The field and the app's handling stay
    the same; the field's code comment follows.
  - Follows from the settled decision.
- **R-DGZFS** (`crates/farhelm-helm/src/session_list/INTERNALS.md`), PR 2.
  - Current summary: "an authoritative `unknown` from a permanently refused host replaces the prior status (R-PR742)."
    Current detail: "only the authoritative `unknown` of a direct agent whose host was refused for good does."
  - Planned summary: "an authoritative `unknown` replaces the prior status (R-PR742)." Planned detail: "only an
    authoritative `unknown` does (its causes: R-PR742)."
  - Follows from the settled decision.
- **R-N0C8H** (`crates/farhelm-supervisor/src/store/CONTRACT.md`), PR 2.
  - Current summary: "cleared when a relaunch opens a generation".
  - Planned: "cleared when a relaunch opens a generation or reload moves the row to a later launch (R-PJ6RK, R-HQJ57)".
    The detail names the new method beside `begin_relaunch_named`.
  - Follows from the settled decision.
- **R-ZRWZT** (same file), PR 2.
  - Current summary: "Plain Restart keeps the pair, Restart with clears it, and only a definitive abort restores it."
    Current detail: "`begin_relaunch_named` keeps and returns the pair for plain Restart, resetting its position to zero
    for the fresh host."
  - Planned summary: "Plain Restart keeps the pair, Restart with and reload's move of a row to a later launch (R-HQJ57)
    clear it, and only a definitive abort restores it." Planned detail: the same sentence, followed by "Reload's move of
    a row to a later launch clears the pair to SQL `NULL`. That launch's host may run with a pair the row never saw, and
    a carried pair reports position zero, which could not replace a stored one."
  - Follows from the settled decision.
- **R-HQJ57** (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`), PR 2.
  - Current summary: "unconfirmed direct-agent reload/retry recovers only a verified current-launch match (R-1PMHJ;
    detail)."
  - Planned summary adds: "Reload first moves a direct agent's row to its newest later launch that is not gone, if that
    launch's recorded host is verified by its tag." Detail: later records are read newest first; a gone host is passed
    over; one that cannot be settled ends the search, starts no runtime for the row and records nothing. A retry never
    does this.
  - Follows from the settled decision.
- **R-1PMHJ** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), PR 2.
  - Current summary: "using the confirmed socket, or the launch record under R-HQJ57 when unconfirmed". Planned: "using
    the confirmed socket, or a launch record under R-HQJ57 when the launch is unconfirmed or a later one is recorded".
  - Current detail: "If the address is empty, reload and a keyed retry use the session's recorded launch evidence under
    R-HQJ57: the record of the row's own launch generation, while that launch is still awaiting confirmation."
  - Planned: the same sentence, followed by "Before that, reload brings a row that an older database left behind up to
    its newest verified later launch (R-HQJ57)."
  - Follows from the settled decision.

### Concern answers

- R-3BX7G (wire): no change of format. The existing `unknown_authoritative` field is set in one more case, and every
  peer already handles it. Contracts: `crates/farhelm-proto/CONTRACT.md`,
  `crates/farhelm-helm/src/session_list/CONTRACT.md`.
- R-6D400 (running hosts, adoption): yes. Reload adopts hosts it used to leave. It does so through the existing adoption
  code, with no new frame, tag or snapshot. Contracts: `crates/terminal-host/SPEC.md`, `crates/agent-host/CONTRACT.md`.
- R-RDJKN (site and feedback): no.
- R-ZM4W8 (persisted state): yes. A row can now move to a later generation at start-up, and attachment folders without a
  row survive. No schema or file format changes, and the moved row has a state every build already writes and reads.
  Contracts: `crates/farhelm-supervisor/src/store/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`.
- R-QMPWJ (older sessions): yes. The newer host may have been started by any earlier build. It is recognized by its
  existing tag and record; an unreadable one is left alone. Contract: `SHARED/running-sessions.md`.
- R-C5698 (installer, updater, uninstall): no.
- What an older or newer component sees: no new format; see R-ZM4W8.
- What survives a restart: yes; see R-ZM4W8.
- Installer, updater, bundle or release site: no.
- Commands agents are taught, or what an agent sees: no. Status output becomes correct after a restore.
- Outbound connection, credential, trust decision or destructive action: yes. A start-up deletion is removed, and
  Restart no longer stops a hidden agent unasked. Contract: `CONTRACT/destructive-consent.md`.
- A branch per harness or provider outside its place: no. The code branches on the kind of host, as reload already does.

### Routing

- `scripts/spec-for crates/farhelm-supervisor/src/attachments.rs crates/farhelm/tests/e2e/attachment_uploads.rs`
- `scripts/spec-for crates/farhelm-supervisor/src/service/core.rs crates/farhelm-supervisor/src/service/core/host_handover.rs crates/farhelm-supervisor/src/service/core/host_launch.rs crates/farhelm-supervisor/src/service/core/host_restart.rs crates/farhelm-supervisor/src/service/core/direct_agents.rs crates/farhelm-supervisor/src/store.rs`
- `scripts/spec-for crates/farhelm-supervisor/src/service/status.rs crates/farhelm-proto/src/lib.rs crates/farhelm-helm/src/session_cache.rs`
- `scripts/spec-for --part attachments`
- `scripts/spec-for --part durability-and-upgrades`
- `scripts/spec-for --part destructive-consent`
- `scripts/spec-for --part sessions-restart`
- `scripts/spec-for --part sessions-lifecycle`
- `scripts/spec-for --part direct-agents`
- `scripts/spec-for --part process-cleanup`
- `scripts/spec-for --part session-status-row`
- `scripts/spec-for --part harness-omp`
- `scripts/spec-for --part notifications-notices`

## Release note

No release note needed.
