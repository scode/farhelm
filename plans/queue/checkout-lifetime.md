# Specify how long managed resources last

Execute the outcome under `trashed-checkout-breaks-its-git-worktrees.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked
to schedule execution of the decisions in #6855. This is the entire scope for this PR.

## Settled outcome

- Outcome: `fix spec`
- Assessment: Confirmed by code inspection. The move checks folder containment. External Git worktrees can break and
  later trash cleanup can lose shared commits. Repair may be possible before cleanup. No live reproduction during
  triage.
- Decision: On 2026-12-26, for “Should deleting one session protect other folders that depend on its Git repository?”
  the maintainer chose “Drop these reports — Remove this report later without changing Farhelm.” The accompanying
  instruction makes this a spec-only decision. Farhelm provides a managed resource for its defined lifetime.
  Dependencies a user or agent creates elsewhere do not extend that lifetime. In the maintainer’s words, “This is a
  non-issue, and we need to update the spec to say so. Otherwise, we could have a nearly infinite number of random
  things that agents can concoct as problems to fix. Git worktrees is just one example. You could have some tree of
  files somewhere that puts a symlink into the tree, right? You can invent a bunch of things, or you can start some
  process and demonize it, and that process is assuming some file, blah blah blah. This is not our responsibility. It is
  our responsibility to serve up the working copy for the duration of the session, and if it's a managed checkout, it
  gets deleted at the end. That is simply the behavior, and the user needs to use it appropriately. This applies to any
  other resources like this.”
- Completion criteria: Clarify the managed-resource principle in the product contract and R-05NVN, R-A06K5, R-GQKEJ and
  R-CAKMB. A managed checkout serves the sessions that use it under Farhelm’s existing rules. Keep the current move to
  Trash and permanent deletion lifecycle. Explain why unrelated worktrees, symlinks and detached processes that depend
  on the checkout are the user’s responsibility. Apply the same principle to comparable session resources without
  changing their specified lifetimes. No detection, new warnings, blocking or code changes.

## Implementation and verification

Document lifetime boundaries in the product contract and managed checkout rules. Explain external dependencies using
manually created worktrees, symlinks and independent processes. Verify consistency with the existing last-reference and
Trash lifecycle. Leave cleanup unchanged.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/checkout-lifetime` and invoke `agent-resumeable`
immediately with the absolute path of log.md in that directory. A missing log means a fresh run. Otherwise reconcile it
with the checkout and open PRs and resume. Follow `plans/.agents/outside-files.md`, "Files outside the repository".
Start the watchdog below immediately after resume, before delegating.

Use no-workhorse mode. Stop any active galaxy-brain orchestration. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`. Never assign your own work to a weaker model or lower effort. Consider same-model, same-effort
agents for independent work when they save time without sacrificing quality. Isolate conflicting work in separate
worktrees or jj workspaces and integrate it yourself. The resume check, cold reads of a block and report, spec review
when required and user-facing text review are exempt per `plans/AGENTS.md`, "Sub-agents this file requires". Keep the
specified review models. Use `scode-harness-shellout` when a required agent is unavailable natively.

Execute only this outcome under `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes". Use
`jjstack` and `plans/.agents/executing.md`, "Executing one plan". Make one draft PR from main@origin or resume this
plan's own PR, never another plan's. Use bookmark `plan/checkout-lifetime/01-outcome`. Restructure corrections into that
PR, including work from earlier sessions. Remove the finding and index entry. Graduate the outcome with change ID,
bookmark and then PR URL in the same change per `review_feedback_queue/AGENTS.md`, "Lifecycle". No TODO removal. Never
edit plans directly, publish or merge. Leave website docs pages and screenshot scripts alone. Follow `AGENTS.md`,
"Conventional Commits", "Changelog fragments" and "Tests and validation". The release highlight decision is separate.

Before finishing the PR require one fresh-context **Opus High** reviewer, with no author conversation. Supply checkout
root, commit range or bookmark, goal, findings path in private scratch and this charter. Review general correctness
against acceptance criteria, bugs, missed cases, broken invariants, design fit, simpler alternatives and idiomatic use
of each language. Write findings to that file most severe first, with file, quoted code, problem and smallest fix. Edit
nothing else and touch no VCS state. Resolve findings before finishing.

Before a substantial departure or another repair round after repeated corrections, reassess necessity with a fresh agent
at your model and effort. Reuse a suitable checkpoint. Give it the original request and decisions, outline, diff,
proposed change, why it is needed, the rejected simpler option, and a private findings path. Keep any delegation within
scope. Have agents report unapproved dependencies, checks and incomplete work without building the extra machinery. Use
this charter:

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

