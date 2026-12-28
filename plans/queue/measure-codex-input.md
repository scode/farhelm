# Measure typing and scrolling in long Codex chats

- **Find out why typing during Codex output costs more in long chats.** Measure typing and scrolling with and without
  streaming output across history sizes. Separate the work of displaying output from the cost of input. Compare grouping
  updates, including effects on how promptly corrections and approval requests appear. Use automated measurements with
  reasonable effort and record findings in the brief before proposing a fix. From plan `direct-agent-codex`. Effort:
  `efforts/direct-agent-experience.md`.

## Maintainer choice

“Why is a long history making it slow to type?” The earlier 28 ms measurement included processing output, so it doesn't
tell us how long a keystroke took to appear. The maintainer wants this investigated even if that delay turns out to be
tolerable. “Assuming it can be done automatically by an agent with reasonable steps taken, it's worth doing
proactively.”

## Implementation and acceptance criteria

- Extend the ignored plain benchmarks in crates/gui/farhelm-gui/src/direct_agent/tests/rendering.rs. Reuse
  Fixture::Plain(400) and Plain(8000), the real counting text system, fake ordered stream, Bench::step/step_after,
  thread CPU and tally. The default snapshot uses default metadata. For the matched comparison set
  MidTurnBehavior::Steer as in tests.rs steering_turn and use the final reply's ID with fresh revisions. Label the
  original paired baseline separately. This exercises Farhelm events after projection. No vendor API, credentials, live
  turn, new capability or change to Codex app-server or Claude Agent SDK support. Never infer vendor cadence from
  synthetic timings.
- Warm equivalent snapshots, draft, open reply, viewport, focus and following state per comparison. Keep the pane on its
  ordinary virtualized path. At both sizes compare typing and wheel separately alone, output alone, and the same input
  while the same output arrives. Exclude setup. Check actual draft, scroll movement, retained history, final reply and
  observed frame work. Show where work scales with history using existing counts such as ItemsRead, ItemsMatched,
  RowsCompared, ReplyBytesParsed and RowsBuilt. The existing table prints counts for the last sample only. Check
  representative samples including the newline case if they differ. Trace the scaling counts to the code. Avoid
  attributing a duration to a stage from counts alone.
- Compare one delta at a time with a small burst before draining on a fixed synthetic schedule. Keep bytes, event order,
  input count and opportunities for input equal. Check actual render passes to verify grouping. Report equivalent totals
  or per-input cost, not just a faster or slower batch. While following, place a same-ID replacement and a permission
  request (three_way_ask) inside a pending group. Check when the corrected text and request actually become visible,
  with the draft still intact. Include the time spent waiting to flush in the comparison. Never answer. Distinguish
  presentation from the 400 ms answer guard.
- Bench times thread CPU through run_until_parked. This is useful for work, inadequate for claiming input-to-display
  latency. Use explicit test frames (Harness::present and existing display observations) to bound the first frame
  showing the edit, movement, correction or ask. Report scheduled delay in simulated time or frames separately from
  measured CPU. No sleep, real-time threshold, replacement scheduler, production batching or permanent instrumentation.
  Report residual uncertainty, including physical display and real cadence. An inconclusive automated result with
  concrete limits is useful.
- Run the recorder-wrapped transcript benchmarks from .agents/validation.md on the same optimized build and machine,
  narrowing the filter to rendering::benchmark_plain_ for these cases. Include median and p95 CPU, sample sizes, counts
  and scheduling assumptions. Follow test-authoring and sleep-check rules. In the PR put findings, limitations,
  remaining questions and plan slug in a dedicated section of efforts/direct-agent-experience.md. Leave Status,
  direction and Review sections alone. Remove only this assigned TODO in the final PR and run python3 -B
  scripts/todo-picker.py check. No new CI gate.

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/measure-codex-input`. Follow
`plans/.agents/outside-files.md` for record ownership and pushes. Start fresh only if absent. Otherwise read the whole
log, reconcile it with VCS, open PRs and the latest Decisions and resume at the first unfinished step. Decisions
override earlier instructions.

Start the watchdog below immediately after resume and before delegation. Use no-workhorse mode. Never load, invoke or
follow scode-galaxy-brain or scode-model-routing. If already active, block before dependent work. Never assign your own
work to a weaker model or lower effort. Consider same-model, same-effort subagents when they save time without
sacrificing quality. Separate conflicting writers in worktrees or jj workspaces and integrate their work yourself.
Launch natively when available, otherwise via `scode-harness-shellout`. The independent PR gate and required checks in
`plans/AGENTS.md`, "Sub-agents this file requires" are exempt, including resume, question and report cold reads, spec
compliance, landing and user-facing text reviews. Keep their assigned models.

Build a linear stack of small coherent draft PRs with jjstack from main@origin or this plan's open PRs per steps 6–9.
Use `plan/measure-codex-input/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open PRs,
including resumed ones, instead of stacking corrections. Check claim ownership and push records before every bookmark
push. Never mark ready, merge or edit plans/. Only the queue script moves state. Follow root AGENTS.md for commits,
fragments and validation. Leave website docs and screenshots alone.

