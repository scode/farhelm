# Keep the session when a failed create cannot confirm its cleanup

## Goal

The maintainer asked, in the TODO entry "Require a systemd user manager on Linux, with no fallback", for these two cases
to be gone:

> A failed create orphans its scope (`create-rollback-orphans-unconfirmed-scope.md`). When a create fails after the
> agent started and systemd does not confirm the scope's kill, the rollback still removes the half-created session if
> the sweep came up clean, so a daemon the sweep cannot see keeps running with no session to Delete. Dropping the
> fallback does not change this by itself, because the trigger is a hung manager at rollback time. Make the rollback
> behave like every other cleanup Farhelm cannot confirm: the create fails visibly and the session is kept, so a later
> Delete can retry once the host is healthy.

> A failed database confirmation discards cleanup ownership
> (`failed-confirmation-discard-session-despite-failed-process.md`). When a create's database confirmation fails and its
> process sweep also fails, a confirmed end of the session's terminal host still drops the session record. A surviving
> detached process then keeps running with no session left to Delete. The trigger is a local storage failure. Keep the
> session when cleanup cannot be confirmed, so a later Delete can retry.

This plan covers only those two. The rest of the entry is plan `require-systemd-linux`, which comes after this one.
Nothing here depends on systemd being required: the change is right on macOS and on today's Linux.

Acceptance criteria:

1. A create that fails after something of it started, and whose cleanup Farhelm cannot confirm, fails with an error that
   says the session is kept and that Delete retries the cleanup. The session is in the list, also after a supervisor
   restart. When its terminal or agent host is confirmed gone, it shows as failed, with that error. Exception: when the
   create was the first in a new sandbox or container, the helm still tries to delete that environment (R-DS5H8,
   R-RQ73C), and the session goes with it.
2. Deleting that session once the host is healthy ends what was left and removes the session. On a launch without a
   scope this includes an agent that hides its marker, as long as the same supervisor still runs. A supervisor started
   later has only the markers to go by, as for any host it never read (R-VWAAM).
3. A create that fails and whose cleanup is confirmed leaves no session, as today. A failed create that had already made
   a managed checkout still keeps its visible failed session, as today.
4. Retrying the same request starts no second agent. It answers with the same failure, which names the kept session by
   the title it was created with, as the new session. Once that session is deleted, the request can be sent again.
5. A create that lost to a Delete still leaves no session. Its error names any cleanup that was not confirmed.
6. The app's Delete, Replace and Restart questions no longer say that such a session's agent never started.

## Decisions already made

- Settled by the maintainer (2026-10-02 and 2026-10-11, quoted above): the create fails visibly and the session is kept.
- "Cleanup" means both parts: the process cleanup (the scope where the launch had one, plus the sweep) and the end of
  the terminal or agent host. Today a failed database confirmation looks only at the second. Both must be confirmed
  before the session or its private profile goes.
- **The kept session is the failed session a create with a managed checkout already leaves.** `retain_create_refusal` in
  `service/core.rs` keeps the row as a visible error, settles the request as failed and publishes the entry with its
  recorded scope. Its precondition is that no host is left (R-N0C8H), which fits: that is exactly what is known here,
  and the same rule says Delete still sweeps for processes the agent started. No new state, column or message type.
- **A host that may still run is a different case and does not change.** It keeps the "launching record" and its pending
  request (R-FPGPW, R-SQ25T).
- **A settled failure is safe while the session exists.** A retry replays a settled failure and never launches, and the
  proof that a fresh attempt is safe is withheld while the session survives (R-FVQNC). Keeping the request pending
  instead was considered and rejected: a retry could then launch beside the survivor, or record the failed create as a
  success.
- A directly integrated agent's kept session lists its agent as ended (R-CF6Z6), although a process the agent started
  may remain. Farhelm already accepts that for such sessions with a checkout, and consent given for an ended agent
  covers reaping survivors (R-M5PQW). The survivor can be the agent itself: a host ends without waiting for it
  (R-QKWRB). Stop, Delete, Restart and Replace sweep for it from the process the kept session remembers (next point) and
  refuse when they cannot confirm. Replace makes the new session first, so a refusal there leaves both.
- **The kept session remembers the agent process the supervisor had identified**, for both agent kinds, in memory only
  (R-AZJV7 forbids storing a bare process number). Without it, on a launch with no scope, Delete could find nothing by
  marker, report success and drop the session while the agent runs: this bug one step later. It is only a starting point
  for the sweep. It makes nothing look running or attachable. Only the process is kept, never the ended runtime.
- **The app's wording changes in three questions.** They say "never started" for every failed session of a terminal
  agent or shell, which is false for a create that failed after its program started. The list doesn't say which case it
  is, so the new wording is true in both. It is already false today for such a session with a checkout.
- If the write that settles the failed session fails too, `retain_create_refusal` publishes a launching record with a
  pending request, as it does today, and a retry may then start an agent beside a survivor. That is a local storage
  failure, which R-DCCV6 accepts without recovery machinery. It is the one limit on criteria 1, 2 and 4.
