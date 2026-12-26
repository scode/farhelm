# Confirm irreversible template deletion

Execute the outcome under `unsavable-template-deleted-unasked.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked to
schedule execution of the decisions in #6855. This is the entire scope for this PR.

## Settled outcome

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. Older templates with retired declarations or newly forbidden characters can
  still contain useful work. Delete permanently has no confirmation or undo. No live reproduction.
- Decision: On 2026-12-26, “What should get a second chance before it’s gone for good?” settled four items. The
  maintainer chose “Ask before permanent loss — Name the checkout, old template or saved key and start on Cancel. Keep
  ordinary Undo visible and explain when it ends early. Medium change.” Ask before permanently removing a template that
  cannot be saved again. Update R-GAE06, R-NNAQK.
- Completion criteria: Name the template, explain that there is no Undo and default to Cancel. Leave ordinary template
  deletion reversible.

## Implementation and verification

Use the existing template editor’s permanent-delete branch for a named question with Cancel selected. Exercise an older
unsavable command, cancellation, explicit deletion and the ordinary Undo path.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/confirm-old-template` and invoke `agent-resumeable`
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
plan's own PR, never another plan's. Use bookmark `plan/confirm-old-template/01-outcome`. Restructure corrections into
that PR, including work from earlier sessions. Remove the finding and index entry. Graduate the outcome with change ID,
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
`farhelm-plan-confirm-old-template-watchdog.json` in the parent of the executing checkout, outside the record. Sample
every 60 seconds with one `--path` each for the checkout, home, system temporary directory, status directory and session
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
upgrade compatibility, harness, provider, credentials or destructive action change except as scoped below. Check
templates and keyboard-focus for permanent loss and Cancel-first behavior.

### Must honor

- R-R6TZG — Expose the full consequences, warnings, consent, status and unavailable or busy states to assistive
  technology.
- R-07RYQ — Escape host and agent text outside raw terminals, including accessible names.
- R-F116A — Keep ordinary Delete immediate with one in-dialog Undo lasting about ten seconds, ending on close or a later
  deletion and refusing a taken name. Plain Delete remains immediate with one in-dialog ten-second Undo that refuses a
  taken name.
- R-9K1CK — Held or composing Enter cannot answer a new question.
- R-6V6DF — Retain the answer guard and later-click suppression for confirmations and direct-agent answers.
- R-MSEN9 — Authorize only the targets and consequences shown. Preserve the specified exceptions and checks even with
  Skip enabled.
- R-4PAGG — Start unexpected-risk, credential, import, whole-environment and bulk environment Delete questions on
  Cancel. Keep single connected session deletion distinct. Start unexpected-risk, import, saved credential, disposable
  host and any environment batch Delete confirmations on Cancel.
- R-N9C6S — Combine host values with the app's own words only through HostSentence.
- R-RAYAX — Draw host values in prompt bodies through the host-text element. Draw host values in question bodies with
  the host-text element.
- R-TRNS6 — Escape host values in visible and accessible dialog titles through a host sentence.
- R-NJES0 — Give every control a label, hover help and accessibility role, even when unavailable.
- R-2JEE1 — Use the shared prompt for GUI confirmations. Keep agent questions and permission options in the agent
  surface.
- R-CYFE7 — Freeze the displayed targets, consequences and preconditions and bind the answer to them.
- R-DT3YT — Use the target, consent settings including Skip, and other inputs shown by the control.
- R-TS3VJ — Require presentation of the relevant frame before acting. Drawing alone is insufficient.
- R-45WFZ — Require a fresh deliberate press after the current question appears, including after rewording. Reject stale
  and repeated clicks.
- R-2TZ5M — Live checks may refuse the shown action but cannot silently retarget it.
- R-6E7NY — While focus is in an inline dialog question, Escape cancels the question first. Give inline questions Escape
  first.
- R-930QX — Preserve keyboard visibility checks for inline answers and the session-row exception.
- R-GYPW2 — Keep fallible answers frozen while pending and show refusals in the question except for defined exceptions.
- R-Z9S77 — Keep the template editor's whole-object draft and accepted refresh semantics.
- R-RY5HT — Keep one request per typed operation key.
- R-J71VR — Only the shared focus coordinator moves focus.
- R-8GH0R — Keep one drawn focus target at every test step, respecting layer boundaries.
- R-KG4WS — Deletion clears shortcuts. Do not assume recreating a template restores them. Deleted shortcuts are cleared
  and never restored by Undo.
- R-Y9CTY — Existing names can still be saved unchanged.
- R-KJ5VF — Equivalent controls for the same action and target share behavior and pending confirmation.
- R-GAE06 — Keep the launch and save distinction for pre-existing disallowed characters.
- R-V8RAK — Editor-only value errors leave ordinary Delete with Undo available.
- R-DP1WE — Tie Undo to this dialog and generation so an earlier timer cannot end a later offer. Keep one
  generation-scoped Undo timer tied to the mounted dialog. Tie Undo's expiry to the current generation and mounted
  dialog. Keep one generation-bound Undo offer inside the mounted Templates dialog. Undo belongs to the mounted dialog
  and cannot survive closing it. Keep only the mounted dialog's current Undo generation alive.
- R-TSDZ2 — Undo restores the loaded copy under existing last-write-wins semantics.
- R-ERVXQ — Undo never restores a cleared quick-launch mark.
- R-NE523 — Undo never restores a freed digit.
- R-XBPQ5 — Keep focus inside the active trapping layer with the existing approval-card exception.
- R-BHA03 — Render peer-supplied targets with escaped, direction-isolated text in questions and accessible names.
- R-MDN9D — Use the stored template's shape for save failures.
- R-0GZCQ — Give actionable failures without success-like dismissal.
- R-FSJA7 — Keep both Tab directions inside modal dialogs, including reachable scroll regions.
- R-DK175 — Restore prior focus on dismissal subject to the stated exceptions.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-95N90 (follows the settled decision). Planning baseline — “Stored templates that fail the shape checks get "Delete
  permanently" with no Undo.” Proposed wording — “For a stored template that fails the shape checks, Delete permanently
  asks first, names the template, explains there is no Undo and starts on Cancel. Only confirmation deletes the named
  template.”
- R-NNAQK (follows the settled decision). Planning baseline — “shows "Delete permanently" with no undo” Proposed wording
  — “shows "Delete permanently". Before removing it, name the template, explain that there is no Undo and start on
  Cancel”
- R-GAE06 (follows the settled decision). Planning baseline — “saving any change to it is refused until those fields are
  fixed.” Proposed wording — “saving any change to it is refused until those fields are fixed. If the stored shape
  prevents Undo, permanent deletion asks first (R-NNAQK).”

## Release note

No release note needed.
