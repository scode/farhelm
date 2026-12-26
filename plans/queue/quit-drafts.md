# Ask before quitting with unfinished messages

Execute the outcome under `restart-to-update-drops-unsent-prompts.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked to
schedule execution of the decisions in #6855. This is the entire scope for this PR.

Wait for `ended-drafts.md`, `failed-first-message.md`, `preserve-answer.md` to land first.

## Settled outcome

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. Quit, window close and updating can lose local drafts and partial answers.
  The update says sessions keep running, which does not preserve desktop input. No live reproduction.
- Decision: On 2026-12-26, “Should unfinished messages survive closing Farhelm or rebooting the host?” settled 4 items.
  The maintainer chose “Keep it until you quit — Let you copy drafts and failed messages, mark uncertain delivery, and
  warn before replacing a session or quitting with unfinished work. A crash can still lose text. Medium to large
  change.” Give users a chance to keep unfinished input before leaving Farhelm. Update R-YC4WY, R-F8PMQ, R-WP6AH.
- Completion criteria: Warn before Quit, closing the window or restarting for an update would discard drafts or partial
  answers. Identify affected sessions and allow cancellation. Keep this in memory only. No new persistent storage or
  automatic resend.

On 2026-12-26 the maintainer chose “Include recovery text” in response to “Which unfinished messages should trigger a
warning before quitting or replacing a session?” The confirmed passages below specify the choice.

## Implementation and verification

Use one desktop check for unfinished input before Quit, window close and update restart. Show affected sessions in one
cancellable question. Verify each exit path with empty and nonempty drafts and partial form answers. Keep normal
unattended exits outside those paths unchanged. Include only-copy recovery messages in both Quit and Replace
protections, with the same mandatory warning despite Skip for replacement. Intercept before destroying views or starting
the update helper. Keep transfer cleanup unchanged. Main now requires confirmation for permanently lost status, too
(#6839). Keep that independent exception in summary, detail, help and tests, including mixed batches. The approved draft
wording addresses draft loss only. Preserve the permanent-status clause alongside it wherever they overlap.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/quit-drafts` and invoke `agent-resumeable`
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
plan's own PR, never another plan's. Use bookmark `plan/quit-drafts/01-outcome`. Restructure corrections into that PR,
including work from earlier sessions. Remove the finding and index entry. Graduate the outcome with change ID, bookmark
and then PR URL in the same change per `review_feedback_queue/AGENTS.md`, "Lifecycle". No TODO removal. Never edit plans
directly, publish or merge. Leave website docs pages and screenshot scripts alone. Follow `AGENTS.md`, "Conventional
Commits", "Changelog fragments" and "Tests and validation". The release highlight decision is separate.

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
`farhelm-plan-quit-drafts-watchdog.json` in the parent of the executing checkout, outside the record. Sample every 60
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
upgrade compatibility, harness, provider, credentials or destructive action change except as scoped below. Check
direct-agents, attachments, app-updates and destructive-consent. Exit and replacement can lose local recovery text. No
new persistence or change to updater layout.

### Must honor

- R-R6TZG — Expose the full consequences, warnings, consent, status and unavailable or busy states to assistive
  technology.
- R-07RYQ — Escape host and agent text outside raw terminals, including accessible names.
- R-R5MY8 — Check before initiating update relaunch. Running sessions survive an authorized restart.
- R-W8J6F — Keep main-window close and Cmd+Q on the app's quit path with no new Close Window menu item.
- R-W5BYY — Once exit is confirmed interrupt unfinished transfers without waiting. Interrupt unfinished transfers when
  the user proceeds to quit.
- R-KD04V — Use desktop memory only in the current UI session. Preserve reset behavior and never replay lost edits.
- R-9K1CK — Held or composing Enter cannot answer a new question.
- R-6V6DF — Retain the answer guard and later-click suppression for confirmations and direct-agent answers.
- R-4PAGG — Start unexpected-risk, credential, import, whole-environment and bulk environment Delete questions on
  Cancel. Keep single connected session deletion distinct. Start unexpected-risk, import, saved credential, disposable
  host and any environment batch Delete confirmations on Cancel.
- R-N9C6S — Combine host values with the app's own words only through HostSentence.
- R-RAYAX — Draw host values in prompt bodies through the host-text element. Draw host values in question bodies with
  the host-text element.
- R-TRNS6 — Escape host values in visible and accessible dialog titles through a host sentence.
- R-NJES0 — Give every control a label, hover help and accessibility role, even when unavailable.
- R-B403W — Keep prompt delivery uncertainty separate from command reply loss. Add no launch retry keys or lost-reply
  reconciliation.
