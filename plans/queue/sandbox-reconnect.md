# Recheck deletion after a sandbox reconnects

Execute the outcome under `bulk-delete-keeps-stale-sandbox-delete.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked to
schedule execution of the decisions in #6855. This is the entire scope for this PR.

Wait for `confirm-interrupted.md` to land first.

## Settled outcome

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. A whole-environment question keeps its original target
  after reconnection. It names the loss but can wrongly say that deleting just the session is impossible. No live
  reproduction during triage.
- Decision: On 2026-12-26, “Should Delete ask again if a sandbox reconnects while you’re deciding?” settled 2 items. The
  maintainer chose “Update the warning and ask again — Show where the sandbox came from and its last known state. After
  reconnecting, ask about deleting just the chosen sessions instead. Medium change.” A restored connection changes what
  needs deleting. Update R-F6ZZ7, R-FMMJV. In the maintainer’s words, “Assuming this is reasonably straightforward,
  otherwise it is not worth the complexity.”
- Completion criteria: Withdraw a stale whole-sandbox or container deletion question after reconnect. Require a fresh
  decision about deleting just the chosen sessions. Explain if deleting the last session still removes the environment.
  Proceed only if reasonably straightforward. If this requires substantial complexity, stop before implementing and
  report that it fell outside the approved scope.

## Implementation and verification

Recheck the existing delete target against current connection state before accepting. Withdraw obsolete
whole-environment consent and require a fresh choice for the narrower scope. Test reconnect for single and batch actions
and last-session cleanup. Stop if this needs substantial new coordination. Withdraw the stale question as reachability
changes. Recheck at confirmation. Preserve explicit whole-sandbox deletion in Hosts.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/sandbox-reconnect` and invoke `agent-resumeable`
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
plan's own PR, never another plan's. Use bookmark `plan/sandbox-reconnect/01-outcome`. Restructure corrections into that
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
`farhelm-plan-sandbox-reconnect-watchdog.json` in the parent of the executing checkout, outside the record. Sample every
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
upgrade compatibility, harness, provider, credentials or destructive action change except as scoped below. Revalidate
the deletion scope under environments-sandbox-sessions and destructive-consent.

### Must honor

- R-R6TZG — Expose the full consequences, warnings, consent, status and unavailable or busy states to assistive
  technology.
- R-07RYQ — Escape host and agent text outside raw terminals, including accessible names.
- R-9K1CK — Held or composing Enter cannot answer a new question.
- R-6V6DF — Retain the answer guard and later-click suppression for confirmations and direct-agent answers.
- R-G7ACS — Never add targets, accept a stale answer or dispatch on reword alone. Keep Restart/Replace exclusions and
  report skipped targets. Reword on changed consequences. Never gain targets or dispatch on a stale answer. Preserve
  stricter Restart/Replace exclusions.
- R-WDCMN — Dismissal leaves marks intact. Return focus to the marked count on confirmation. Cancellation retains marks.
  Confirmation returns focus to the marked count.
- R-MSEN9 — Authorize only the targets and consequences shown. Preserve the specified exceptions and checks even with
  Skip enabled.
- R-9BG71 — Preserve the independent supervisor checks for open tabs, ended agents and the same failed run, including
  skipped and batch prompts.
- R-4PAGG — Start unexpected-risk, credential, import, whole-environment and bulk environment Delete questions on
  Cancel. Keep single connected session deletion distinct. Start unexpected-risk, import, saved credential, disposable
  host and any environment batch Delete confirmations on Cancel.
- R-KZ5JW — Both environment Delete scopes always require consent, including in a batch. Neither environment Delete can
  be skipped, including bulk.
- R-CGF1W — Name permanent checkout removal and loss of the whole sandbox if last, preserving recipe-base snapshots.
  Warn about permanent checkout loss and last-session destruction before connected Delete.
- R-313KE — Keep the connected container's conditional deletion and surviving-session report. Container session Delete
  always asks and states both remaining-session outcomes.
- R-V1F7P — Never escalate an unanswered or refused session Delete into resource removal. Never upgrade a per-session
  refusal to whole-resource deletion without fresh consent.