- A create that lost to a Delete does not get a durable cleanup obligation. The session is already gone at the user's
  request, and recording one would widen the start-up retry of R-TTSY5, which R-7NVTN reserves for case-by-case
  approval. It needs a hung manager and a Delete landing mid-launch, which R-XJFA6 accepts. This path only reports more
  honestly. It can also leave the agent's private profile and its record behind for good, which widens the queued
  finding `review_feedback_queue/trailing-codex-row-gone-cleanup-strands-profile-record.md` a little; say so in the
  report.
- **This work is its own plan, landed before `require-systemd-linux`** (maintainer, 2026-12-23).

## Implementation outline

**The three rollback sites** are in the launch path in `crates/farhelm-supervisor/src/service/core.rs` that
`create_session_admitted` ends in. Each calls `reap_process_tree` with `ScopeKillFailure::Warn`, which logs an
unconfirmed scope kill and reports success when the sweep was clean. All three switch to the behavior of
`ScopeKillFailure::Refuse`, already used by Stop, Restart, Delete and tab close.

All three also pass no root today, so without a scope the sweep finds only processes that show the session's marker, and
can report success while the agent still runs (R-VWAAM). At sites 2 and 3, root the sweep at the host's child when the
runtime pinned it (`HostTerminal::leftover_child_root`, `DirectAgentHandle::pinned_child_root`), as a failed tab open
and a failed Restart already do. A root that cannot be read counts as unconfirmed cleanup (R-TMNM3), but the scope kill
and the marker sweep still run. Site 1 has no runtime and keeps no root.

1. _The host did not start_ (`FailedStart::Terminal { left: None }`). When the reap fails, log it and call
   `retain_create_refusal`, with or without a checkout, instead of today's `publish_retained_launch`. Keep the profile
   and its record for Delete, and remove the other launch files, the host's own record among them, since the host is
   known to be gone.
2. _The row was deleted mid-launch_ (`confirmed` is `Ok(None)`). Only the policy changes, so the error names the
   unconfirmed scope. The profile goes only when the reap was confirmed too.
3. _The confirmation failed in the database_. Remember whether the reap was confirmed.
   - `end_unpublished_launch` failed: as today, `publish_retained_launch`.
   - The host ended and the reap was not confirmed: call `retain_create_refusal`, with or without a checkout, keep the
     profile and its record, and remove the host's record. The kept entry carries the child the runtime pinned.
   - Both confirmed: as today.

   The spec and status files are still removed on every path, since they can hold the command line.

`retained_snapshot`, which `retain_create_refusal` needs, is set for every create and not only for those with a
checkout.

**The kept entry's root.** `retain_create_refusal` publishes through `publish_retained_stored_session`, whose entry has
`terminal: None, direct: None`, and Delete takes its roots only from those two and from recorded hosts
(`service/teardown.rs`). Give the kept entry the pinned child of the runtime that ended, for a terminal host and for a
directly integrated agent's host, and let Stop, Restart and Delete root their sweep at it, re-checked against the
process table as pinned roots are today. A pin that no longer matches its process is no root.

Keep only the pinned child (pid and start identity) on the kept entry, for both kinds, with no terminal and no runtime.
A closed agent runtime would list the agent as not ended (R-CF6Z6), and a terminal runtime stopped by the signal
fallback (R-3ZX8N) keeps its last answer, so a guarded Delete would refuse (R-NNGTQ). A rename of the session keeps the
pin; `renamed_entry` rebuilds the entry field by field.

The error at sites 1 and 3 says, in this sense: "Farhelm could not confirm that everything it started has stopped, so it
kept the new session "<title>" in the list. If the new session is still listed, delete it to try the cleanup again." It
says "new" because a failed Replace leaves its source beside it with the same title (R-FHFW5, R-5ET5A), and deleting
that one would lose a live conversation. It gives the title and not the ID, because the supervisor knows only its own
bare ID, which neither the list nor `farhelm agent delete` uses (R-VQKYV, R-JTDPH). The condition is for a new sandbox
or container, which the helm deletes after such a failure. It is part of what the kept session shows, so add it before
calling `retain_create_refusal`. Keep the original error's kind. The exact words go through the user-facing text review.

**The app's questions** (`crates/gui/farhelm-gui/src/session_list/`), for a failed session of a terminal agent or shell:

- Delete (`delete.rs`, `consequence`): "the {program}'s launch failed; deleting discards the session:"
- Replace (`replace.rs`, `replaced_program`): "the shell's launch failed", and "the agent's launch failed, but replacing
  still discards any conversation the session could resume"
- Restart (`restart.rs`, `offer_continuation`): "the {program}'s launch failed — "

Update the tests in `delete.rs` that pin "never started" for such rows. What the questions ask, and when, does not
change.

**Remove `ScopeKillFailure::Warn`.** With no production user left, remove the enum and the parameter from
`reap_process_tree` and its inner function (`service/sweep.rs`), so no new caller can choose the lenient answer. Callers
to edit are in `service/core.rs`, `service/teardown.rs`, `service/handlers.rs`, `service/core/host_restart.rs` and
`service/core/direct_agents.rs`; a comment in `crates/farhelm/tests/e2e/session_lifecycle.rs` names it too. The sweep
tests that name `Warn` move to the one remaining behavior:

