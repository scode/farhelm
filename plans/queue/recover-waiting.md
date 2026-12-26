# Recover waiting messages after a host reboot

Execute the outcome under `reboot-drops-queued-prompts-silently.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked to
schedule execution of the decisions in #6855. This is the entire scope for this PR.

## Settled outcome

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. The waiting list lives in host memory. After reboot the old run can be
  missing and the card reports only the reboot. The typed-messages plan leaves this case open. No live reproduction.
- Decision: On 2026-12-26, “Should unfinished messages survive closing Farhelm or rebooting the host?” settled 4 items.
  The maintainer chose “Keep it until you quit — Let you copy drafts and failed messages, mark uncertain delivery, and
  warn before replacing a session or quitting with unfinished work. A crash can still lose text. Medium to large
  change.” Keep the last known waiting messages available across a host reboot while the app stays open. Update R-ATSYP,
  R-F20D9.
- Completion criteria: Show the count and copyable text of messages the app last saw waiting. Mark delivery unknown when
  the host can no longer say what happened. Keep this in memory only. No new persistent storage or automatic resend.

## Implementation and verification

Retain the last observed waiting messages in desktop memory keyed to their session and run. On a confirmed host reboot
show their count and copyable text with uncertain delivery. Test reconnect without reboot, reboot, switching sessions
and no automatic resend. Keep the last observed queue separate from the existing outbox. Replace it even on an observed
empty queue and deduplicate against returned messages.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/recover-waiting` and invoke `agent-resumeable`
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
plan's own PR, never another plan's. Use bookmark `plan/recover-waiting/01-outcome`. Restructure corrections into that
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
`farhelm-plan-recover-waiting-watchdog.json` in the parent of the executing checkout, outside the record. Sample every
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
upgrade compatibility, harness, provider, credentials or destructive action change except as scoped below. Check
direct-agents and session-view. Recover from a host reboot in desktop memory only, within the existing UI lifetime.

### Must honor

- R-07RYQ — Escape host and agent text outside raw terminals, including accessible names.
- R-A70GF — Keep existing ID-based settlement, history and no-replay rules. Separate desktop recovery copies from
  host-backed Up entries. Preserve outbox settlement by ID. Never automatically resend. Never resend. Keep the outbox's
  evidence and local recovery copies distinct. Keep ID-based settlement and outbox release separate from read-only
  recovery. Never automatically resend or imply Up is available after exit.
- R-ZW3YM — Keep recovery actions conditional on eligibility. Copy must work without Resume or an editor.
- R-KD04V — Use desktop memory only in the current UI session. Preserve reset behavior and never replay lost edits.
- R-V21EK — Use direction-isolated host sentences for wrapping card text and direct-agent text.
- R-N9C6S — Combine host values with the app's own words only through HostSentence.
- R-NJES0 — Give every control a label, hover help and accessibility role, even when unavailable.
- R-KB6F9 — Count every clipboard write so a pending file copy cannot overwrite a later copy. Count every actual
  clipboard write so a pending older copy cannot overwrite it. Count copy operations so a pending file copy cannot
  replace recovered text. Count clipboard writes. Account for every Copy so earlier pending file copies stand down.
- R-3K9DF — Keep raw input distinct from escaped display text, including the returned slash word exception.
- R-3FK26 — Clipboard writes remain best effort with silent system failures. Keep system clipboard failures silent and
  best effort.
- R-B403W — Keep prompt delivery uncertainty separate from command reply loss. Add no launch retry keys or lost-reply
  reconciliation. Message recovery adds no lost-command-reply reconciliation or automatic retry.
- R-H800G — Keep user drafts and recovery text outside the shared helm store and avoid copying live shared state into
  views.
- R-PFA82 — Retire UI-session work and reject stale callbacks on UI reset. Keep transient async owners and callbacks
  scoped to their UI session.
- R-J76YW — Only a UI session reset clears transient drafts, dialogs and menus at the reset boundary. A host reconnect
  or reboot alone does not reset the UI session.
