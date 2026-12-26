# Wait for Send when recording times out

Execute the outcome under `stray-tap-records-and-sends.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked to schedule
execution of the decisions in #6855. This is the entire scope for this PR.

## Settled outcome

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. A quick tap can start continuous recording. With permission and an eligible
  session, the ten-minute limit can send audio even in the background. Accidental tap frequency is unknown. No live
  reproduction.
- Decision: On 2026-12-26, “Should a recording ever be sent just because ten minutes passed?” settled this item. The
  maintainer chose “Wait for Send — At ten minutes stop recording and keep the audio on this computer until you send or
  discard it. Keep intentional stop-and-send gestures. Medium change.” A recording time limit is not permission to send
  audio. Update R-6VHWT, R-MC1DX.
- Completion criteria: At ten minutes stop recording and keep the audio locally available for Send or Discard. Never
  transmit because time elapsed, including in the background. Preserve intentional stop-and-send gestures. No new menu
  bar integration or automatic stop on switching apps.

## Implementation and verification

Treat reaching ten minutes as an interruption using the existing local recording recovery controls. Check foreground and
background timeouts, Send, Discard and deliberate stop-and-send gestures. No menu bar or app-switch feature. Include the
full local recovery case and both foreground and continued recordings. Preserve the existing Send deadline.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/voice-send` and invoke `agent-resumeable`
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
plan's own PR, never another plan's. Use bookmark `plan/voice-send/01-outcome`. Restructure corrections into that PR,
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
`farhelm-plan-voice-send-watchdog.json` in the parent of the executing checkout, outside the record. Sample every 60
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
voice-dictation and attachments. Remove timeout-triggered transmission and keep the existing manual path.

### Must honor

- R-2P4J5 — Release the idle hold on stop. Keep the distinct microphone-opening timeout, active-hold cancellation and
  interrupted capture rules. Release recording activity and keep audio on interruption. Preserve the separate microphone
  opening deadline.
- R-NJES0 — Preserve a label, hover help and an accessibility role for each control.
- R-2HHWP — Keep one-shot deadlines independent of window activity and motion.
- R-37E83 — Preserve local undelivered recording recovery, including across resets and quit. Never send on startup. Keep
  existing local recovery, including across restarts, separate from delivered temporary audio. Keep the private local
  holder and undelivered recording recovery across exits and resets. Preserve local undelivered recording storage and
  explicit recovery without automatic sends. Preserve private kept recordings across resets and quit, with no automatic
  send at startup.
- R-EX0PX — Keep up to 9,600,000 samples including the fitting prefix of the last buffer and signal the limit. Keep the
  sample cap distinct from opening deadlines. Cap the combined audio at 9,600,000 samples, independent of opening
  delays. Keep the first 9,600,000 samples and signal the cap. Keep the sample-based ten-minute limit and final partial
  buffer.
- R-22S1P — Keep opening and Send deadlines separate from the audio cap. Prevent late callbacks from reviving capture.
  Preserve input failure deadlines and shutdown reporting without late revival. Preserve opening and deliberate Send
  deadlines and ignore late callbacks.
- R-59V36 — Release the channel's idle suspension hold when recording stops.
- R-06NS4 — On actual quit stop pending recording without waiting for microphone permission, native cleanup or uploads.
- R-6YTCT — Retain carried attachment notices and local interrupted dictation without retrying uploads.
- R-X7RG1 — Preserve Escape priority across capture, layers, dictation and active input, including a form’s composing
  field.
- R-0GZCQ — Give actionable failures without success-like dismissal.
- R-27FD6 — A permission request or waiting form still blocks automatic submission of a deliberately sent recording.
- R-FGZ0Q — Stop and supervisor startup retain attachments except for interrupted Delete reconciliation.
- R-R6TZG — Expose consent, warning and status text and unavailable or busy states to assistive technology.
- R-Y35VV — Keep focused input ownership, IME and repeat protections, dictation precedence, slash-menu completion and
  the covered permission bar guard.
- R-6V6DF — Keep fresh input separate from repeat, double-click and answer guards.
- R-REG31 — Preserve the half-second Escape guard after the last layer closes or dictation is cancelled.
- R-E29QB — Retain explicit voice Send controls without adding a raw terminal composer.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-6VHWT (follows the settled decision). Planning baseline — “Hold for about 300 ms or longer and release to stop and
  send. Release sooner to keep recording hands-free until the next press or a click on Send.” Proposed wording — “Hold
  for about 300 ms or longer and release to stop and send. Release sooner to keep recording hands-free until the next
  stop-and-send gesture or Send. At the audio limit stop and keep the recording locally (R-MC1DX). A later release of
  the original hold cannot send it.”
- R-3J7J9 (follows the settled decision). Planning baseline — “One that is recording again still sends itself at ten
  minutes (R-MC1DX).” Proposed wording — “At ten minutes of audio a continued recording also stays local for Send or
  Discard, with no further continuation (R-MC1DX).”
- R-MC1DX (follows the settled decision). Planning baseline — “At ten minutes of audio send automatically and tell the
  user.” Proposed wording — “At ten minutes of audio stop recording and keep it locally for Send or Discard (R-3J7J9),
  even in the background. Reaching the limit never initiates an upload or submission.”
- R-D30DP (follows the settled decision). Planning baseline — “from Send (or the automatic send's handoff) through
  upload” Proposed wording — “from Send through upload”
- R-27FD6 (follows the settled decision). Planning baseline — “The ten-minute automatic send counts from its handoff.”
  Proposed wording — “The ten-minute cap initiates no handoff. A later Send starts the usual checks.”

## Release note

No release note needed.