Before finishing each PR, require one fresh independent **opus high** reviewer (maintainer choice 1), with no author
conversation. Give the checkout root, range or bookmark, goal, relevant instructions including the full test checklist
when applicable, and a private findings file. Review for correctness (bugs, missed cases, invariants and acceptance
criteria), design fit and simpler alternatives, and idiomatic code. Report most severe first with file, quoted code,
problem and smallest fix. Edit nothing else and touch no VCS state. Address findings before moving on.

## Scope and decisions

Before a substantial departure or another repair round on a repeatedly corrected component, have a fresh reviewer at
your own model and effort reassess necessity. Supply the request, choices, outline, constraints, implementation paths,
diff, proposed departure, reason and rejected simpler option. Name a private output file. Reuse a suitable independent
checkpoint. Include this charter.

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

Bound delegates to the outline. Have them leave unexpected mechanisms unbuilt and report dependencies, checks and
omissions. Decide routine forks including close reuse calls within scope after reassessment. Remove needless machinery.
Log major choices and alternatives as DECISION when made. Never ask anything in conversation, even an optional question.
If an expansion, weaker guarantee, omission or required decision lacks an agreed fallback, continue independent work and
block per step 10. Neither review nor logging grants approval. Remove excluded work and checks when scope shrinks. Put
remaining facts and follow-ups in the report.

Done when all acceptance criteria and latest Decisions hold across open, independently reviewed PRs, with the assigned
TODOs removed in the last PR. Then follow steps 11–12 for final checks, report, delivery and close.

## Resource watchdog

Resolve the scode-build-goal skill's scripts/watchdog via realpath. Use `farhelm-plan-measure-codex-input-watchdog.json`
in the executing checkout's parent, outside records. Sample every 60 seconds with one `--path` each for checkout, home,
system temp, status directory and session scratch. Restart to include any new worktree or build directory on another
filesystem. Keep defaults. Alert below 5 GiB free (a quarter on filesystems smaller than 20 GiB) or below both 10% and
20 GiB, and for available memory including cgroups below both 10% and 4 GiB. The sampler reports first shortage, each
further quarter lost and recovery.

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

Record findings and open questions in the brief under this plan’s slug. Reassess in the delivery report and recommend
what to take on next or whether to stop. Leave status, direction, existing decisions, review sections and new TODOs to
plan review.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Carry every edit below in the PR that changes behavior. Run step 11's whole-stack review once before delivery and apply
`.agents/spec-compliance-review.md`, "Repeating a review". Block for unlisted changes needing maintainer approval.
Verified local text or spec corrections do not restart ordinary review, scope reassessment or unaffected runtime checks.

### Must change

None.

### Must honor

Keep these obligations except where the explicit edits above supersede them.

- R-3WY57 — Reply age and elapsed work
- R-40VYY — Focus goes on to the editor
- R-48NJ4 — The catch-up's shape is enforced
- R-48XTJ — Exhaustive per-harness and per-provider dispatch
- R-5B6V2 — A tool call's ID
- R-5P4TJ — Measure speed on optimized builds
- R-6A50T — The catch-up snapshot
- R-6HKFY — One tooling run per checkout
- R-7KWMV — Size bounds
- R-7SK9F — The scheduler clock is held by review
- R-8GH0R — The per-step focus invariant
- R-8MRC4 — No threads, sleeps or clock reads
- R-9AFFA — The bounded model and the row cache
- R-F20D9 — What the transcript shows by default
- R-G9KB0 — Input acts on the frame shown
- R-GF2M4 — What the user did not start never takes focus
- R-HSMRA — Nothing parks under the deterministic scheduler
- R-K1HWE — Where the answer keys are read
- R-K9N6P — Direct agent integrations use documented interfaces only
- R-MG4R6 — Protocol-neutral events
- R-N05K3 — Seeded scheduling in-process
- R-N40W8 — The ask bar
- R-P2FZ3 — A local, terminal-styled surface
- R-P8XKC — Enter sends, Shift+Enter breaks the line
- R-PWNQC — Animation tests drive the executor clock
- R-Q76YA — Following the newest rows
- R-QH32R — Scrolling changes nothing else
- R-RBT5F — A refresh never changes what the user is typing
- R-RQX27 — No cfg(test) branches in production code
- R-S3PJN — One handle per view, no private timers
- R-T2TN6 — Agents verify the GUI without a human
- R-T7BJX — Effects flush after the outermost update
- R-VE9DD — The test text system is fake
- R-VVYHG — The bounded transcript and its gaps

### Concerns

- R-3BX7G no wire, default or format change. Only synthetic metadata varies. No golden fixture changes.
- R-6D400 no host adoption, framing or replay compatibility change.
- R-RDJKN no site, fetch or feedback change.
- R-ZM4W8 no state or restart change for desktop, supervisor or helm.
- R-QMPWJ no update dependency for running or resumed sessions.
- R-C5698 no installer, bundle, updater or publication change.
- No agent CLI or terminal effect, outbound connection, credentials, authority, destructive operation or per-provider or
  per-harness branch. An artificial request gets no answer.
- Short UI operations do not change. A streaming turn already allows local editing and scrolling. The synthetic schedule
  adds no user action or overlapping operation.

## Release note

No release note needed.
