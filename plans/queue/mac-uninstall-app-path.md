# Point to the right Mac app during uninstall

- **Name the selected Mac app in manual removal advice.** When locking fails, give the actual path even if the app
  moved. Keep deletion manual and retain the ownership check for the Terminal command. From plan
  `qualify-uninstall-link-removal`.

## Maintainer choice

If the app has moved, manual removal instructions can name the wrong copy. Name the selected app’s actual path when
removal cannot lock the folder. Leave deletion manual. The lock failure still prevents safe automatic removal.

Keep the conditional advice to remove only your own installation’s command. A custom location or older standalone
program can still require investigation. This rare inconvenience is avoidable.

## Implementation and acceptance criteria

In `crates/farhelm/src/uninstall.rs`, bind `OwnershipPlan::App(app)` in the Mac installation lock arm of
`lock_and_recheck`. Pass `&app.root` alongside the unchanged `&home.join("Applications")` through
`InstallationLocks::acquire` and `acquire_waiting` in `crates/farhelm/src/uninstall/locks.rs`. Only
`InstallLockError::Unsupported(path)` needs the second path. In `unsupported_refusal`, render the diagnostic path and
selected app separately with `super::path_text`. This is the path from the confirmed plan. The lock failed before the
under-lock recheck, so don't imply the app was reverified or try to track later moves.

Keep the shared restart and command ownership sentences. The version refusal in `cannot_lock` already uses the selected
root, and can follow a supervisor stop. The installer has its own fixed destination. Combining those errors would mix
different evidence and recovery steps. No new discovery, deletion, locking, state, CLI flags or installer changes. Busy
locks still say to retry.

Update the unsupported-volume paragraph of `docs/install_uninstall.md` in the same change (R-GD5AH). Clarify that after
restarting, you remove the app at the path in the uninstall instructions even if you moved it. Keep the separate
fallback for old releases intact. No existing uninstall fragment found. A possible fixed entry is “If you moved Farhelm
on your Mac and uninstall can't lock the Applications folder, the manual removal instructions now point to the copy you
asked to uninstall.”

## Tests

Extend `an_unsupported_installation_lock_requires_restart_before_deletion` in place. Give the formatter an Applications
path and a moved root containing a newline. Check the exact failure evidence, nothing removed, escaped app path in the
deletion sentence, restart and no-reopen sequence, and conditional Terminal advice. This distinguishes the two paths and
excludes a stray default target. Use a distinct moved root in the existing acquire_waiting test so it still proves
exclusion on Applications, missing-parent creation and the older lock folder refusal. Keep the existing version-lock
test `a_refusal_keeps_its_causes_and_one_period_before_the_note`. No unsupported volume fixture or new failure injection
needed. These are diagnostic tests, with no change to native filesystem behavior.

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/mac-uninstall-app-path`. Follow
`plans/.agents/outside-files.md` for record ownership and pushes. Start fresh only if absent. Otherwise read the whole
log, reconcile it with VCS, open PRs and the latest Decisions and resume at the first unfinished step. Decisions
override earlier instructions.

Start the watchdog below immediately after resume and before delegation. Use no-workhorse mode. Never load, invoke or
follow scode-galaxy-brain or scode-model-routing. If already active, block before dependent work. Never assign your own
work to a weaker model or lower effort. Consider same-model, same-effort subagents when they save time without
sacrificing quality. Separate conflicting writers in worktrees or jj workspaces and integrate their work yourself.
Launch natively when available, otherwise via `scode-harness-shellout`. The independent PR gate and required checks in
`plans/AGENTS.md`, "Sub-agents this file requires" are exempt, including resume, question and report cold reads, spec
compliance, landing and user-facing text reviews. Keep their assigned models.

Build a linear stack of small coherent draft PRs with jjstack from main@origin or this plan's open PRs per steps 6–9.
Use `plan/mac-uninstall-app-path/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open PRs,
including resumed ones, instead of stacking corrections. Check claim ownership and push records before every bookmark
push. Never mark ready, merge or edit plans/. Only the queue script moves state. Follow root AGENTS.md for commits,
fragments and validation. Leave website docs and screenshots alone.

Before finishing each PR, require one fresh independent **opus high** reviewer (maintainer choice 1), with no author
conversation. Give the checkout root, range or bookmark, goal, relevant instructions including the full test checklist
when applicable, and a private findings file. Review for correctness (bugs, missed cases, invariants and acceptance
criteria), design fit and simpler alternatives, and idiomatic code. Report most severe first with file, quoted code,
problem and smallest fix. Edit nothing else and touch no VCS state. Address findings before moving on.

## Scope and decisions

Before a substantial departure or another repair round on a repeatedly corrected component, have a fresh reviewer at
your own model and effort reassess necessity. Supply the request, choices, outline, constraints, implementation paths,
diff, proposed departure, reason and rejected simpler option. Name a private output file. Reuse a suitable independent
checkpoint. Include this charter.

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

Bound delegates to the outline. Have them leave unexpected mechanisms unbuilt and report dependencies, checks and
omissions. Decide routine forks including close reuse calls within scope after reassessment. Remove needless machinery.
Log major choices and alternatives as DECISION when made. Never ask anything in conversation, even an optional question.
If an expansion, weaker guarantee, omission or required decision lacks an agreed fallback, continue independent work and
block per step 10. Neither review nor logging grants approval. Remove excluded work and checks when scope shrinks. Put
remaining facts and follow-ups in the report.