- R-H800G — Keep user drafts and recovery text outside the shared helm store and avoid copying live shared state into
  views.
- R-PFA82 — Retire UI-session work and reject stale callbacks on UI reset. Keep transient async owners and callbacks
  scoped to their UI session.
- R-J76YW — Only a UI session reset clears transient drafts, dialogs and menus at the reset boundary. A host reconnect
  or reboot alone does not reset the UI session.
- R-C8037 — Identify sessions by host entry and bare ID together, never by bare ID across hosts.
- R-2JEE1 — Use the shared prompt for GUI confirmations. Keep agent questions and permission options in the agent
  surface.
- R-CYFE7 — Freeze the displayed targets, consequences and preconditions and bind the answer to them.
- R-DT3YT — Carry the displayed target, consent settings and other command inputs from the control.
- R-TS3VJ — Require presentation of the relevant frame before acting. Drawing alone is insufficient.
- R-45WFZ — Require a fresh deliberate press after the current question appears, including after rewording. Reject stale
  and repeated clicks.
- R-2TZ5M — Live checks may refuse the shown action but cannot silently retarget it.
- R-J71VR — Only the shared focus coordinator moves focus.
- R-8GH0R — Keep one drawn focus target at each step and respect the topmost focus trap and approval region.
- R-37E83 — Preserve local undelivered recording recovery, including across resets and quit. Never send on startup. Keep
  the private local holder and undelivered recording recovery across exits and resets.
- R-06NS4 — On actual quit stop pending recording without waiting for microphone permission, native cleanup or uploads.
- R-FW5K0 — Keep partial form answers out of warnings and logs. Honor withdrawals and answer each request at most once.
  Preserve form identity and withdrawal, never disclose answers in warnings. Keep form answers out of logs and warnings.
- R-19ZMS — Keep running sessions and finish the Mac update through quit and reopen.
- R-X1JQC — Desktop draft loss and session survival on client exit are separate.
- R-B37QE — Keep recovery separate for identical bare IDs on different hosts.
- R-KJ5VF — Equivalent controls for the same action and target share behavior and pending confirmation.
- R-0GZCQ — Give actionable errors and never close as if a failed operation succeeded.
- R-S6GA7 — Accepted mutations outlive the client.
- R-SQDGV — Ask before spawning the relaunch helper. Quit only on successful helper start and leave the supervisor
  running.
- R-82M7N — Recheck current eligibility after confirmation before restarting.
- R-6F174 — A detached installation remains independent of quitting.
- R-XBPQ5 — Keep focus inside the active trapping layer with the existing approval-card exception. Keep focus within the
  active layer and permitted higher surfaces.
- R-BHA03 — Render peer-supplied targets with escaped, direction-isolated text in questions and accessible names.
- R-A70GF — Never resend. Keep the outbox's evidence and local recovery copies distinct.
- R-KJ9BA — Closing the app leaves running sessions alone.
- R-ZBSXP — Preserve cleanup and the final-publication race.
- R-FSJA7 — Keep both Tab directions inside modal dialogs, including reachable scroll regions.
- R-DK175 — Restore prior focus on dismissal subject to the stated exceptions.
- R-Y06B7 — Closing the desktop leaves the supervisor and sessions running.
- R-W4PPP — Keep new scrollable areas reachable and scrollable by keyboard, including both axes for an oversized final
  screen.
- R-GD5AH — Update docs/install_uninstall.md in this PR to describe the cancellable Restart to update check, including
  recovery-only text.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-WP6AH (wording confirmed by the maintainer on 2026-12-26). Planning baseline — “Quit closes the desktop app promptly
  without waiting for in-flight uploads or requests; no graceful-completion window may delay it.” Proposed wording —
  “Before Quit, main-window close or Restart to update discards drafts, partial answers or the only locally recoverable
  copies of failed or uncertain messages, name the affected sessions and allow cancellation. Apply the same protection
  to those copies as to drafts when replacing a session. Once confirmed, quit promptly without waiting for uploads or
  requests.”
- R-YC4WY (follows the settled decision). Planning baseline — “What the user entered and didn't send is kept while that
  same form waits, also across a switch to another session, and is gone when the app quits or its connection to its helm
  resets (R-KD04V).” Proposed wording — “Keep unsent answers while that same form waits, including across session
  switches. They go on quit or a reset of the connection to the helm (R-KD04V). Before Quit, window close or restart for
  an update would lose them, name their sessions and offer cancellation (R-WP6AH).”
- R-R5MY8 (follows the settled decision). Planning baseline — “quit and reopen on the new version; sessions keep
  running” Proposed wording — “before starting the restart, let the user cancel if the app would lose drafts, partial
  answers or the only recoverable copies of failed or uncertain messages (R-WP6AH) and name the affected sessions. On
  proceeding, quit and reopen on the new version with sessions still running”
