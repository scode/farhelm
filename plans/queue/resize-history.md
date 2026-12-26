# Keep terminal history when resizing

Execute the outcome under `narrowing-window-deletes-old-history.md` in `TRIAGE_OUTCOMES.md`. The maintainer asked to
schedule execution of the decisions in #6855. This is the entire scope for this PR.

## Settled outcome

- Outcome: `fix spec+code`
- Assessment: Confirmed in code. Wrapping the same text into more rows can exceed the 12,000-row terminal history limit.
  Older output then disappears permanently even without new output. Hidden tabs can also be affected. No live
  reproduction.
- Decision: On 2026-12-26, “What should Farhelm keep when you resize a terminal?” settled two items. The maintainer
  chose “Fix both resize problems — Limit stored content by size and preserve the final screen after a crash. Indicate
  when new output exceeds the budget. Larger change.” Limit the size of stored content independently of how many display
  rows it takes. Update R-KXZG3 and R-1Q9ZE.
- Completion criteria: Narrowing, widening or changing font size alone must not evict history, including in hidden tabs.
  Bound stored content by size. Indicate when new output displaces older content. Keep Restart behavior unchanged.

On 2026-12-26 the maintainer chose “Allow fewer long lines” in response to “May very long lines push older output out
before 10,000 lines?” The confirmed passages below specify the choice.

## Implementation and verification

Decouple retained terminal content from wrapped row count. Use the emulator’s existing reflow and budget mechanisms
where possible. Check repeated width and font changes, hidden terminals, styled text, blank lines and real eviction by
new output. Indicate eviction. Keep memory bounded without changing Restart policy. Budget logical content including
blank lines, excluding wrap padding. Test 10,000 ordinary 200-column lines, longer lines, rewrap beyond existing row
limits and reattachment. Verify grid, emulator, viewer and replay together. Retain bounded checkpoint exceptions and
compatibility with older saved history. No eviction on resize alone.

## Working agreement

First verify the nearest Git worktree (including a .git file) or jj workspace containing the session directory belongs
to scode/farhelm. Never fall back to an enclosing checkout. On mismatch stop without writing anything, including the
log, and report the need to start inside Farhelm through the executor's startup procedure. All repository paths are
relative to the root of the checkout the executing session runs in.

After claiming, resolve the log with `cargo xtask records path plan/resize-history` and invoke `agent-resumeable`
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
plan's own PR, never another plan's. Use bookmark `plan/resize-history/01-outcome`. Restructure corrections into that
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
`farhelm-plan-resize-history-watchdog.json` in the parent of the executing checkout, outside the record. Sample every 60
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
R-3BX7G, R-6D400, R-ZM4W8 and R-QMPWJ against protocol and grid contracts, running-sessions, terminal-host, emulator,
hosts and durability-and-upgrades before choosing the representation. Verify existing signals, formats and restore
bounds. Retain old readers, fixtures and recovery exceptions. Version new encodings and update protocol versions and
fixtures where necessary. Restart seeding stays unchanged.

### Must honor

- R-ESYF1 — Invalidate painted click coordinates on viewport and grid changes.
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
  resize. Keep the checkpoint-trim mark across restores until clearing or turnover.
- R-N0G1M — Restart seeds history above a blank default-mode screen. Seed Restart from history over a blank screen with
  default modes.
- R-B1E1E — Keep the 12,000 × 200 memory benchmark within 80 MiB ordinary and about 190 MiB hostile, counting retained
  and reflowed state. Check the ordinary 80 MiB and hostile roughly 190 MiB budgets at the 12,000 by 200 reference
  workload.
- R-Q0KMA — Keep the 64 MiB cell-extras limit through reflow. Maintain the 64 MiB cap on cell extras.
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
- R-MJMRJ — Keep the exceptional recovery-journal loss distinct from eviction on a live resize. Keep the rare
  resize-journal recovery gap separate from live eviction.
- R-JS9B1 — Maintain same-protocol interoperability. Check any changed grid semantics for a required version bump.
- R-W79B6 — Surface possible history loss from replacing the line floor or shrinking old retained history before
  proceeding.
- R-4RN86 — Send all owed lines or reset to all retained history if the viewer fell behind. A slow viewer may skip
  screens but gets all owed retained history.
- R-N4AZ5 — Viewer lag and flow control never cause additional output loss. Never let flow control silently lose output
  or cause gaps beyond the specified journal exception.
- R-ARNEJ — Send retained history without skipping. Signal resets. Send retained history after shape changes without
  skipping lines. Resend retained history on shape change or lost owed lines. Preserve numbering and selection.
- R-7MX1P — Keep the 250 ms settling interval and 2 s limit for resets. Preserve resize coalescing on history resends.
  Preserve the 250 ms settle and 2 s forced reset policy.