- R-C8037 — Identify sessions by host entry and bare ID together, never by bare ID across hosts.
- R-QEZRK — Use existing prompt IDs when available. The supervisor assigns a launch prompt's ID. Never resend
  automatically.
- R-6A50T — Use the current run, full queue replacements and authoritative pending requests. Settle sends only after the
  full record, by ID. Settle by run and prompt identity from the complete record. Unknown runs never match.
- R-7KWMV — Keep the shared encoded bounds on prompts, queues, undelivered messages, questions and answers.
- R-ACCKR — Use prompt identity and authoritative delivery evidence when available. A local copy cannot prove delivery
  or authorize a resend. Preserve existing host records, identifiers, delivery evidence and limits. A desktop recovery
  copy makes no new host persistence promise. Honor prompt IDs, queue changes, retractions, delivery evidence and
  existing loss records. Use the host's queue and delivery evidence as authoritative. Use existing host prompt IDs,
  queue and delivery evidence including launch messages, without changing host retention.
- R-RATX7 — Interrupted means tracking was lost across reboot. It proves no particular delivery outcome.
- R-2DFP2 — Keep the interrupted card and existing recovery actions, including Replace with exceptions.
- R-TK73X — Keep Restart's existing scrollback or direct transcript and undelivered-message handling. Keep Restart's
  existing supervisor transcript, warnings and undelivered-message handling.
- R-B37QE — Keep recovery separate for identical bare IDs on different hosts.
- R-0GZCQ — Explain how to recover at the point of failure. Never dismiss a failed action as if it succeeded.
- R-BN9KY — Treat peer values as untrusted and keep secrets out of diagnostics.
- R-67S0N — Escape peer text and hidden characters in displays and accessible names. Preserve original text for editing
  and copying.
- R-650Q4 — Distinguish non-delivery from uncertain handoff without replay on a guess.
- R-CZFGC — Keep recovery separate from the discarded parked surface. Copyable recovery must outlive stale views without
  retaining a live surface behind the recovery card. Recovery must outlive a discarded view. Preserve parking,
  hidden-tab and inert-surface rules.
- R-48NJ4 — Require a complete catch-up before trusting current state. Wait for complete records when judging delivery
  on reattach.
- R-S4T8H — Offer recovery on the card without attaching a missing surface or disabling listed shell tabs.
- R-2ASCV — Keep the interruption explanation beside any message recovery.
- R-TVR0D — Escape host and agent text on the surface, including recovered text.
- R-R6TZG — Expose consent, warning and status text and unavailable or busy states to assistive technology.
- R-4YZ96 — Keep Copy responsive.
- R-W4PPP — Keep new scrollable areas reachable and scrollable by keyboard, including both axes for an oversized final
  screen.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-A70GF (follows the settled decision). Planning baseline — “A saved notice for that ID lets the app drop its copy
  unless it asked for the prompt back or needs to supply missing text (below).” Proposed wording — “A saved notice for
  that ID lets the app drop its outbox copy unless it asked for the prompt back or needs to supply missing text (below).
  Keep the last observed waiting messages separately in desktop memory for recovery after a host reboot (R-F20D9).”
- R-F20D9 (follows the settled decision). Planning baseline — “The prompt strip counts the queued ones.” Proposed
  wording — “The prompt strip counts the queued ones. If a host reboot leaves their fate unknown, show the count and
  copyable text of the messages last seen waiting for that session and run, marked delivery unknown. Never resend them
  automatically.”
- R-ATSYP (follows the settled decision). Planning baseline — “A reboot can leave a message unnamed (R-8D35C).” Proposed
  wording — “A reboot can leave the host unable to name a message (R-8D35C). While the current UI session lasts
  (R-KD04V), keep the last queue it saw for that session and run in memory. Show its count and copyable text after a
  host reboot, marking delivery unknown wherever the host cannot settle it. Never resend from this copy.”

## Release note

No release note needed.