Done when all acceptance criteria and latest Decisions hold across open, independently reviewed PRs, with the assigned
TODOs removed in the last PR. Then follow steps 11–12 for final checks, report, delivery and close.

## Resource watchdog

Resolve the scode-build-goal skill's scripts/watchdog via realpath. Use
`farhelm-plan-mac-uninstall-app-path-watchdog.json` in the executing checkout's parent, outside records. Sample every 60
seconds with one `--path` each for checkout, home, system temp, status directory and session scratch. Restart to include
any new worktree or build directory on another filesystem. Keep defaults. Alert below 5 GiB free (a quarter on
filesystems smaller than 20 GiB) or below both 10% and 20 GiB, and for available memory including cgroups below both 10%
and 4 GiB. The sampler reports first shortage, each further quarter lost and recovery.

- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
  status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
  whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An
  expiry notice is routine, not an exit; a monitor exit is a monitoring failure.
- **Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with the same
  arguments as in Claude Code, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the
  `skillette` skill and follow that entry), then run `check` and keep working on the goal. The observer goes first
  because it relays only events recorded after it started. The sampler keeps sampling and never exits on purpose, so its
  run wakes the session only if it dies. The observer exits with status 10, printing the event, on the first event the
  sampler records after the observer started or on a heartbeat going stale (one already stale when it starts does not
  count). On that callback, acknowledge it and arm a fresh observer; after a `STALE`, also stop the hung sampler with
  `wake-on-exit stop` (which queues no wake-up), act on any alert in that run's `stdout.log` (it may have been unable to
  write the status file), and arm a new one; then run `check` and act. Stop this session's own runs only through their
  handles. The wake-up arrives when the current turn ends, and only an interactive session with a connected client
  receives it; a `codex exec` session uses the fallback below.
- **Acting on it.** A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to
  act, not to note: stop launching new delegates, remove gated worktrees and build caches the run owns, wait for or kill
  the delegate most likely responsible, and resume launches only once `check` passes again. When nothing the run owns
  can free enough, record the shortage in the log as a blocker; launches stay paused. A monitoring failure (a `STALE` or
  `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable source) pauses new launches until
  monitoring is restored and `check` passes: restart a dead or hung sampler, after stopping a hung one (its Monitor, its
  wake-on-exit run, or the `pid` in the status file) so two never write the same status file. A sampler that dies again
  before writing a sample, or a source that stays unreadable after a restart, is logged as a blocker and not retried
  before the next natural boundary; launches stay paused. A `RECOVERED` or `FRESH` line needs nothing beyond that
  `check`. Run `watchdog check --status <file>` before every new workload launch, batched with other required
  observations, and at natural boundaries (a delegate returning, a PR finished, a handoff).
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in the scratch directory with `--interval 5`, run the same way as the real ones: a sampler run with
  `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit;
  and a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed. In Codex these callbacks, like the real ones, arrive at turn ends. Stop the
  throwaway runs afterwards.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, do not lengthen the sampling interval to save model turns, and do not count a process-exit
  notification as delivering intermediate alerts from a sampler that is still running. Without `deno` there is no
  watchdog at all, which is a dead monitor: launches pause until it is installed.
- **Lifecycle.** Record the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the status and
  watched paths, and the delivery mechanism in the log, and carry the watchdog's running state in every handoff note so
  a resumed session reconciles the existing monitors or restarts them. When the status file's heartbeat is still fresh
  at the start of a session, an earlier session's monitors are still running: stop them through the handles the log
  records where that works (a resumed Codex thread can still use its own), and otherwise kill the `pid` the status file
  names, before starting this session's own. Ignore callbacks from runs this session did not arm. A resumed session runs
  `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop the owned
  monitors (`TaskStop`, or `wake-on-exit stop`) when the goal is done.

## Spec compliance

Carry every edit below in the PR that changes behavior. Run step 11's whole-stack review once before delivery and apply
`.agents/spec-compliance-review.md`, "Repeating a review". Block for unlisted changes needing maintainer approval.
Verified local text or spec corrections do not restart ordinary review, scope reassessment or unaffected runtime checks.

### Must change

None.

### Must honor

Keep these obligations except where the explicit edits above supersede them.

- R-0SAFR — What is never acceptable
- R-4MCFN — Locks after confirmation
- R-6BRNM — Refusal tests check the evidence
- R-6W247 — No locks, no uninstall
- R-92HBN — The terminal link
- R-99RQA — Restart before removing the Mac app by hand
- R-B3FPQ — Diagnostics without verbose mode
- R-BEPD8 — Ownership before removal
- R-CW4MZ — Identify, do not assume
- R-GD5AH — The document stays current
- R-GNVT1 — Only the installation lock is waited for
- R-JY5EJ — The manual removal fallback
- R-PN6JS — Refusals say what was checked
- R-PPCBS — The macOS installation locks
- R-TN1R7 — Saying the supervisor was stopped
- R-X1137 — Native macOS runners

### Concerns

- R-3BX7G and R-6D400 — No messages, host adoption, snapshots, checkpoints or fixture changes.
- R-RDJKN — No downloads or endpoints.
- R-ZM4W8 — No restart survival, file, schema or default changes.
- R-QMPWJ — No session paths or inputs change.
- R-C5698 — No new reads, writes, bundle layout, release contents or updater expectations.
- Human uninstall diagnostic only. No agent-facing CLI or session terminal contract changes. No connection, credential,
  trust decision, new destructive action, harness or provider branch. No UI operation or overlap change.

## Release note

No release note needed.