- `a_broken_user_manager_splits_warn_from_refuse` keeps its refusing half and gets a name that says so;
- `under_warn_a_scope_that_never_goes_away_is_reported_but_not_fatal` expects an error, or goes if that test covers it;
- `a_failed_kill_exit_status_is_forgiven_once_the_unit_is_confirmed_gone` stops looping over two policies;
- `a_still_negative_reprobe_skips_a_recorded_scope_without_killing` expects an error.

Correct the text this makes stale: the docs of `abandon_launching_record` (which describe the lenient rollback and cite
the TODO entry), `reap_process_tree` and `retain_create_refusal`, and the comments at the three sites. Also:

- in `service/launch_artifacts.rs`, the docs of `remove_failed_create_best_effort` ("only once the terminal is gone"),
  `remove_host_record_best_effort` ("A failed create's profile follows the same moment") and
  `remove_unconsumed_relaunch_fail_closed` ("as a failed create does once its terminal is gone");
- in `service/sweep.rs`, the section "When a scope failure fails the operation", which should cite R-A2RY0 and R-TMNM3
  rather than list the callers that refuse;
- in `service/sweep.rs`, the comment on a recorded unit that cannot be checked, which names the `ScopeKillFailure`
  policy; the compiler will not flag it;
- in `service/core.rs`, `launch_session`'s section "Which failures settle, and which stay pending" ("the row removal",
  and "Only a failure that CONFIRMED nothing is running settles `Failed`": it settles once no host is left);
