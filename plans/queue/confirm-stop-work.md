# Ask before stopping busy agents or live shells

Execute the outcome under `stop-ends-working-agent-without-question.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked to
schedule execution of the decisions in #6855. This is the entire scope for this PR.

Wait for `confirm-interrupted.md` to land first.

## Settled outcome

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. Stop checks extra tabs but can kill busy work without
  asking. Stop and suspend also has exceptions for running sessions. The help already mentions processes. No live
  reproduction during triage.
- Decision: On 2026-12-26, “When should Farhelm ask before stopping, deleting or starting over?” settled 5 items. The
  maintainer chose “Ask about work at risk — Explain conversation loss in Replace with. Ask once for any batch
  replacements, interrupted deletions, or stopping busy agents and live shells, including Stop and suspend. Medium
  change.” Ask before stopping busy agents or live shells. Update R-94YRK, R-N0VYH, R-ZHVGQ, R-0CP42, R-BTHWQ.
- Completion criteria: Include Stop and Stop and suspend, even without extra tabs. Explain running work can end. Ask
  once per batch and respect Skip session confirmations. Keep existing protections.

On 2026-12-26 the maintainer chose “Check again on the host” in response to “What if the agent starts working after you
click Stop?” The confirmed passages below specify the choice.

## Implementation and verification

Extend Stop and Stop and suspend questions to busy agents and live shells. Reuse the existing work status and batch
target list. Check tabless, idle, busy, live shell, mixed batch and Skip cases. Check busy status at the host before
acting, including a session that changed from idle. Refuse an unconfirmed newly busy stop without automatically
reopening the prompt. Retain independent activity and mixed-selection warnings. Check both ends of the Stop request,
version the protocol if required and verify stale state in a batch. Main now requires confirmation for permanently lost
status, too (#6839). Keep that independent exception in summary, detail, help and tests, including mixed batches. The
approved draft wording addresses draft loss only. Preserve the permanent-status clause alongside it wherever they
overlap.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/confirm-stop-work` and invoke `agent-resumeable`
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
plan's own PR, never another plan's. Use bookmark `plan/confirm-stop-work/01-outcome`. Restructure corrections into that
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
`farhelm-plan-confirm-stop-work-watchdog.json` in the parent of the executing checkout, outside the record. Sample every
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
destructive-consent and sessions-lifecycle and environments-sandbox-sessions. Preserve independent guards with Skip
enabled. R-3BX7G applies to the Stop guard. Check the supervisor sweep and protocol contracts and version the request
where necessary.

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
- R-HXPNJ — Keep activity, uncertainty and mixed-selection checks mandatory with Skip on. Never bypass host, Trash,
  import or independent activity and mixed-selection protections with session Skip.
- R-X4PSX — Plain bulk Stop never suspends, still excludes billed and unresolved hosts and retains the per-target tab
  guard. Keep bulk Stop distinct from suspension and exclude billed session environments and unresolved ownership.
- R-JNWNQ — Session-owned sandbox controls keep Stop and suspend and disclose what else freezes.
- R-D683N — Keep both container Stop choices and suspend only after clean Stops. Keep plain container Stop separate from
  pausing after all selected Stops finish cleanly.
- R-MSEN9 — Authorize only the targets and consequences shown. Preserve the specified exceptions and checks even with
  Skip enabled.
- R-9BG71 — Preserve the independent supervisor checks for open tabs, ended agents and the same failed run, including
  skipped and batch prompts.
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
- R-2TZ5M — Live checks may refuse the shown action but cannot silently retarget it.
- R-6E7NY — While focus is in an inline dialog question, Escape cancels the question first.
- R-930QX — Preserve keyboard visibility checks for inline answers and the session-row exception.
- R-GYPW2 — Keep fallible answers frozen while pending and show refusals in the question except for defined exceptions.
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
  changes. Preserve independent snapshot, run and tab guards through Skip and renewed bulk answers. Keep independent
  liveness and tab guards and the displayed failed run. Preserve snapshot guards, failed-run fencing and bulk re-arming.
  Preserve the independent tab, ended-agent and failed-run checks. Preserve independent no-tabs, ended and failed-run
  guards even on skipped questions.
- R-399SH — Keep the existing displayed Stop and Delete guards, including the distinct non-ended direct Error run check.
  Preserve failed-run, ended and independent tab guard mappings.
