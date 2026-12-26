# Keep the last screen after an agent crashes

Execute the outcome under `resize-cuts-ended-agents-screen.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked to schedule
execution of the decisions in #6855. This is the entire scope for this PR.

Wait for `resize-history.md` to land first.

## Settled outcome

- Outcome: `fix spec+code`
- Assessment: Confirmed in code. If an agent dies with its full-screen interface still displayed, shrinking its terminal
  can permanently remove columns or rows. The agent can no longer redraw them. Frequency is unknown. No live
  reproduction.
- Decision: On 2026-12-26, “What should Farhelm keep when you resize a terminal?” settled two items. The maintainer
  chose “Fix both resize problems — Limit stored content by size and preserve the final screen after a crash. Indicate
  when new output exceeds the budget. Larger change.” Preserve an ended agent’s final display across size changes.
  Clarify R-0BN45 and R-7BF1B while retaining the Restart exception in R-YHMHC.
- Completion criteria: Keep the full final screen at its original dimensions. Allow scrolling to see the entire display
  in smaller windows, including after increasing the font size or reopening the session. Widening again must reveal the
  original content. Leave Restart unchanged.

## Implementation and verification

Keep the ended full-screen display at its original dimensions and scroll it in a smaller viewport. Test shrinking,
growing, reattaching, and ordinary live redraw and normal exit. Leave Restart unchanged. Keep original dimensions at the
supervisor and pan the view. Preserve access to primary scrollback across reattach.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/preserve-final-screen` and invoke `agent-resumeable`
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
plan's own PR, never another plan's. Use bookmark `plan/preserve-final-screen/01-outcome`. Restructure corrections into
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
`farhelm-plan-preserve-final-screen-watchdog.json` in the parent of the executing checkout, outside the record. Sample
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
R-3BX7G, R-6D400, R-ZM4W8 and R-QMPWJ against protocol and grid contracts, running-sessions, terminal-host, emulator,
hosts and durability-and-upgrades before choosing the representation. Verify existing signals, formats and restore
bounds. Retain old readers, fixtures and recovery exceptions. Version new encodings and update protocol versions and
fixtures where necessary. Restart seeding stays unchanged.

### Must honor

- R-ESYF1 — Invalidate painted click coordinates on viewport and grid changes.
- R-VW7J4 — After exit keep wheel, clicks and drags local even if mouse reporting was enabled. After exit, keep mouse
  scrolling, clicking and dragging local.
- R-N9F0B — Keep each terminal's supervisor emulator as its sole output interpreter.
- R-66XZH — Preserve every shipped terminal host protocol and its permanent journal and resize semantics.
- R-57NB0 — Keep all shipped tag and snapshot encodings readable with golden fixtures. Keep every shipped snapshot and
  tag readable, including golden fixtures. Preserve client tags, snapshot compatibility and golden fixtures.
- R-N3SAM — Use a new version for any new snapshot format. Never change a shipped format. New snapshot formats need a
  new version beside permanent old readers.
- R-HJRFR — Add golden fixtures per version without regenerating old ones.
- R-5JYNS — Rebuild on supervisor restart from the last accepted snapshot and journal tail.
- R-4QTDA — Bound memory and work on restore and return typed errors on corruption. Bound work and memory on untrusted
  snapshots.
- R-GW0RR — Enforce restore cell limits before allocation and mark excess history trimmed.
- R-AHE63 — Keep snapshots within 16 MiB, dropping oldest titles before history and screens only as the last resort. Fit
  the existing 16 MiB snapshot limit, dropping the minimum in the prescribed order.
- R-H5R7V — Keep the snapshot-trim indicator until history clears or turns over. Distinguish real output eviction from
  resize.
- R-N0G1M — Restart seeds history above a blank default-mode screen. Seed Restart from history over a blank screen with
  default modes.
- R-B1E1E — Keep the 12,000 × 200 memory benchmark within 80 MiB ordinary and about 190 MiB hostile, counting retained
  and reflowed state.
- R-Q0KMA — Keep the 64 MiB cell-extras limit through reflow.
- R-K1786 — Flush synchronized updates before resize and at exit, replay end, gaps and the deadline.
- R-D8EV6 — Keep grid format evolution separate from the permanent host protocol.
- R-BHMV9 — Bump the helm–supervisor version for incompatible grid changes or relied-on new behavior, even if
  syntactically additive. Bump protocol for incompatible grid changes including relied-on semantics.
- R-29ZYE — Check binary grid lengths, counts and ordering before allocating or slicing. Keep checked grid bounds before
  allocation.
- R-DRV2Q — Keep 32 KiB target packing and 1 MiB hard message bound.
- R-ZNM9G — Preserve wide-wrap padding flags and exclude only padding from selection, copy and links.
- R-HVC9C — Refresh links affected by any changed row, including history and ranges above the viewport.
- R-1A6GH — Retain row and text limits for reflowed links. Never truncate an address into a smaller clickable link.
- R-3TAKK — Preserve snapshot round-trip property coverage and the emulator's screen and mode tests.
- R-TK73X — Keep Restart's existing scrollback or direct transcript and undelivered-message handling. Carry only the
  permitted scrollback across Restart, trimming oldest first under the new terminal limits.