Never ask the maintainer anything in conversation. Decide routine forks, including close reuse choices within scope, and
log major decisions as DECISION with alternatives and reasoning. Remove unnecessary machinery. If a guarantee must
weaken, scope expand, required work drop or a maintainer decision is missing, use only an agreed fallback or block per
step 10. Continue independent work. Apply a scope reduction to obligations, code and checks. Neither logs nor reviewers
authorize changes. Include observations and follow-ups in the report. Done means the verified outcome and latest
Decisions are satisfied, its draft PR exists and has passed all applicable gates. Close with the delivery report under
steps 11 and 12.

## Resource watchdog

Use the realpath of `scripts/watchdog` in the installed scode-build-goal skill. Keep
`farhelm-plan-checkout-lifetime-watchdog.json` in the parent of the executing checkout, outside the record. Sample every
60 seconds with one `--path` each for the checkout, home, system temporary directory, status directory and session
scratch. Restart with any additional worktree or build filesystem, measuring missing paths at the nearest existing
parent. Use defaults. Disk alerts below 5 GiB (a quarter on volumes under 20 GiB) or below both 10% and 20 GiB. Memory
including cgroup limits alerts below both 10% and 4 GiB available. Expect another alert per further quarter lost and a
recovery notice.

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

**Defer spec review to landing (#6855)** under `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 and
the batch exception. Check the actual work against this plan before each push and delivery. If it follows the plan,
record the deferral in the log and report. If it diverges or you are unsure, run the normal executor reviews. Follow
`.agents/spec-compliance-review.md`, "Repeating a review". Block on any unlisted change needing the maintainer. Verified
local wording fixes do not restart ordinary reviews, scope assessment or unaffected tests.

Checked root triggers in `INTERNALS.md` and cross-cutting concerns. No release site, feedback link, database migration,
installer layout, new outbound connection or new restart dependency. No supervisor or terminal wire, durable format,
upgrade compatibility, harness, provider, credentials or destructive action change except as scoped below. Clarify the
existing resource lifetime under checkouts and checkouts-trash. No runtime changes.

### Must honor

- R-GQKEJ — Preserve VCS-neutral session operation and the current managed checkout lifecycle. Leave ordinary
  VCS-neutral operation and the narrow managed-checkout exceptions intact.
- R-RXSFZ — Keep symlink, mount and retained working-folder protections. Preserve symlink, mount and retained
  working-folder removal checks.
- R-3GKXF — A user's environment-session Delete skips recoverable Trash. Keep ordinary archive ownership checks. Keep
  identity guards and the separate environment deletion exceptions.
- R-QQ90R — All sessions using the checkout or canonical subdirectories count, even after exit. Count all sessions in
  the checkout or its canonical subdirectories, including ended ones.
- R-08S7B — Ordinary archive happens only after release of the final reference. Only the final reference triggers
  ordinary archiving.
- R-569FE — External dependency responsibility leaves explicit protections and remote-host boundaries intact.
- R-0H21T — An unsafe archive leaves the folder and never blocks session deletion.
- R-74JV4 — Keep the path and reason notice when a checkout cannot be archived.
- R-NN29A — Keep protection for folders of stopped sessions.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-GQKEJ (follows the settled decision). Planning baseline — “Managed checkouts and spare builds are in part
  `checkouts`.” Proposed wording — “Managed checkouts and spare builds are in part `checkouts`. Dependencies the user or
  an agent creates elsewhere, such as linked worktrees, symlinks or independent processes, do not extend a managed
  resource’s specified lifetime. The user manages those dependencies.”
- R-A06K5 (follows the settled decision). Planning baseline — “A checkout request creates no branch or worktree
  workflow, and later session operations do not infer one.” Proposed wording — “A checkout request creates no branch or
  worktree workflow. Later operations never infer one, including when an external Git worktree depends on the checkout.”
- R-05NVN (follows the settled decision). Planning baseline — “Last-reference Delete moves the checkout directory
  intact; it does not inspect, reset or clean its repository state.” Proposed wording — “When last-reference Delete
  archives a checkout, it moves the directory intact without inspecting, resetting or cleaning repository state.
  External worktrees may break on that move and lose shared commits on permanent cleanup.”
- R-CAKMB (follows the settled decision). Planning baseline — “Farhelm owns the reserved spare container and anything
  already in it as soon as its parent serves as a checkout root, including when that root defaults to the sandbox home.”
  Proposed wording — “Farhelm owns the reserved spare container and anything already in it as soon as its parent serves
  as a checkout root, including when that root defaults to the sandbox home. Session references follow R-QQ90R. Other
  dependencies such as external worktrees, symlinks or detached processes are the user's responsibility and do not delay
  archiving or removal.”

## Release note

No release note needed.