- R-F8PMQ (follows the settled decision). Planning baseline — “What the user filled into a waiting form (R-YC4WY) is
  kept beside it, for that form only.” Proposed wording — “What the user filled into a waiting form (R-YC4WY) is kept
  beside it, for that form only. Include drafts and partial answers across sessions in the cancellable exit check
  (R-WP6AH).”
- R-CR7XB (follows the settled decision). Planning baseline — “a Replace, single or bulk, that would close an open
  terminal tab or strand a retained draft after the agent ended” Proposed wording — “a Replace, single or bulk, that
  would close an open terminal tab or strand a retained draft after the agent ended. The Replace warning for draft loss
  also applies if replacement would strand the only locally recoverable copy of a failed or uncertain message (R-WP6AH),
  even with Skip on.”
- R-0CP42 (follows the settled decision). Planning baseline — “deleting or replacing a session with open terminal tabs,
  replacing an ended session with a retained draft (R-PAD9D, R-CR7XB)” Proposed wording — “deleting or replacing a
  session with open terminal tabs, replacing an ended session with a retained draft (R-PAD9D, R-CR7XB). The Replace
  warning for draft loss also applies if replacement would strand the only locally recoverable copy of a failed or
  uncertain message (R-WP6AH), even with Skip on.”
- R-BTHWQ (follows the settled decision). Planning baseline — “So does Restart/Replace when it would replace a session
  with an open terminal tab or strand a retained draft after exit (R-4B1FS).” Proposed wording — “So does
  Restart/Replace when it would replace a session with an open terminal tab or strand a retained draft after exit
  (R-4B1FS). The Replace warning for draft loss also applies if replacement would strand the only locally recoverable
  copy of a failed or uncertain message (R-WP6AH), even with Skip on.”
- R-9H18Q (follows the settled decision). Planning baseline — “Replace asks unless session confirmations are skipped, no
  open tab is shown and no unsent draft would be stranded. The marked bar’s Restart/Replace asks once before any
  replacements and identifies which sessions start fresh and lose their prior session and output. Skip can bypass this
  question only if no replacement would close a displayed terminal tab or strand an unsent draft.” Proposed wording —
  “Replace asks unless session confirmations are skipped, no open tab is shown and no unsent draft would be stranded.
  The marked bar’s Restart/Replace asks once before any replacements and identifies which sessions start fresh and lose
  their prior session and output. Skip can bypass this question only if no replacement would close a displayed terminal
  tab or strand an unsent draft. The Replace warning for draft loss also applies if replacement would strand the only
  locally recoverable copy of a failed or uncertain message (R-WP6AH), even with Skip on.”
- R-2PHC8 (follows the settled decision). Planning baseline — “Replace with's launch button confirms the delete. Warn
  before it strands an ended session's draft” Proposed wording — “Replace with's launch button confirms the delete. Warn
  before it strands an ended session's draft. The Replace warning for draft loss also applies if replacement would
  strand the only locally recoverable copy of a failed or uncertain message (R-WP6AH), even with Skip on.”
- R-3VXG8 (follows the settled decision). Planning baseline — “Replace, from the top row or the card, still asks while
  the session has an open terminal tab or replacing it would strand an unsent draft. Include the draft in that question
  (R-CR7XB).” Proposed wording — “Replace, from the top row or the card, still asks while the session has an open
  terminal tab or replacing it would strand an unsent draft. Include the draft in that question (R-CR7XB). The Replace
  warning for draft loss also applies if replacement would strand the only locally recoverable copy of a failed or
  uncertain message (R-WP6AH), even with Skip on.”
- R-4B1FS (follows the settled decision). Planning baseline — “Before any work, Restart/Replace asks once for the batch
  if any session will be replaced, naming each replacement and explaining the loss of the prior session and output. Skip
  session confirmations waives this question only if no replacement shows an open terminal tab or permanently lost
  status and no replacement would strand a retained draft (R-CR7XB). Identify the drafts at risk in that same question.
  A batch with only restarts runs on click.” Proposed wording — “Before any work, Restart/Replace asks once for the
  batch if any session will be replaced, naming each replacement and explaining the loss of the prior session and
  output. Skip session confirmations waives this question only if no replacement shows an open terminal tab or
  permanently lost status and no replacement would strand a retained draft (R-CR7XB). Identify the drafts at risk in
  that same question. A batch with only restarts runs on click. The Replace warning for draft loss also applies if
  replacement would strand the only locally recoverable copy of a failed or uncertain message (R-WP6AH), even with Skip
  on.”

## Release note

No release note needed.