- R-12H9H — Read raw supervisor status for lifecycle decisions even when a blocked mark shows waiting. Use raw
  supervisor status for work at risk, including blocked agents still working. Use raw activity for lifecycle checks,
  independent of the blocked mark. Use raw lifecycle status for guards. Use raw work status for lifecycle guards even
  when blocked is drawn as waiting. Use raw agent activity for lifecycle questions even under a blocked mark.
- R-M9ES0 — Withhold plain Stop on unresolved hosts. Recheck the captured host before dispatch. Recheck plain Stop by
  captured host before dispatch. Never turn it into consent to suspend. Recheck plain Stop targets without converting
  Stop into Suspend. Keep host checks on plain Stop. Recheck plain Stop targets at dispatch without converting to
  suspension. Recheck the host at dispatch and explain refusal. Recheck the target host before dispatch without
  converting Stop into consent to suspend.
- R-RTG00 — Keep grouped Stop and suspend as one unordered command per host with per-session guards.
- R-VFSWX — Preserve distinct Stop, suspension, recovery and timeout outcomes. Keep grouped results, withheld suspension
  and post-Stop recovery distinct.
- R-J71VR — Use the focus coordinator for focus moves. Move focus through the shared coordinator.
- R-8GH0R — Keep one drawn focus target at every test step, respecting layer boundaries.
- R-51X61 — Do not let late results open, focus or select over a user who moved on.
- R-DZJJT — Bind pending consent to the same entry and session through waits.
- R-2AHS7 — Retain the supervisor's working-status recheck for Restart. Retain the supervisor working-status check for
  Restart.
- R-3N5WK — Use underlying status for lifecycle guards even when the app displays a blocked mark.
- R-ZHVGQ — Reuse working status without changing when Restart asks. Use Restart’s working-status definition without
  changing its own confirmation policy.
- R-JGQCF — Preserve the existing Stop checks for tabs, confirmed exit and the same failed run. Keep supervisor Stop
  guards even when confirmation is skipped. Preserve independent Stop guards.
- R-RY01J — Only displayed marks supply bulk targets.
- R-7VQSH — Never cancel or widen accepted work.
- R-KS7NC — Preserve all-or-none eligibility and activity rechecks for marked environments.
- R-0X06T — Keep lifecycle effects on group membership unchanged.
- R-6P0SX — Pending decisions retain the full session IDs shown.
- R-48XTJ — Use the existing exhaustive decision sites for harness and provider differences. Use the existing exhaustive
  decision homes for harness or provider differences. Keep harness and provider decisions exhaustive in their designated
  homes. Keep harness and provider decisions in exhaustive dispatch. Use exhaustive harness and provider decision homes
  for any distinctions.
- R-KJ5VF — Equivalent controls for the same action and target share behavior and pending confirmation.
- R-0GZCQ — Explain how to recover at the point of failure. Never dismiss a failed action as if it succeeded.
- R-S6GA7 — Accepted mutations outlive the client.
- R-XBPQ5 — Keep focus inside the active trapping layer with the existing approval-card exception.
- R-BHA03 — Render peer-supplied targets with escaped, direction-isolated text in questions and accessible names.
- R-BNK7N — Keep the warning that pausing frees CPU but retains memory.
- R-2ZREY — Keep existing refusals when target changes.
- R-0QQ0X — Preserve separate host activity checks. The selected fresh Running exemption there never waives the new Stop
  question.
- R-B2QVC — Keep explicit Stop guards and pin non-ended direct Errors. Pass explicit Stop guard flags. Keep the three
  route defaults and existing guard validation.
- R-G5ZC9 — Only suspend once every selected Stop finishes cleanly.
- R-TRNS6 — Escape host values in visible and accessible dialog titles through a host sentence.
- R-NJES0 — Keep controls labelled, helped and roled, including unavailable actions.
- R-3VXG8 — Honor existing Skip limits and displayed-state guards.
- R-S63QS — Keep unreachable-host Stop controls disabled with a reason.
- R-SBZ3E — Consent refusal must spare the live agent and tabs. Require a new attempt and report partial replacement.
- R-7KJS4 — Retain the specific late-tab allowance only when open tabs were shown.
- R-B6ZV0 — Stop still ends the main program and its processes before tabs, retaining the session and main terminal
  view.