- R-N9C6S — Combine host values with the app's own words only through HostSentence.
- R-RAYAX — Draw host values in prompt bodies through the host-text element. Draw host values in question bodies with
  the host-text element.
- R-2JEE1 — Use the shared prompt for GUI confirmations. Keep agent questions and permission options in the agent
  surface.
- R-CYFE7 — Freeze the displayed targets, consequences and preconditions and bind the answer to them.
- R-DT3YT — Use the target, consent settings including Skip, and other inputs shown by the control.
- R-TS3VJ — Require presentation of the relevant frame before acting. Drawing alone is insufficient.
- R-45WFZ — Require a fresh deliberate press after the current question appears, including after rewording. Reject stale
  and repeated clicks.
- R-2TZ5M — Live checks may refuse the shown action but cannot silently retarget it. Live facts can veto stale dispatch
  but never authorize a different target.
- R-RY5HT — Keep one request per typed operation key.
- R-BW9DK — Reword the bulk question in place on changes to targets or consequences. Reword changed bulk consequences in
  place. Reword bulk questions in place as consequences change.
- R-DAVT7 — Replace wording and frozen value together while preserving the layer and focus handles. Replace the words
  and frozen action together while preserving focus. Replace the words and frozen effects together, retaining focus.
  Update the frozen value and wording together while retaining layer and focus.
- R-MND9D — Never reword a closed question or one with an attempt in flight.
- R-0Q647 — Dismissal restores prior focus. Confirming moves focus to the marked count.
- R-16YDR — Provide a keyboard scroll stop when the bulk question can overflow. Make overflowing target lists keyboard
  scrollable.
- R-08Z5Q — Share single-session availability checks and show live refusals. Preserve separate bulk eligibility and
  header-only confirmation for ordinary completed rows without tabs.
- R-5939G — Retain independent no-tabs and ended guards, failed-run pinning and re-arming when run or ended state
  changes. Keep independent liveness and tab guards and the displayed failed run. Preserve snapshot guards, failed-run
  fencing and bulk re-arming.
- R-399SH — Keep the existing displayed Stop and Delete guards, including the distinct non-ended direct Error run check.
- R-P529B — Use the connected session Delete route and guards for individual sessions. Keep whole-environment consent
  separate and preserve carry-on behavior. Use session Delete guards after fresh consent and retain late-answer
  handling. Keep the session deletion flag separate from whole-environment removal. Keep single-session deletion
  distinct from whole-environment consent and preserve failed-run and timeout behavior.
- R-J71VR — Use the focus coordinator for focus moves. Move focus through the shared coordinator.
- R-8GH0R — Keep one drawn focus target at every test step, respecting layer boundaries.
- R-RW94D — Use coordinator recovery when an update removes a focused control. Preserve newer moves.
- R-51X61 — Do not let late results open, focus or select over a user who moved on.
- R-DZJJT — Bind pending consent to the same entry and session through waits.
- R-S5M76 — Distinguish an ordinary suspension from last-session or environment deletion, which destroys the
  environment.
- R-3GKXF — A user's environment-session Delete skips recoverable Trash. Keep ordinary archive ownership checks.
- R-5HNEH — The supervisor determines last-session status from all session rows under admission.
- R-S3E58 — Non-final environment deletion discards only the last reference to a checkout.
- R-BDF96 — A final Delete seals the environment without archiving.
- R-V46F9 — Connected environment sessions use per-target deletion. Connected environments receive one delete per
  selected session. Coalesce only unreachable environments. Connected environment Delete acts per chosen session,
  coalescing only unreachable resources. Delete each marked environment session via its connected host. Coalesce
  whole-resource deletion only for hosts that cannot be asked.
- R-6JWHW — Whole-environment deletion when unavailable needs no Resume. Keep deletion available for genuinely
  unreachable environments without requiring Resume.
- R-7GYHB — Only the warned deletion may take leftovers. Preserve warning about all remaining work on any
  still-applicable whole-environment choice.