- R-YHMHC — Restart loses the old visible frame and never paints it into the new terminal. Never paint the previous
  frame into a restarted terminal.
- R-DQE5Y — Keep history and notices reachable after exit, with scrollback inaccessible during live full-screen use.
  Preserve access to history, selection and loss notice after exit and show exit below the last row.
- R-P686G — Count actual geometry changes and emulator replacements under the lock for history resend. Count real
  emulator size changes and replacements under the same lock. Count emulator replacements and actual size-changing
  resizes under the lock for history retransmission. Account for replacements and size-changing resizes under the
  emulator lock.
- R-VFYDK — Preserve the independent 16 MiB checkpoint limit and explicit oversized recovery exceptions. Retain the
  separate oversized-checkpoint recovery exception and reporting.
- R-MJMRJ — Keep the exceptional recovery-journal loss distinct from eviction on a live resize.
- R-JS9B1 — Maintain same-protocol interoperability. Check any changed grid semantics for a required version bump.
- R-SMVSX — Determine the final screen after draining output and processing the exit record. Base the final screen on
  the processed exit record after drained output.
- R-3K83N — Show the actual ended emulator without capturing a frame for later painting.
- R-MHG07 — Keep the final screen attached after exit. Report exit over the final screen and keep the attachment open.
- R-BN9KY — Treat peer values as untrusted and keep secrets out of diagnostics.
- R-Y8JWQ — If the grid contract needs a new wire shape, version it.
- R-WZMRH — Keep the terminal model on the uncached attachment. Keep terminal grid state in the uncached attachment
  view.
- R-KG94Z — Text size continues to apply immediately across all terminals.
- R-1RGP7 — Respect grid message and pause/resume constraints.
- R-906SP — Retain version 1 compatibility across every shipped client and host, including the 16 MiB snapshot cap. Keep
  compatibility with previously shipped running terminal hosts and the permanent journal behavior. Keep working with
  every shipped terminal host, including version 1 journal and frame bounds.
- R-F9ZKP — Grid changes version separately from the terminal host.
- R-WNZFC — Preserve whole-point terminal sizes from 9 to 28 pt.
- R-A2BX8 — Preserve what existing sessions hand back, with only the approved refusal in R-6W088.
- R-RSRBF — Replay retained terminal contents on reattach without changing direct-agent transcripts.
- R-M37BD — Keep ordered attach and catch-up. A frozen final screen uses its own dimensions.
- R-ARNEJ — Send retained history after shape changes without skipping lines. Resend retained history on shape change or
  lost owed lines. Preserve numbering and selection.
- R-Z2KD2 — Report the program's actual geometry and modes separately from viewport size.
- R-62WE3 — Keep shipped versions additive only where peers safely tolerate the addition.
- R-8W4RD — Never paint the old screen into another terminal.
- R-6F2BJ — Send screen first and the entire retained history oldest first on attach.
- R-CAP7W — Preserve live terminal fidelity and ordinary resize behavior.
- R-W4PPP — Keep new scrollable areas reachable and scrollable by keyboard, including both axes for an oversized final
  screen.
- R-D1QPV — Use the last drawn grid at the press point for printed links.
- R-7RPY1 — Admit only hyperlinks with a fully visible, presented, uncovered disclosure at the press.
- R-D132T — Keep ordinary drag-copy behavior for accepted gestures.
- R-Y6G4A — Dragging across a link never opens or downloads it.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-1G35Z (follows the settled decision). Planning baseline — “every open terminal changes together, within a fixed
  range, and is resized.” Proposed wording — “every open terminal changes text size together within a fixed range.
  Resize each terminal except that an ended program's retained full-screen frame keeps its dimensions and its viewport
  changes instead (R-7BF1B).”
- R-7BF1B (follows the settled decision). Planning baseline — “A stopped or exited session's terminal stays viewable
  while its host is up, showing what the terminal itself holds (a full-screen program's last frame only if it did not
  leave the full-screen display).” Proposed wording — “A stopped or exited session's terminal stays viewable while its
  host is up. If the program left its full-screen display showing, keep that frame at its original dimensions across
  resizes, text-size changes and reattaches. Scroll to any row or column outside the viewport. Restart still loses the
  last frame (R-YHMHC).”
- R-M37BD (follows the settled decision). Planning baseline — “then up to a second for the viewer's size” Proposed
  wording — “then up to a second for the viewer's size unless the terminal keeps an ended program's full-screen
  dimensions (R-7BF1B)”
- R-0BN45 (follows the settled decision). Planning baseline — “The attached client owns input and terminal dimensions:
  the PTY resizes to it, and the last size sticks when nothing is attached.” Proposed wording — “The attached client
  owns input and live terminal dimensions. The PTY resizes to it and the last size sticks when detached. If an ended
  program left its full-screen display showing, keep that frame at its original dimensions across resize, text-size
  changes and reattachment (R-7BF1B). A smaller view scrolls to every part of it. Restart still loses that frame
  (R-YHMHC).”

## Release note

No release note needed.