- R-T55JR — Name what stops without requiring process tracking. Tab Close covers the shell and everything it started.
- R-CR7XB — Follow the current Skip preference only within its allowed triggers.
- R-MVW5B — Keep per-target consequences, host grouping where applicable, and fixed warnings in bulk Stop and Delete.
- R-5Y41Z — Keep Stop and suspend as the sole session-owned sandbox UI Stop. Preserve agent Stop.
- R-BHMV9 — Gate any new load-bearing supervisor guard on a compatible protocol version.
- R-FSJA7 — Keep both Tab directions inside modal dialogs, including reachable scroll regions.
- R-DK175 — Restore prior focus on dismissal subject to the stated exceptions.
- R-YNKQ8 — Preserve action-specific initial focus and Cancel exceptions.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-9BG71 (wording confirmed by the maintainer on 2026-12-26). Planning baseline — “a Restart whose prompt did not say
  it stops a running agent is refused if the agent is working.” Proposed wording — “a Restart without consent to stop a
  working agent is refused if the agent is working. A desktop Stop, including Stop and suspend, without that consent is
  also refused if the agent is working. Skip session confirmations permits stopping a working agent subject to the other
  guards.”
- R-JGQCF (wording confirmed by the maintainer on 2026-12-26). Planning baseline — “verified no-tabs, authoritative exit
  for ended-agent including direct Error with `agent_ended`, or same failed run for non-ended direct Error” Proposed
  wording — “verified no-tabs, authoritative exit for ended-agent including direct Error with `agent_ended`, same failed
  run for non-ended direct Error, and the independent check for a working agent when requested”
- R-94YRK (follows the settled decision). Planning baseline — “With tabs open, Stop asks "Stop the agent and close N
  terminal tabs?" (or names the remaining tabs if the program exited), unless session confirmations are skipped.”
  Proposed wording — “Unless session confirmations are skipped, Stop and Stop and suspend ask before stopping a working
  agent or a live shell, even without tabs, and before closing tabs. Explain that running work can end and count the
  tabs. If the program exited name the remaining tabs. One question covers a batch.”
- R-N0VYH (follows the settled decision). Planning baseline — “A confirmed Idle session alone needs no question. Open
  terminal tabs on a Stop target still prompt unless the user skips confirmations (R-HXPNJ).” Proposed wording — “A
  confirmed Idle session alone needs no activity question. Independently ask once about Stop targets with a working
  agent, live shell or open terminal tabs unless session confirmations are skipped (R-94YRK). Combine this with any
  required activity or mixed-selection warning.”
- R-CR7XB (follows the settled decision). Planning baseline — “For single and bulk Stop and suspend the switch skips
  only the open-tabs trigger.” Proposed wording — “For single and bulk Stop and suspend the switch skips only the Stop
  triggers for open tabs, a working agent or a live shell.”
- R-0CP42 (follows the settled decision). Planning baseline — “Its help names Stop, Delete, Replace, Restart and tab
  Close and notes the exclusions” Proposed wording — “Its help names Stop, Delete, Replace, Restart and tab Close. It
  explains that skipping Stop questions about work, live shells and tabs includes Stop and suspend but leaves the
  activity and mixed-selection warnings in place. It notes the exclusions”
- R-BTHWQ (follows the settled decision). Planning baseline — “Suspend and Stop and suspend ask once for skips,
  activity, uncertainty or unskipped tab warnings.” Proposed wording — “Suspend and Stop and suspend ask once for skips,
  activity or uncertainty. Include in that question, or ask once on their own, unskipped Stop warnings about working
  agents, live shells and tabs.”
- R-BTHWQ (follows the settled decision). Planning baseline — “Ask once only for skipped marks, active or uncertain
  hosts, or tabs Stop would close with the switch off.” Proposed wording — “Ask once only for skipped marks, active or
  uncertain hosts, or a working agent, a live shell or tabs Stop would end with the switch off.”
- R-4MQ7F (follows the settled decision). Planning baseline — “It affects Restart, Suspend, Delete and Replace prompts
  (R-4ANQM, R-0AT2H, R-CR7XB)” Proposed wording — “It affects Stop (including Stop and suspend), Restart, Suspend,
  Delete and Replace prompts (R-94YRK, R-9BG71, R-4ANQM, R-0AT2H, R-CR7XB)”
- R-4MQ7F (follows the settled decision). Planning baseline — “whether Restart, Suspend, Delete or Replace asks”
  Proposed wording — “whether Stop (including Stop and suspend), Restart, Suspend, Delete or Replace asks”

## Release note

No release note needed.