- R-N3K87 — Resend the entire retained history on reset.
- R-8P5PE — Yield to live screen updates while sending history.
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
- R-Z2KD2 — Report the program's actual geometry and modes separately from viewport size.
- R-R6TZG — Expose consent, warning and status text and unavailable or busy states to assistive technology.
- R-62WE3 — Keep shipped versions additive only where peers safely tolerate the addition.
- R-8W4RD — Never paint the old screen into another terminal.
- R-6F2BJ — Send screen first and the entire retained history oldest first on attach.
- R-CAP7W — Preserve live terminal fidelity and ordinary resize behavior.
- R-W4PPP — Keep new scrollable areas reachable and scrollable by keyboard, including both axes for an oversized final
  screen.
- R-1G35Z — Text size changes apply to every open tab including hidden ones.

### Must change

Apply each edit in the same PR as the work that requires it. These passages identify the affected text at planning time.
Preserve adjacent guarantees and any changes already landed by prerequisites. Align summary, detail, references, tests
and required history entries.

- R-KXZG3 (wording confirmed by the maintainer on 2026-12-26). Planning baseline — “A host-side PTY terminal retains,
  and replay covers, at least the current screen plus 10,000 lines of scrollback.” Proposed wording — “A host-side PTY
  terminal retains and replays its screen and a size-bounded history with room for at least 10,000 ordinary 200-column
  lines. Larger lines can leave room for fewer. Resizing or changing text size alone never evicts history, even in
  hidden tabs. Indicate when new output displaces older content. Shell tabs keep the same guarantee. Direct-agent
  transcripts retain their own bound (R-VVYHG).”
- R-1S5V7 (wording confirmed by the maintainer on 2026-12-26). Planning baseline — “The floor is R-KXZG3's: the current
  screen plus 10,000 lines.” Proposed wording — “The replay floor is the current screen and the history within R-KXZG3's
  content budget. The number of lines that fit varies with their contents.”
- R-1Q9ZE (follows the settled decision). Planning baseline — “When scrollback changes in a way an append can't show,
  the viewer gets the whole scrollback again once the change settles, not at every step of a resize drag.” Proposed
  wording — “Changing width, height or font size alone never evicts history, including in hidden tabs. Show when new
  output displaces older content. When an append cannot show a change, resend all retained history once it settles, not
  at every step of a resize drag.”

## Release note

No release note needed.

## Decisions

### 2026-12-26: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-26 (claim d65be8).
>
> May an update shorten the scrollback of an existing terminal even if the program has printed nothing new?
>
> The decision to allow fewer long lines settles what new output can push out. It also sets the new replay floor. There
> is a separate upgrade consequence. The current limit is 12,000 display rows. For example, 12,000 full 400-column lines
> fit today. A budget of 2.4 million cells (12,000 ordinary 200-column lines) would keep about 6,000 of those long
> lines. After an update, half the history a user could scroll back to could be gone, even without resizing, a crash or
> a gap in the recorded output.
>
> I recommend applying the same limit to existing terminals and showing the loss notice if older output no longer fits.
> This keeps memory bounded consistently. The alternative is to preserve the older allowance until new output arrives.
> That can take much more memory. Some terminals rebuild entirely from recorded output, with no saved screen. The
> recording does not say which version showed it, so applying the older allowance on every recovery could bring back
> output that had already fallen out of the new history.
>
> The approved replay rule (R-1S5V7) says “The replay floor is the current screen and the history within R-KXZG3's
> content budget. The number of lines that fit varies with their contents.” May we add “On upgrade, the same budget
> applies to previously retained history. If it no longer fits, show that earlier output was lost even when no new
> output arrived”? Either way, resizing or changing text size alone must never evict history.

The maintainer's answer:

The landing monitor answered this on the maintainer's behalf (`plans/.agents/landing.md`, "Answering blocks"), and took
the executor's recommendation.

Yes. After an update, the new size limit also applies to the history that a terminal kept before the update. If some of
that history no longer fits, Farhelm drops the oldest part and shows the same notice as when new output pushes older
output out, even if the program has printed nothing new. This can only affect terminals with many very long lines. A
terminal must still keep at least the current screen and 10,000 lines of up to 200 columns, so nobody loses ordinary
history to the update.

Resizing the window, changing the text size and switching to a hidden tab must still never drop history on their own.
That holds before and after the update.

Why: the maintainer already chose to allow fewer long lines and to say so when older output is lost. Keeping the old
allowance for existing terminals would need much more memory. It could also bring back output that had already left the
history, because the recording doesn't say which version of Farhelm showed it.

The addition to the rule on scrollback across restarts and updates (R-1S5V7) is approved as the question words it: "On
upgrade, the same budget applies to previously retained history. If it no longer fits, show that earlier output was lost
even when no new output arrived." If the summary line of that rule would then promise too much, name this exception
there too. Say in the changelog fragment that an update can shorten the history of terminals with very long lines. Test
an update with history that fits, and one with history that doesn't.

If the maintainer changes their mind later, that is a follow-up and no reason to stop this plan.
