# Keep password typing away from the terminal

Execute the outcome under `sign-in-question-vanishes-unannounced.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked to
schedule execution of the decisions in #6855. This is the entire scope for this PR.

## Settled outcome

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. The form closes at two minutes with no countdown. Focus
  can return to a terminal while the user types. No actual password disclosure was observed. No live reproduction during
  triage.
- Decision: On 2026-12-26, “If a terminal isn’t ready yet, where should your typing go?” settled 4 items. The maintainer
  chose “Protect all four — Keep expired sign-in open until dismissed. Keep typing inside template shortcuts, even when
  refused, until Enter or Escape. Select a new terminal immediately and tell you when it’s too early to type. Medium to
  large change.” A sign-in timeout must not redirect password typing. Update R-K0SBY, R-S0XCJ.
- Completion criteria: Keep the expired sign-in question visible until explicitly dismissed. Prevent subsequent typing
  from reaching the terminal. Keep the timeout and reject expired responses.

## Implementation and verification

Keep the expired sign-in surface inert until dismissed. Respect the existing deadline, clear sensitive input and keep
typing out of the underlying terminal. Check expiry during entry, stale submission and explicit dismissal.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/expired-signin` and invoke `agent-resumeable`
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
plan's own PR, never another plan's. Use bookmark `plan/expired-signin/01-outcome`. Restructure corrections into that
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
`farhelm-plan-expired-signin-watchdog.json` in the parent of the executing checkout, outside the record. Sample every 60
seconds with one `--path` each for the checkout, home, system temporary directory, status directory and session scratch.
Restart with any additional worktree or build filesystem, measuring missing paths at the nearest existing parent. Use
defaults. Disk alerts below 5 GiB (a quarter on volumes under 20 GiB) or below both 10% and 20 GiB. Memory including
cgroup limits alerts below both 10% and 4 GiB available. Expect another alert per further quarter lost and a recovery
notice.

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
upgrade compatibility, harness, provider, credentials or destructive action change except as scoped below. Preserve the
hosts-connection deadline and the keyboard-focus boundary for sign-in secrets.

### Must honor

- R-AMC9A — Do not treat a timeout as an answer or a handoff to another waiting question. Timeout is no answer or
  handoff to another question.
- R-1Q5TH — Keep the underlying page inert while a modal question remains open.
- R-NJES0 — Give every control a label, hover help and accessibility role, even when unavailable.
- R-PFA82 — Retire UI-session work and reject stale callbacks on UI reset. Keep transient async owners and callbacks
  scoped to their UI session.
- R-J76YW — Only a UI session reset clears transient drafts, dialogs and menus at the reset boundary. A host reconnect
  or reboot alone does not reset the UI session.
- R-6E7NY — While focus is in an inline dialog question, Escape cancels the question first.
- R-7G71N — Keep the sign-in hold through an overlapping Remove or Forget reply.
- R-VJ0D4 — Preserve destination drafts after failed sign-in, freeze credential and tunnel saves across identity changes
  and distinguish saved from delivered.
- R-2HHWP — Keep one-shot deadlines independent of window activity and motion.
- R-J71VR — Only the shared focus coordinator moves focus.
- R-8GH0R — Keep one drawn focus target at each step and respect the topmost focus trap and approval region.
- R-TJPYT — Do not let held repeats cross a focus handoff except for the specified navigation cases.
- R-XBPQ5 — Respect the top focus-taking layer and its limited exceptions. Keep focus inside the active trapping layer
  with the existing approval-card exception. Keep focus within the active layer and permitted higher surfaces. Prevent
  focus from escaping the active dialog.
- R-X7RG1 — Preserve Escape priority across capture, layers, dictation and active input, including a form’s composing
  field.
- R-D7K2G — Drop the editable sign-in form with its question ID. Keep an inert expired surface in its place until
  dismissal. Drop the actual answer form and secret when the ID expires. Keep an inert replacement until dismissal.
