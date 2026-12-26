# Use Tab to move from chat to answers

Execute the outcome under `first-letter-answers-permission-request.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked to
schedule execution of the decisions in #6855. This is the entire scope for this PR.

Wait for `recover-waiting.md` to land first.

## Settled outcome

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. With an empty editor and a fresh key after 400 ms, a visible matching answer
  wins over typing. A lasting grant depends on the offered choices. No live reproduction.
- Decision: On 2026-12-26, “Should typing in chat ever count as approving an agent’s request?” settled three items. The
  maintainer chose “Tab to answer — Keep typing in chat. Tab moves to the answers and enables their shortcuts. Keep
  Option or Alt plus a number from chat. Medium change.” Separate typing from answering in Antigravity (Farhelm) chat.
  Update R-YC4WY, R-N40W8, R-K1HWE.
- Completion criteria: A request must leave focus in the editor. Plain letters and numbers type there. Tab visibly moves
  focus to the answers, where a, y, n and numbered shortcuts work for offered choices. Keep the 400 ms guard and Option
  or Alt plus a number from chat. Escape returns to the draft without answering.

## Implementation and verification

Use the existing permission bar and chat focus handling. Show a visible keyboard target after Tab. Keep plain typing in
the editor, direct answer shortcuts in the bar and modified number shortcuts from chat. Test focus, expiry of the guard,
repeats, Escape, a draft, and the offered options. Leave Enter-specific changes to the next plan. Preserve slash-menu
completion while open. Give Tab to a waiting request when the menu is closed. Keep the other shortcuts and guard
independent of the later Enter fix.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/tab-to-answer` and invoke `agent-resumeable`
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
plan's own PR, never another plan's. Use bookmark `plan/tab-to-answer/01-outcome`. Restructure corrections into that PR,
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
`farhelm-plan-tab-to-answer-watchdog.json` in the parent of the executing checkout, outside the record. Sample every 60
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
upgrade compatibility, harness, provider, credentials or destructive action change except as scoped below. Use
direct-agents and keyboard-focus to distinguish text input from permission decisions.

### Must honor

- R-YC4WY — Distinguish a form's own choices and text from permission shortcuts. Leave form takeover changes to the
  overlap plan.
- R-Y35VV — Preserve slash-menu Tab completion, dictation priority, the approval-card interlock and held-key protection.
  Keep focused input ownership, IME and repeat protections, dictation precedence, slash-menu completion and the covered
  permission bar guard.
- R-9K1CK — Held or composing Enter cannot answer a new question.
- R-6V6DF — Retain the answer guard and later-click suppression for confirmations and direct-agent answers. Keep fresh
  input separate from repeat, double-click and answer guards.
- R-NJES0 — Preserve a label, hover help and an accessibility role for each control.
- R-6A50T — Use the current run, full queue replacements and authoritative pending requests. Settle sends only after the
  full record, by ID.
- R-2JEE1 — Keep agent questions and permission options in the agent surface.
- R-TS3VJ — Require presentation of the relevant frame before acting. Drawing alone is insufficient.
- R-2HHWP — Keep one-shot deadlines independent of window activity and motion.
- R-J71VR — Only the shared focus coordinator moves focus.
- R-8GH0R — Keep one drawn focus target at each step and respect the topmost focus trap and approval region.
- R-TJPYT — Do not let held repeats cross a focus handoff except for the specified navigation cases.
- R-XBPQ5 — Respect the top focus-taking layer and its limited exceptions.
- R-QA2VK — Keep visible keyboard focus while the latest press is a key.
- R-X7RG1 — Preserve Escape priority across capture, layers, dictation and active input, including a form’s composing
  field.
- R-HCKBW — Keep stops and answers bound to the displayed request, turn and attachment. Never retarget input. Honor
  current attachment and exact request or turn identity, with at most one answer. Keep viewer input checks and dispatch
  named actions once.
- R-KJ5VF — Equivalent controls share the operation and pending confirmation.
- R-BN9KY — Treat peer values as untrusted and keep secrets out of diagnostics.
- R-F20D9 — Preserve truthful turn outcomes and visible request details, counts and guard timing through redraws.
  Preserve cancellation reporting, visible request details, the 400 ms guard and activity line.
- R-WSGMQ — Waiting approval cards still block permission answers and form submission, while editing an active form
  remains possible.
- R-67S0N — Escape peer text and hidden characters in displays and accessible names. Preserve original text for editing
  and copying.
- R-2G0T3 — Answer only the current fixed action and offered choices, including after reconnect. Preserve the offered
  permission choices across reconnects.
- R-P2FZ3 — Retain stop and waiting status on the pinned activity line and the existing spinner rules.
- R-TVR0D — Escape host and agent text on the surface, including recovered text.
- R-6VHWT — A key consumed by dictation cannot answer or select.
- R-27FD6 — A permission request or waiting form still blocks automatic submission of a deliberately sent recording.
- R-17VXP — Keep repeat suppression scoped to the action or owner.
- R-R6TZG — Expose consent, warning and status text and unavailable or busy states to assistive technology.
- R-1AA63 — A request cannot take focus. Preserve the idle form exception.
- R-GF2M4 — A new permission request never interrupts another control.
- R-REG31 — Preserve the half-second Escape guard after the last layer closes or dictation is cancelled.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-N40W8 (follows the settled decision). Planning baseline — “For permission shortcuts and option navigation, an empty
  editor has neither text nor completed attachments. Alt plus a digit can still answer with either in the draft.”
  Proposed wording — “An arriving request leaves focus in chat. Plain letters and digits type there even with an empty
  draft. Tab moves focus visibly to the answers. There, fresh y, a, n and number keys choose offered answers. Alt or
  Option plus a digit still works from chat even with text or attachments. Escape from the answers returns to the draft
  without answering. Keep the 400 ms guard.”
- R-ATSYP (follows the settled decision). Planning baseline — “With none, Escape stops the agent, whatever the editor
  holds and also while a form waits, one action per fresh press (`Ctrl+C` and edge cases in detail).” Proposed wording —
  “Escape from focused permission answers returns to the draft without acting on the request, queue or turn (R-N40W8).
  Otherwise, with no prompt to take back, Escape stops the agent, whatever the editor holds and also while a form waits,
  one action per fresh press (`Ctrl+C` and edge cases in detail).”
- R-AMSNJ (follows the settled decision). Planning baseline — “A directly integrated agent's permission request answers
  to `y`, `a`, `n` and digits typed into its empty prompt editor (R-N40W8); those keys are the surface's own key
  listener's, which asks the editor whether an input method is composing first, never keymap bindings.” Proposed wording
  — “A directly integrated agent's permission shortcuts on plain letters and digits apply only with focus on the answers
  (R-N40W8). In the prompt editor those keys type, even when it is empty. The surface listener checks composition
  first.”
- R-K1HWE (follows the settled decision). Planning baseline — “read answer keys in root `capture_key_down` and editor
  arrow/Enter hooks” Proposed wording — “take plain answer letters and digits only with focus in the answers. Keep
  Option or Alt plus a number from chat. Apply all answer guards”
- R-7Q1B1 (follows the settled decision). Planning baseline — “With the menu closed it goes to the named scroll stop for
  the escaped copy of the draft” Proposed wording — “With the menu closed Tab first reaches a waiting permission bar,
  including on Mac. Otherwise it goes to the named scroll stop for the escaped copy of the draft”
- R-DBDAA (follows the settled decision). Planning baseline — “a fresh press of Escape puts an open form away” Proposed
  wording — “a fresh Escape in the permission answers returns focus without answering or stopping. Else Escape puts an
  open form away”

## Release note

No release note needed.