- R-RY01J — Only displayed marks supply bulk targets.
- R-7VQSH — Never cancel or widen accepted work.
- R-6P0SX — Pending decisions retain the full session IDs shown.
- R-48XTJ — Use the existing exhaustive decision sites for harness and provider differences. Use the existing exhaustive
  decision homes for harness or provider differences. Keep exhaustive dispatch for harness and provider decisions. Keep
  harness and provider decisions in exhaustive dispatch. Use exhaustive harness and provider decision homes for any
  distinctions.
- R-KJ5VF — Equivalent controls for the same action and target share behavior and pending confirmation.
- R-0GZCQ — Explain how to recover at the point of failure. Never dismiss a failed action as if it succeeded.
- R-S6GA7 — Accepted mutations outlive the client.
- R-C2J4H — Keep provider-specific explanations in the exhaustive UI module. Keep provider wording in the shared UI
  home. Keep provider wording in the common environment UI home.
- R-QPZ8A — Cached member names do not establish a complete or live list. Names from the cache never imply complete
  membership. A cached list of affected sessions can be incomplete.
- R-XBPQ5 — Keep focus inside the active trapping layer with the existing approval-card exception.
- R-BHA03 — Render peer-supplied targets with escaped, direction-isolated text in questions and accessible names.
- R-K0WA9 — Use stable target IDs.
- R-2ZREY — Keep existing refusals when target changes.
- R-HKQQ0 — Preserve the warned whole-container fallback when the supervisor cannot be asked or fails to answer.
- R-TRNS6 — Escape host values in visible and accessible dialog titles through a host sentence.
- R-NJES0 — Keep controls labelled, helped and roled, including unavailable actions.
- R-MVW5B — Keep per-target consequences, host grouping where applicable, and fixed warnings in bulk Stop and Delete.
- R-YKQTS — Dispatch one connected Delete per selected session. The supervisor decides whether to seal.
- R-CNY1E — Never infer that the chosen session is last from the desktop or helm list.
- R-9953G — Keep explicit Delete sandbox in Hosts a whole-sandbox action.
- R-FSJA7 — Keep both Tab directions inside modal dialogs, including reachable scroll regions.
- R-DK175 — Restore prior focus on dismissal subject to the stated exceptions.
- R-YNKQ8 — Preserve action-specific initial focus and Cancel exceptions.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-F6ZZ7 (follows the settled decision). Planning baseline — “Marked sessions of a sandbox the helm could not ask when
  the bulk modal opened get the whole-sandbox Delete once per sandbox, and the modal says which rows are which.”
  Proposed wording — “Offer whole-sandbox Delete once per sandbox while the helm cannot ask it. If the sandbox
  reconnects while the question is open, withdraw that offer and ask afresh about deleting only the selected sessions,
  including the last-session consequence. Identify each row’s outcome.”
- R-FMMJV (follows the settled decision). Planning baseline — “Rows of one the helm could not ask when the question
  opened name the whole-resource Delete consequence, including when several marked sessions share it; that Delete runs
  once per resource.” Proposed wording — “While the helm cannot ask, name the whole-resource consequence and delete only
  once per resource. If the sandbox or container reconnects while deciding, reword for per-session deletion and require
  a fresh answer, even if the old answer arrives before redraw.”
- R-HE8FA (follows the settled decision). Planning baseline — “It works while the sandbox is suspended or disconnected,
  through the ordinary Tensorlake deletion path.” Proposed wording — “It works while the sandbox is suspended or
  disconnected, through the ordinary Tensorlake deletion path. If the sandbox reconnects while the user decides on a
  session’s Delete, withdraw the whole-sandbox offer and ask afresh about session deletion, including what happens if it
  is last.”
- R-P529B (follows the settled decision). Planning baseline — “The separate whole-environment confirmation covers all
  sessions and runs.” Proposed wording — “The separate whole-environment confirmation covers all sessions and runs. When
  the sandbox or container reconnects while the user decides about session deletion, withdraw that offer and require
  fresh per-session consent, including the last-session consequence.”
- R-HKQQ0 (follows the settled decision). Planning baseline — “it works paused or disconnected.” Proposed wording — “it
  works paused or disconnected. If the container reconnects while deciding, withdraw this session-driven offer and ask
  afresh about deleting the chosen sessions (R-313KE).”

## Release note

No release note needed.