- R-SH3DN — Give the expired surface a continuing local subject independent of the vanished pending question.
- R-RW94D — Use coordinator recovery when an update removes a focused control. Preserve newer moves.
- R-51X61 — Do not let late results open, focus or select over a user who moved on.
- R-N7GHQ — Do not stall unrelated terminal traffic or hosts behind sign-in, launch or management work.
- R-9AFPY — Clear the answer on expiry and keep it out of diagnostics. Never save or log answers.
- R-KT45S — Arrival on a supervisor connection grants no added authority.
- R-KJ5VF — Equivalent controls for the same action and target share behavior and pending confirmation.
- R-0GZCQ — Explain how to recover at the point of failure. Never dismiss a failed action as if it succeeded.
- R-BN9KY — Treat peer values as untrusted and keep secrets out of diagnostics. Keep credentials and sign-in answers out
  of exposed messages, arguments and logs. Keep managed secrets and sign-in input out of diagnostics and untrusted
  surfaces. Treat remote text as untrusted and keep secrets out of diagnostics. Protect secrets and treat remote answers
  and display names as untrusted. Keep managed secrets and sign-in answers out of diagnostics and exposed arguments.
- R-MX1T3 — Expiry still terminates the attempt and freezes it pending explicit retry or connection edit. Preserve the
  frozen attempt and explicit retry across restart.
- R-BHA03 — Render peer-supplied targets with escaped, direction-isolated text in questions and accessible names.
- R-X9EF2 — Preserve exclusions during pending launches.
- R-9ZQ3Y — Offer Answer only for pending questions.
- R-1664T — Automatic updates never steal focus.
- R-Q2R2Z — Keep Add host inline and preserve destination and alias on cancel.
- R-17698 — Preserve the inline address-change question and destination.
- R-RKE1Q — Removal ends the pending check and question.
- R-CVWH9 — Close a security-key notice when SSH stops waiting.
- R-REZPK — Preserve Tailscale browser sign-in notices.
- R-895Y0 — Late focus restoration cannot override a later user choice.
- R-R6TZG — Expose consent, warning and status text and unavailable or busy states to assistive technology.
- R-6V6DF — Keep fresh input separate from repeat, double-click and answer guards.
- R-REG31 — Preserve the half-second Escape guard after the last layer closes or dictation is cancelled.
- R-FSJA7 — Keep both Tab directions inside modal dialogs, including reachable scroll regions.
- R-DK175 — Restore prior focus on dismissal subject to the stated exceptions.
- R-KR9GC — Recover focus inside the still-open expired surface.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-S0XCJ (follows the settled decision). Planning baseline — “whatever the cause (shell-tab exit, a focused approval
  card going away (R-613A0) and accepted gap in detail).” Proposed wording — “whatever the cause (shell-tab exit, a
  focused approval card going away (R-613A0) and accepted gap in detail). Expiry of an open SSH question keeps the
  expired notice in place until dismissal. Typing there never reaches the terminal.”
- R-D7K2G (follows the settled decision). Planning baseline — “An SSH sign-in answer form lives for one question ID and
  is dropped when that ID leaves the pending list” Proposed wording — “An SSH sign-in answer form lives for one question
  ID. On expiry clear the answer, refuse submission and keep an inert question holding input until explicitly dismissed.
  Otherwise drop the form when its ID leaves the pending list”
- R-K0SBY (follows the settled decision). Planning baseline — “while a failure before any question still retries
  automatically.” Proposed wording — “while a failure before any question still retries automatically. A displayed
  answer question that expires stays visible and inert until explicitly dismissed. Clear the answer and keep typing out
  of the underlying terminal. Expiry still ends the attempt and rejects late answers.”
- R-D1FSJ (follows the settled decision). Planning baseline — “**Send** or Enter answers and **Cancel** stops the
  attempt.” Proposed wording — “while pending, **Send** or Enter answers and **Cancel** stops the attempt. After expiry
  the question accepts no answer and waits for dismissal (R-K0SBY).”

## Release note

No release note needed.