- in `store.rs`, `settle_create_refusal_retaining_session` ("inspecting/deleting the checkout", "Used for failures AFTER
  an allocation");
- in `crates/farhelm-proto/src/lib.rs`, `SessionStatus::Error` ("could not be started at all", "already means nothing
  ran") and `SessionStatus::has_ended` ("For every agent but a directly integrated one that also means its process is
  finished", "failed to start"), and the variant's `detail`, which can now also be the failed create's own error. A
  comment is no wire change.
- the comments that say a terminal agent's Error means nothing ran: `service/status.rs` ("its launch failure already
  means nothing ran"), two in `service/core.rs` ("the launch provably never happened"), `LastOutcome::Error` and the
  `Transition` policy docs ("the agent never ran at all") in `store.rs`, `EndedError` in the app's `assets.rs`,
  `may_run_after_error` and `shows_agent_ended` in the app's `session_list/stop.rs`, the test docs in its `delete.rs`,
  `session_list/status.rs` ("the agent never started"), and `crates/farhelm-helm/src/agent_requests.rs` ("a terminal
  agent's Error is a program that never ran"). Each should say that the Error counts as ended and cite R-NDD3T or
  R-CF6Z6, without claiming that nothing ran. In `launch_artifacts.rs` cite R-1C96D rather than R-A2RY0, whose part that
  module does not implement.

**Out of scope:** requiring systemd, the cached verdict, Delete's tab scopes (all in `require-systemd-linux`), what a
retry does when the supervisor crashed mid-create and the user manager cannot be asked (same plan), any new start-up
sweep or durable cleanup list, and the environment launches' own cleanup. When a new sandbox's or container's first
create fails, the helm still tries to delete that environment (R-RQ73C, R-DS5H8), which ends any survivor.

## PRs

1. **`fix: keep a failed session when its cleanup can't be confirmed`**. The three sites, the removal of `Warn`, the
   docs, and the rule edits below. If the diff is easier to review that way, removing the enum may be a second PR on
   top, `refactor: drop the lenient scope kill policy`, with no behavior or spec change.

   Add one `FaultHooks` entry for a create's rollback sweep, modelled on `tab_close_sweep_fault`: it fails in place of
   the sweep, so a real scope survives for Delete to kill. The confirmation failure needs no new hook; a SQLite trigger
   does it, as existing tests in `service/core.rs` do. Tests, for a terminal agent and where noted a directly integrated
   one. The kept-session tests of a direct agent assert that its agent is listed as ended, before and after a reload,
   and delete with the ended-agent guard. A test that relies on the pinned child first waits until the runtime has
   pinned it.
   - host never started, sweep unconfirmed: the session is listed as failed with the error, the request is settled as
     failed, a retry replays that failure and starts nothing, and a Delete removes the session (both kinds);
   - confirmation fails, host end confirmed, scope kill unconfirmed: same, and the profile is kept until Delete (both
     kinds);
   - confirmation fails, host end confirmed, the sweep errors with no scope at all (the macOS shape): same;
   - confirmation fails with no scope, and an agent child that hides its marker and ignores the hangup: the rollback
     reaps it from its pinned root (both kinds);
   - the same child, with a rollback sweep that fails too: the session is kept, and its Delete reaps the child (both
     kinds). A Delete after a supervisor reload finds no root and follows the markers alone;
   - confirmation fails, the terminal's runtime does not take up `Shutdown`, the signal ends its host and the sweep
     fails: the session is kept, and a Delete with the ended-agent guard succeeds;
   - Stop of a kept session runs and sweeps, where an unconfirmed launch would refuse it;
   - a kept session that was renamed still has its pinned child;
   - the app's Delete, Replace and Restart questions for a failed session never say "never started": extend
     `a_direct_agents_error_row_does_not_promise_that_nothing_runs`;
   - the kept session after a supervisor reload: still listed as failed, a retry still starts nothing, and Delete still
     knows its scope;
   - `create_unaccepted` is not set while the kept session exists, and the same key works after its Delete;
   - confirmation fails with an allocated checkout and unconfirmed cleanup: kept as failed, and Delete handles the
     checkout. An agent's keyed retry gets the recorded failure without another card;
   - confirmation fails and the host cannot be ended: still a launching record with a pending request;
   - confirmation fails with everything confirmed: no session remains;
   - create lost to Delete with an unconfirmed scope: no session, and the error names the scope;
   - one real-scope test, gated like the existing ones, where a launched process hides its marker, the confirmation
     fails and the rollback sweep fails: the session is kept, and its Delete kills that process.

   Changelog fragment `kind: fixed`. The plan's last PR removes the TODO entry this plan is assigned to, "Keep a session
   whose failed create could not be cleaned up", and no other.

## Validation

The evidence that matters is the in-crate tests above, plus the existing create, rollback, retry and sweep tests in the
supervisor crate and the end-to-end `host_creates` and `create_idempotency` tests. The real-scope test needs a systemd
user manager on the test machine. If there is none it prints its skip message, which is not a pass: run it on a machine
that has one, or report it as not run.

macOS uses the same code with no scope. If the session has no Mac, the "sweep errors with no scope" test on Linux stands
in, and the delivery report says no Mac run was made.

Do not reproduce this by hanging the machine's real user manager: other agents share it.

## How to run this plan

This section is addressed to the session executing the plan. `plans/.agents/executing.md`, "Executing one plan", governs
claiming, pushing, blocking, delivering and closing; where it and this section differ, it wins.

**Checkout.** The goal runs inside a checkout of `scode/farhelm`: the nearest Git worktree or jj workspace containing
the session's working directory, with a remote that points at that GitHub repository. Confirm that first. If it is not
one, stop before anything else, write nothing, and say that the goal must be started from a checkout of the project.
Every repository path here is relative to that checkout's root.

**Working log and resuming.** The working log is `log.md` in the plan's record, `plan/failed-create-keeps-session`.
After claiming the plan, `cargo xtask records path plan/failed-create-keeps-session` prints the record's directory
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that log's
path. If the log exists, read it all, check it against the open PRs and the version-control state, and carry on from
there. If it does not, this is a fresh start. Record progress as it happens, and log every consequential design choice
as a `DECISION` entry with the alternatives considered.

**Execution mode.** No-workhorse. No unit of this work goes to a weaker model or a lower effort than the executing
session's own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already
active, this plan is the maintainer's instruction to stop it for this run. Sub-agents at the session's own model and
effort are fine where they finish the work sooner without costing quality, in separate worktrees or jj workspaces if
they could conflict; the executing session merges their results and owns the stack and every PR. Exempt from the rule
about models are the review gate below and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", lists, the
spec-compliance review and the user-facing text review among them. A sub-agent whose model the harness cannot launch
natively goes through `scode-harness-shellout`.

**Resource watchdog.** Before the first delegation or build, start the `scripts/watchdog` script from the
`scode-build-goal` skill's own directory (path with symlinks resolved), and keep it running until the plan closes. Its
status file is `farhelm-plan-failed-create-keeps-session-watchdog.json` in the parent directory of the executing
checkout. Resolve all paths to absolute ones when starting it.

- Run `watchdog sample --status <file>` with `--path` for the checkout, the home directory, `/tmp`, the status file's
  directory, the session's scratch directory, and any worktree or build directory on another filesystem. Keep the
  default 60-second interval and alert levels.
- In Claude Code, run `watchdog observe --status <file>` under the Monitor tool first, then the sampler under a second
  Monitor, both at the maximum timeout, and re-arm both together when either expires. In Codex, run
  `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, and arm a fresh observer after each event. Then run
  `watchdog check --status <file>`.
- First prove the mechanism in each session on throwaway status files with `--interval 5`: `--synthetic-alert` must
  deliver an `ALERT`, a killed sampler must be reported as an exit, and `--stall-after 2` must produce `STALE`. If the
  harness has neither mechanism or it fails this test, log that, run the sampler as a plain background process, and rely
  on `check`. Never poll the status file on a timer. Without `deno` there is no watchdog, and launches wait until it is
  installed.
- Run `check` before every new workload and at natural boundaries. On a shortage, launch nothing new, remove worktrees
  and build output this run owns, stop the delegate most likely responsible, and resume only when `check` passes. On a
  monitoring failure, pause launches until monitoring is restored; stop a hung sampler before starting another.
- Record the monitor handles and paths in the log. A resumed session stops an earlier session's monitors (through the
  logged handles, or the `pid` in a status file whose heartbeat is fresh) before starting its own.

**Stack and PRs.** Build a linear stack of small, reviewable draft PRs with the `jjstack` skill, on `main@origin` or on
this plan's own open PRs when resuming, never on another plan's PRs. Bookmarks are
`plan/failed-create-keeps-session/<nn>-<short-name>`. Do not rebase onto `main@origin` during the run or before
delivery. When a PR needs correcting, restructure it rather than adding a correction on top; that includes this plan's
PRs from an earlier run. Never mark a PR ready and never merge. Never edit `plans/`. Commit messages, PR text, changelog
fragments, documentation passes and validation follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and
"Tests and validation", and the files they name.

**Review gate for every PR.** Before a PR is finished, have its changes reviewed by one fresh-context agent on Opus at
high effort (`opus`, `high`). This model and effort are the maintainer's explicit demand. The reviewer starts with none
of the executing session's conversation. Give it the checkout root, the PR's commit range, this plan file, a findings
file in the scratch directory, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> plan's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, each with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no
> version-control state.

When a PR changes tests or fixtures, also give it the full text of `.agents/test-authoring.md`. Resolve the findings
before moving on, and before launching a spec-compliance review of the same PR.

**Scope reassessment.** Before building anything that departs substantially from the implementation outline (a new
subsystem, persistent state, compatibility layer or protocol, a second mechanism for a job an existing one does, or a
generalization the outline does not plan), and before a third round of fixes to the same component, get a fresh-context
review at the session's own model and effort. Give it the request, the decisions, the outline, the current diff, what
would change and why, the simpler alternative ruled out, a findings file, and this charter:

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
> product files or version-control state.

**Unattended fallback.** Nobody is watching this run. Never ask the maintainer anything in conversation: no question
tool, no optional question, no offer of more work, no turn that ends waiting for a confirmation. Every fork goes one of
two ways:

- A routine choice within the agreed scope is decided, logged as a `DECISION`, and built. That includes dropping
  planner-invented machinery when the requested behavior and the rules still hold.
- A material expansion of scope, a weakened guarantee, a required behavior left out, or a rule change that needs the
  maintainer and that `## Spec compliance` or a `## Decisions` entry does not approve is a block
  (`plans/.agents/executing.md`, "Executing one plan", step 10). Finish the independent work first. A review finding or
  a logged decision never authorizes one of these.

Things the maintainer should know and possible follow-ups go into the report as statements.

**Done.** The goal is achieved when every PR listed above exists as an open draft and has passed its review gate, the
stack together meets the acceptance criteria, the last code PR removes this plan's TODO entry, and the latest
`## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12), not part of the goal.

## Spec compliance

### Must honor

- R-TMNM3: confirmed means confirmed under every mechanism, and not believing in a manager doesn't excuse a recorded
  scope. The plan makes creates follow it.
- R-M2CHK: a process Farhelm cannot identify on an unscoped launch does not count as unconfirmed.
- R-YQ043, R-V41AF: the conditions for skipping the sweep do not change. The new root counts as an explicitly identified
  process.
- R-M5PQW, R-9BG71, R-JGQCF, R-A4QZ1, R-MSEN9: Stop, Delete and Replace of the kept session act under ended-agent
  consent, which covers survivors. No guard changes.
- R-T55JR: a destructive question says what is true about what still runs.
- R-VQKYV, R-JTDPH: no bare session ID is offered as something to act on.
- R-AZJV7: a pinned child is re-checked against its start identity and never stored.
- R-DCCV6: a failing local disk may leave a kept create unsettled; no recovery machinery is added for it.
- R-3MGAF: the crash gap stays as wide as it is.
- R-WTDKM, R-WJ1HG: Podman is asked before a scope is signalled, and process cleanup decides when it cannot confirm.
- R-4PGFK, R-HSF8C, R-VQ08N: launching records, what a kept refusal proves, and what Delete removes with it.
- R-RZQAY: a failed relaunch's unwind, which is described by reference to a failed create's.
- R-5HNEH: a kept row counts when a sandbox decides on its seal. R-T7RS3, R-32V9K: per-launch files.
- R-BHMV9, R-GHG95, R-66XZH: nothing on the wire changes, and hosts are ended with the shipped protocol.
- R-F64VS, R-SMCM7: a confirmed decision changes only at the maintainer's instruction, and the history says so.
- R-WN0VK: everything checkable up front still fails before any session exists.
- R-Z4PSC: Delete of the kept session also removes its retry record.
- R-JBGB5: a retry never starts a second host beside the first attempt's.
- R-FVQNC: the proof that a fresh attempt is safe needs "no surviving session", which is what protects a kept one.
- R-N0C8H: `failed_before_host` is written only when no host is left. Both new callers know that.
- R-CF6Z6: a directly integrated agent's error says its agent ended only on that evidence.
- R-T6ZVQ, R-GQ3YZ: once a checkout is allocated, a failure keeps an error session and its membership.
- R-SQ25T, R-FHJE0, R-CKFZJ: a host a create could not end keeps the launching record, and what a retry then asks.
- R-VWAAM, R-SB991: without a scope, cleanup reaches processes descended from the session's terminal or agent host.
- R-J2SY6, R-09180, R-GYT7W, R-TCFSK, R-9XRNS, R-9W2C0, R-WFG7C: the retry key and its recorded refusal last as long as
  the kept session.
- R-399SH, R-QKWRB: a failed direct agent's Delete and Stop guards, and what a confirmed host end proves.
- R-NE49M: a kept session counts when a sandbox decides whether a Delete is its last.
- R-GPRZM, R-CH45P, R-4DGJ9: Delete's scope check, leftover files, and reconciling a confirmed decision's dependents.
- R-9A5TQ, R-TTSY5, R-7NVTN: no new or wider start-up cleanup.
- R-XJFA6: independent rare faults that coincide stay accepted. This plan narrows what falls there and adds nothing to
  it.
- R-RQ73C, R-DS5H8: a new environment whose first launch fails may still be discarded.
- R-EJ80N: teardown waits out a timed-out probe. A Delete of the kept session follows it.
- R-QM9QE: a failed tab open already behaves this way and is not touched.
- R-0GZCQ: every failed operation surfaces a concrete error that says what to do, and points at the right session.
- R-FHFW5, R-5ET5A, R-1E95E: a failed Replace leaves its source untouched, beside a kept session of the same title.
- R-5939G, R-46TP5, R-1DHJ0: guards, a direct agent's wording and Restart's specific reasons stay.
- R-ZW3YM, R-S4T8H: a session with no terminal shows the recovery card.
- R-EVMXY, R-SGV7M, R-76B1T, R-HNG9K: a refusal with a session lasts as long as the session, Delete frees its key, and a
  completed attempt answers without another card.
- R-YJHT6, R-WEFWM, R-YFS7C, R-H9FC0: an agent's Delete follows the state its card showed, "never accepted" is not sent
  while the session exists, and spawn's success still means that a session exists.
- R-K3WHQ, R-S8H3A: launch specs are removed, and a new sandbox whose first create failed is cleaned up, as before.
- R-6Z86Z, R-4TBST, R-E9QT5, R-KMFRF: the root is the child pinned at adoption, never a sampled number.
- R-NNGTQ, R-JTD92, R-MARCS, R-QNMRT, R-FYA95, R-BYFGV, R-K3WPG, R-W1MDY: Delete's order, budgets and refusals.
- R-1PMHJ, R-N0Z5E, R-BDDCN, R-KS6WW, R-NMG3V: what an entry with no terminal and no runtime means.
- R-M9NRD, R-HQJ57, R-45HRB: launching records and start-up obligations stay as they are.
- R-ZWW0Y, R-BQ832, R-RZ3CE: Restart's unwind does not change.
- R-2ABHP, R-JYC0E, R-HBEHS, R-YR8KD: the unconfirmed-launch refusal, scope trust and probing do not change.
- R-AGESK, R-1F0W7, R-MQYER: the kept session keeps its key until Delete and is published as a list change.
- R-62WE3, R-S6GA7, R-X0VQ2: no wire change, the rollback runs to its end when the client goes away, and an unconfirmed
  cleanup is logged.

### Must change

None of these needs the maintainer: each states what the quoted request asks for, and none weakens a promise. All are in
PR 1.

**R-C927G**, `crates/farhelm-supervisor/src/store/CONTRACT.md`. Current summary:

> Accepted gap: a `Failed` settlement does not prove every descendant of the failed launch stopped; a survivor beside
> the fresh attempt needs two coinciding faults.

Current detail:

> The rollback after a failed terminal creation accepts a systemd scope kill it could not confirm once the portable
> sweep finds nothing, and after a failed database confirmation a sweep error only adds to the returned error. A
> survivor of either can keep running beside the fresh attempt this proof allows. That needs two coinciding faults and
> falls under the two-fault exception (R-XJFA6). Keeping the session when such cleanup is unconfirmed is deferred
> (`TODO.md`'s entry on requiring a systemd user manager on Linux).

Proposed summary: "Accepted gap: the refusal proof (R-FVQNC) does not mean nothing of the failed launch survived: a
process that left its scope, or that Farhelm cannot identify on an unscoped launch, can run on beside the fresh
attempt."

Proposed detail: "When a failed create's rollback cannot confirm its process cleanup, the session is kept as a failed
one, and R-FVQNC gives no proof while it exists. Confirmed follows R-TMNM3, so it does not cover a process outside the
scope that scope-only cleanup trusts (R-YQ043), or one Farhelm has no way to identify on a launch without a scope
(R-M2CHK). A create interrupted by a supervisor crash and refused on its retry is settled without a sweep, once no
evidence of a launch is found (R-3MGAF, R-XJFA6)."

**R-DS43B**, same file. Its summary would forbid what this plan does, and what a failed create with a checkout already
does. Current summary: "Rollback settles a reservation `Failed` only after confirming the session's terminal is gone; a
retained or ambiguous launch never qualifies." Current detail: "This applies to the ordinary rollback paths: a retained
or ambiguous launch does not qualify for the refusal proof."

Proposed summary: "Rollback settles a reservation `Failed` only after confirming the session's terminal is gone, and
never for a session kept as a launching record; a failed session that is kept gives no refusal proof (R-FVQNC)."
Proposed detail: "This applies to the ordinary rollback paths. A launching record stays pending. A kept failed session
settles `Failed`, but does not qualify for the refusal proof while it exists."

**R-FPGPW**, `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`, first sentence of the detail.
Current: "A refusal, or an unfinished start the spawn confirmed ended, leaves nothing, and the create rolls back as for
a launch that started nothing." Proposed: "A refusal, or an unfinished start the spawn confirmed ended, leaves no host,
and the create rolls back. If the process cleanup cannot be confirmed, the session is kept as a failed one (R-A2RY0,
R-3ZX8N)."

**R-1C96D**, `crates/farhelm-supervisor/src/launch/INTERNALS.md`, one sentence of the detail. Current: "A failed
create's unwind unlinks only once its terminal is confirmed ended, the moment its host record goes too, and a failed
relaunch's only once its process tree is confirmed swept: a launch that could not be confirmed ended may still be
running its agent, so the profile and its record stay for the retained launching record's Restart or Delete." Proposed:
"A failed create's unwind unlinks only once its terminal or agent host is confirmed ended and its process cleanup is
confirmed (its host record needs only the first), and a failed relaunch's only once its process tree is confirmed swept:
a launch whose end or cleanup could not be confirmed may still be running its agent, so the profile and its record stay
for the kept session's Restart or Delete. A create that lost to Delete has no session left, so there they stay behind."
`enforced_by` gains the test that the profile is kept until Delete.

**R-NDD3T**, `CONTRACT/session-status-row.md`, the Error item of the detail. Current: "**Error**: the agent process
could not be started at all, or, for a directly integrated agent, it started but its protocol session could not be
opened or kept (R-N0Z5E); that Error stays after the process ends." Proposed: "**Error**: the agent process could not be
started at all; or its create failed, Farhelm confirmed that no terminal or agent host of it is left, and the session
was kept (R-A2RY0, R-T6ZVQ); or, for a directly integrated agent, it started but its protocol session could not be
opened or kept (R-N0Z5E); that Error stays after the process ends." A failed create with a checkout already behaves this
way.

**R-CF6Z6**, `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, a reason in the detail; the requirement stays.
Current: "A grid session's Error never sets it: its program never ran, and `SessionStatus::has_ended` already answers
for it." Proposed: "A grid session's Error never sets it: `SessionStatus::has_ended` already counts every such Error as
ended."

**R-158VX**, `CONTRACT/session-creation.md`. Its summary gets this at the end: "; a session kept after its create failed
with no host left shows Error, even if its program had started (detail)." New paragraph in the detail: "A create that
failed with no terminal or agent host left, and kept its session (R-A2RY0, R-T6ZVQ), shows Error with the create's
error, whether or not its program had started (R-NDD3T)." `enforced_by` of this rule and R-NDD3T gains the test that a
failed confirmation with an unconfirmed scope lists the session as failed.

**R-KQHJK**, `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`. Its summary starts "Stop, Restart and Delete
take their kill root from the host's child"; that becomes "Stop, Restart, Delete and the rollback of a create whose host
was adopted take their kill root from the host's child", and the rest stays. Added to the detail: "The rollback of a
create that failed after its host was adopted roots its sweep at the pinned child in the same way. A failed session it
keeps because that sweep was not confirmed keeps the pinned child as the root of its later Stop, Restart or Delete while
this supervisor runs. A later supervisor never read that host, so only markers reach the tree then (R-VWAAM)."
`enforced_by` of this rule and R-SB991 gains the test in which the kept session's Delete reaps the child.

**R-MPB3Y**, `CONTRACT/agent-cli-approvals.md`. Current summary, last part: "Other retries are new requests that ask
again; approving one that carries the first key while its session exists returns that session instead of creating
another." Proposed: "Other retries are new requests that ask again; approving one that carries the first key while its
session exists returns that session, or the recorded failure when that create failed and kept its session, instead of
creating another."

**R-ZEPEX**, `CONTRACT/agent-cli-core.md`, one sentence at the end of the detail's "Exceptions" paragraph: "A retry of a
create that failed and kept its session answers with the recorded failure until that session is deleted (R-9XRNS)."
`enforced_by` of this rule and R-MPB3Y gains the test that a retry replays the failure and starts nothing.

**R-CZKAR**, `CONTRACT/agent-cli-approvals.md`. Current: "While its session exists, an approved managed-checkout
create's keyed retry returns or finishes that attempt's session without another card; a request never approved asks as
usual." Proposed: "While its session exists, an approved managed-checkout create's keyed retry returns or finishes that
attempt's session, or answers with the recorded failure when that create failed and kept its session, without another
card; a request never approved asks as usual." Who is asked does not change.

**R-Y0HXW**, `CONTRACT/sessions-lifecycle.md`. The code already treats a create kept as failed this way. Current
summary: "Stop is refused, for anyone and changing nothing, on a session whose latest launch was never confirmed and
that has no main terminal." Proposed: "Stop is refused, for anyone and changing nothing, on a session whose latest
launch was never confirmed and has not been settled as failed, and that has no main terminal." Added after the examples
in the detail: "A create that failed with no terminal or agent host left and kept its session (R-A2RY0, R-T6ZVQ) is
settled as failed, not unconfirmed: Stop treats its agent as ended and sweeps for what it left." `enforced_by` gains the
Stop test.

**R-3V5KZ**, `CONTRACT/session-list.md`, detail. Current: "Ended means stopped, exited, interrupted or never started."
Proposed: "Ended means stopped, exited, interrupted or failed (Error)." This is what the app does today, for a directly
integrated agent that may still run too (R-HEN3Y leaves its row out when a Replace would end it).

**R-HWJTJ**, `crates/farhelm-supervisor/src/launch/CONTRACT.md`, detail. The opening "Beyond R-158VX (Error means the
program handed to exec could not be started):" becomes "Beyond R-158VX (when a session shows Error or Exited):". The
last sentence of the first paragraph, "The supervisor classifies **error** on that sentinel; the one launch error
without a sentinel is R-J7NRA's.", becomes "The supervisor classifies a launch as **error** on that sentinel; the one
launch classified so without a sentinel is R-J7NRA's. An Error kept from a failed create (R-A2RY0, R-T6ZVQ) records the
create's failure and classifies nothing."

**R-3ZX8N**, `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`. Current summary:

> A create that lost to Delete or failed to confirm sweeps the agent's tree, then ends its host through `Shutdown`
> within 15 s, else by its socket within `stop-terminal-hosts`'s limits.

Proposed summary: the same text, then "A failed confirmation drops its session only when both are confirmed." Add to the
detail: "When the confirmation failed and the host ended but the sweep was not confirmed, the session is kept as a
failed one (or as a launching record when that cannot be written either) with its private profile, so that Delete can
retry the cleanup. When the host itself could not be ended, the session is kept as a launching record (R-SQ25T). A
create that lost to Delete has no session to keep and names the unconfirmed part in its error." `enforced_by` gains the
new tests.

**R-A2RY0**, `CONTRACT/process-cleanup.md`. Current summary:

> When Farhelm cannot confirm an operation's cleanup finished, the operation fails visibly: Restart does not relaunch,
> and Stop, Delete and tab close report it (exceptions in detail).

Proposed summary: "When Farhelm cannot confirm an operation's cleanup finished, the operation fails visibly: Restart
does not relaunch, a failed create keeps its session so Delete can retry, and Stop, Delete and tab close report it
(exceptions in detail)." The detail gains: "A create that lost to a Delete has no session to keep; its error names what
was not confirmed. When the failed create was the first in a new sandbox or container, the helm may still discard that
environment, and the kept session with it (R-DS5H8, R-RQ73C)." `enforced_by` gains the new tests. This extends a promise
confirmed on 2026-09-28 at the maintainer's request, so it gets a dated entry in `spec-lore/HISTORY.md` naming the TODO
decision as its source. The entry goes under "Process cleanup" and also names R-NDD3T and R-158VX, which were last
widened together on 2026-12-10.

### Concern answers

- R-3BX7G (supervisor wire): no. No message, field or error kind changes. A failed session is a state clients already
  show, also for a create that made no checkout.
- R-6D400 (terminal and agent host wire): no. Hosts are ended through the calls already used.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): yes, in what survives a restart; no format or meaning changes. The plan leaves an existing
  kind of row, an error one with `failed_before_host` set and its request settled as failed, in more cases. Opened the
  supervisor store CONTRACT (R-C927G, R-DS43B, R-FVQNC, R-N0C8H) and `CONTRACT/durability-and-upgrades.md` (R-XJFA6).
- R-QMPWJ (running sessions): no. Only creates that failed are affected.
- R-C5698 (installer and updater layout): no.
- Does it change what an older or newer component sees? No, as above. No snapshot fixture changes. An older app says
  "never started" about a session a newer supervisor kept, as it already does for one with a checkout.
- Does it change what survives a restart, or what a running session needs after an update? Yes, a little: a kept session
  survives a supervisor restart where it was dropped before, as failed sessions with a checkout do today. The process it
  remembers for its cleanup does not. Opened the host-launch CONTRACT and INTERNALS.
- Does it change the installer's layout, the Mac bundle or the release site? No.
- Does it change the CLI agents are taught, or what an agent sees in its terminal? No command or flag. An agent that
  asked for a session can receive the new error text.
- Does it add an outbound connection, a credential flow or a trust decision? No. A destructive action? Narrowly yes. The
  rollback now ends an unmarked agent process it did not reach before, and Delete of the kept session can end a
  surviving agent under consent given for an ended one. Both are already allowed (R-SB991, R-M5PQW, R-A4QZ1), and no
  consent rule changes.
- Does it add a per-harness or per-provider branch? No.

### During execution

The spec-compliance review runs on every qualifying PR and on the whole stack before delivery
(`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11), and `.agents/spec-compliance-review.md`,
"Repeating a review", decides when it is repeated. Each edit under "Must change" is made in the PR named there. A rule
change this section does not list is a block if it needs the maintainer.

## Release note

No release note needed.
