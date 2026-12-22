# Pin the activity line and its spinner above the prompt editor

In a directly integrated agent session, one line right above the prompt editor says what the agent is doing, with a
spinner that keeps moving for as long as a turn runs. It replaces the header at the top of the pane.

## The request

The TODO.md entry (bucket "Plan follow-ups"), verbatim:

> **Pin a spinner above the direct agent prompt editor.** Use option A in the
> [animated comparison](https://snippets.scode.org/s/turn-spinners/). Show it immediately on submission and keep it
> moving through quiet stretches, including after a thinking update. Show the current action and elapsed time once.
> Replace motion with a clear wait for input and stop it when the turn ends or the connection drops. From plan
> `direct-agent-turn-layout`.

Read the linked brief, `efforts/direct-agent-experience.md`, in full. "Pinned turn spinner" holds the maintainer's
decision of 2026-12-22, and "How to judge the result" and "Constraints for every plan" apply. In short, the pane could
look idle right after Enter and again after a thinking update.

## Acceptance criteria

1. One line sits directly above the recording bar, the approval, any warnings and the editor, outside the scrolling
   transcript. It holds what the top header holds today: state or current action, `(+N more)`, `plan n/m`, and the
   turn's elapsed time at the right. The top header is gone, and neither the action nor the clock appears twice.
2. The line is always there. Between turns it reads `● Ready`, and it shows connecting, starting, failed, lost and ended
   as the header does today. Starting or finishing a turn moves nothing in the pane. No separate `Agent ready` row shows
   under the transcript.
3. Submitting a prompt to an idle, ready agent shows the spinner with `Sending` in the next frame, with no clock. It
   hands over to the running turn with no frame in between that reads Ready, unless a warning arrives in that gap
   (criterion 6) or the host queues the prompt. A prompt queued or sent while a turn runs changes neither the action nor
   the clock.
4. The teal dot spinner moves for as long as a turn runs or a prompt is being sent: between events, after a folded
   thought, while a tool runs and while the user reads earlier output. It adds no transcript rows, moves no scroll
   position and announces nothing.
5. While a permission request waits, a steady amber `◆ Waiting for your answer` replaces the spinner. The turn's clock
   keeps counting (R-3WY57). This also holds for a request that waits with no turn open, which has no clock. Motion
   resumes when the turn carries on.
6. The spinner and every live count stop when the turn ends, is cancelled or refused, the agent exits or fails, or the
   stream drops or stops on an error. A prompt the host refuses ends `Sending`. A stream that has stopped and isn't
   coming back leaves a dim, still `Not connected` with no clock or plan, never `Ready` or the last action. A reconnect
   shows only what the new snapshot says.
7. Under reduced motion, a static `●` stands in the spinner's place and the label and clock stay. In an inactive window
   the spinner stands still and the clock keeps counting.
8. The approval, recording controls, warnings and draft fit as they do today in a 720×560 window at every text size, and
   an open slash menu doesn't cover the line.

## Decisions already made

From the maintainer's brief: option A, one compact line, `Sending` on an idle submit, plan progress on the line, a
steady waiting indicator, no motion under reduced motion, and everything else under "Pinned turn spinner".

Settled with the maintainer on 2026-12-22:

- The whole header moves above the editor and stays there between turns, including `● Ready` and the startup, failed,
  lost and ended states, so the pane has one place for status and its height never changes.
- The `Agent ready` row under the transcript goes, since it would sit directly above a line reading `● Ready`.
- The dots move ten steps a second, falling back to four if the measurement under "What a moving spinner costs" says so.

Planner's choices, open to a logged change if one proves wrong:

- The line's own words start with a capital: Connecting…, Starting…, Ready, Sending, Thinking, Working, Waiting for your
  answer, Setup failed, Agent connection lost, Not connected, Ended. A tool action keeps the word its drawer uses
  (`run git log`).
- This plan also closes three queued review findings in code it has to change, listed under the first PR.

## Implementation outline

Everything is in `crates/gui/farhelm-gui/src/`. The model already derives the action, plan and times (`transcript.rs`:
`operation`, `plan_progress`, `turn`), and the view already draws the line (`turn_header`, `header_state`), so this
moves and extends existing code.

1. **Show only live state.** A `fix` PR that closes three entries in `review_feedback_queue/`, removing each file and
   its `INDEX.md` line. A spinner built on today's conditions would inherit all three.
   - `trailing-turn-header-ready-with-pending-ask.md`: a waiting request comes first for a ready agent even with no turn
     open. The entry's other half, the `Agent ready` row beside a request, goes away with the row: remove the row, its
     condition (`shows_ready_cue`, `Transcript::fresh_run`) and its tests here.
   - `trailing-direct-agent-stopped-stream-keeps-ticking.md`: the turn, tool and approval counts run only while the
     stream is live (`is_live`). Reply ages stay. `header_state` today falls through to the last action or `● Ready`
     when the stream is detached, refused or faulted. Give that state `not connected` instead (capitalized in the second
     PR). Ended, failed and lost agents keep their own words, and a retired view keeps today's treatment.
   - `trailing-direct-agent-tab-hidden-leaks-ticker-clock.md`: hiding or parking the surface drops its clock and
     spinner, and drawing it again takes them back.
2. **Move the line above the editor.** Draw it as the first child of the prompt area, inside the slash menu's anchor
   while the editor shows, so the menu opens above it. The upload strip stays between the transcript and the line. The
   height budget in `fit_composer` already counts this line, so moving it should cost no height; check that rather than
   assuming it. Replace the rule under the header with a thin one above the line.
3. **Keep it moving.** Add `Sending` and the spinner. This PR removes the TODO.md entry.
   - `Sending` applies to a live, ready agent with no open turn and no waiting request, while a prompt sent on this
     attachment that wasn't queued is on its way (`in_flight`, not stale) or its echo arrived without its turn yet
     (`turn_pending`). Add no timer to bridge gaps.
   - A refusal reaches the app only as a warning that names no prompt (R-A70GF). So any warning or error notice that
     arrives live while such a prompt is outstanding ends `Sending` for the prompts sent before it, and the line returns
     to `● Ready`. This changes only the line: the prompt stays in `in_flight` with its `sending…` row, and its
     settlement, Escape and Ctrl+C stay as they are. Resend nothing and hand nothing back on the warning alone. An
     unrelated warning can end `Sending` early, and the turn's start then brings the spinner back.
   - Take the motion from the shared turn in `components/spinner.rs` and `ticker.rs`. The ring glyph other places draw
     stays as it is. Add one method on `Spinner` that returns the dot for its own tick count modulo ten, from
     `⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏` (the bundled terminal font has them). `Spinner::step` wraps at eight, so it can't index them. Don't
     generalize `Spinner` over step counts or rates. The reconnect card already holds a `Spinner` in this view, and the
     two never show together, so one handle can serve both. Hold it only while the line moves on a surface that is drawn
     and not inert, and the window is active.
   - The handle freezes on its last step under reduced motion, so ask `ticker::reduced_motion` and draw a static `●`.
   - Keep the glyph out of the accessible name. The line stays a label, not a live status (R-R6TZG).

### What a moving spinner costs

The dots move ten steps a second, as the mock does, and fall back to four if the measurement below says so. The
maintainer chose this with that fallback described.

The transcript isn't virtualized, so each redraw rebuilds every row it holds, up to 8192 items. It already redraws about
four times a second while a turn runs, because the session list's and details bar's pulses redraw the window's uncached
views (`session_list.rs` module docs). So ten a second adds about six redraws, and four adds almost none. Before the
third PR, measure both rates against today in a release build (R-5P4TJ), in the real window with the sidebar and details
bar drawn and the session reported running, with a short transcript and one at the limit. Log the numbers. If ten a
second on the long transcript takes more than a tenth of one CPU core over today, step the dots at the shared pulse's
four a second (`ticker::pulse`) for every transcript length. The line then holds a `Pulsing` and cycles through the
first eight glyphs, and the reconnect card keeps its `Spinner`. Give the numbers in the report either way. Don't cache
or virtualize the transcript here. Caching it would drop its accessibility nodes on replay (`cache.rs` module docs),
which needs its own decision.

Out of scope: pinned subagents, animating any other state (connecting and starting stay static), new wording for tool
actions, and any wire change.

### Other harnesses

The line reads the shared stream: a turn's start and finish, tool reports, thoughts, plan updates and permission
requests. ACP supplies them for Antigravity through
[prompt turns](https://agentclientprotocol.com/protocol/v1/prompt-turn) and session updates.
[Codex app-server](https://developers.openai.com/codex/app-server/) documents turn, item, plan and approval events that
map to the same states. The [Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript) reports messages,
tool use, permission callbacks and a final result, and may offer no plan. A harness that omits plan or thinking events
gets `Working` and no plan count, never invented progress (R-48XTJ). Neither is integrated here. Recheck these pages
before citing them in a PR and say in the report whether they still read this way.

## Checks

- Tests for each review finding as its entry describes, including the ticker handles held while hidden, stopped and
  reconnecting.
- View tests for the line's order in the pane, for `Sending` through a normal hand-off, a disconnect and a prompt sent
  mid-turn, for a refused prompt with nothing sent after it (the line returns to `● Ready`, no spinner handle is held
  and the `sending…` row stays), for an unrelated warning before the turn starts (the start brings the motion back), for
  `Not connected` after a detach, a fault and a refusal before any snapshot, for `Connecting…` once the user presses
  Reconnect, for a prompt the host queues right after `/clear`, for the waiting state with and without a turn, for the
  spinner's handle in each state, through a whole cycle of ten dots, under reduced motion and in an inactive window, and
  for the accessible name staying the same across ticks. Assert that ticks change neither the scroll position nor the
  new-lines count, and keep the approval's 400 ms guard untouched (R-K1HWE).
- The existing fit tests for approvals, warnings, uploads and recording at the smallest pane and largest text, and the
  slash menu's.
- Capture the affected scenes before changing anything. Compare before and after beside option A of the
  [animated comparison](https://snippets.scode.org/s/turn-spinners/) and the frames in `docs/design/direct-agent-turn/`,
  at the normal size and at 720×560. Add a `Sending` scene. Headless captures of motion need the ticker's active
  override (R-ARD2Y, R-SF45Q). Most direct-agent goldens change because the line moves: inspect every one, then publish
  them as `scripts/check-gui-goldens.py` and `scripts/gui-goldens.py` describe.
- In the running desktop app (`scripts/gui-agent.py`) with a simulated agent, hold back the first update after a submit,
  pause for a while after a thought, and scroll a long command's output off screen. Take captures over time that show
  the dots at different steps, and also exercise an approval, a cancel, a disconnect and reduced motion. A single still
  can't show motion.

Update the docs that describe the old state: the module docs of `components/spinner.rs` (they name four users and only
the ring), and in `view.rs` the module docs and those of `turn_header` and `header_state`. Also the docs of the header's
constants and glyphs in `view.rs`, the comments in `transcript.rs` that say "the turn header" or "the header" for this
line, and "the desktop app's ready cue" in `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs` (cite R-0STE1).
Cite the rules rather than restating them.

Leave the brief alone: `Status:`, direction, decisions, any `## Review of` section and new TODOs belong to plan review.
Amend the unreleased fragment `releasing/changelog.d/direct-turn-status.md` if it hasn't shipped in a stable release by
then, else add one. The user docs still describe a header at the top; leave a pointer in `website/docs-notes.d/` rather
than editing the page.

## Checkout and resume

Run inside a checkout of `scode/farhelm`. Take the nearest Git worktree or jj workspace containing the working directory
and check that one of its remotes points at that GitHub repository (SSH and HTTPS URLs both count). Never fall back to
an enclosing checkout. If the check fails, write nothing, stop, and say the goal must start from a checkout of the
project. Every project path here is relative to that checkout's root.

Then invoke `agent-resumeable` on this plan's working log: the record `plan/direct-agent-pinned-spinner`, whose `log.md`
is in the directory `cargo xtask records path plan/direct-agent-pinned-spinner` prints once the plan is claimed
(`plans/.agents/outside-files.md`, "Files outside the repository"). If the log exists, read it, check it against jj and
GitHub, and resume. If it doesn't, this is a fresh start. Follow `plans/.agents/executing.md`, "Executing one plan",
throughout. This plan never edits `plans/`; only the queue script moves its state.

## Execution mode

This plan uses no-workhorse mode, chosen for this queue. Don't send any unit of your own decomposition to a weaker model
or a lower effort than your own, and don't invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If
galaxy-brain is already active, this is the instruction to stop it. Sub-agents at your own model and effort are fine
where they finish the work sooner without costing quality. Agents that might conflict can use separate worktrees or jj
workspaces, and you merge the results. Launch a model your harness can't reach natively through
`scode-harness-shellout`.

The checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from the delegation limits above: the
resume check, the cold reads, the spec-compliance reviews and the user-facing text review. So are the review gate, which
runs on the model named below, and the scope reassessment, which runs at your own model and effort.

## Pull requests

Build a linear stack with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs when resuming.
Never base it on another plan's PRs. Set it up per `plans/.agents/executing.md`, "Executing one plan". Bookmarks are
`plan/direct-agent-pinned-spinner/<nn>-<short-name>`. PRs stay drafts. Never mark one ready and never merge. Restructure
a PR that needs correcting, including one an earlier run built, rather than adding a correction on top. Follow
`AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and the instruction file for
every path you touch.

### Review gate

Before finishing a PR, have it reviewed by one fresh-context agent running the Claude `opus` model (Opus 5.6) at `high`
effort. This is an explicit demand for that model and effort. Give it the checkout's root, the commit range, this goal,
the file for its findings, the full text of `.agents/test-authoring.md` when the PR touches tests, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. For a PR that changes what the pane draws, open
> the before and after captures beside the reference frames and report visible differences in hierarchy, spacing,
> clipping and contrast. Report findings to the named file, most severe first, with the file, the quoted code, what is
> wrong, and the smallest fix. Edit nothing and touch no VCS state.

Resolve what it finds before moving on.

### Scope reassessment

Before a substantial departure from the outline above, get a fresh-context review of it with this charter. Supply the
request, the decisions, the outline, the current diff and the proposed departure: what changed, why it's necessary, and
which simpler alternative was ruled out. Repeated corrective reviews of one component also call for this before another
repair round. Don't schedule it periodically or run it for every helper.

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

A close reuse-versus-duplication call within the agreed scope is yours to decide after that review. Log it as DECISION.
Give delegates bounded units within the outline. A new mechanism one of them turns out to need is reported back to you
and left unbuilt, with the checks and the incomplete work stated honestly.

## Resource watchdog

This is mandatory. Right after the resume protocol and before the first delegation, start the watchdog script that ships
with the `scode-build-goal` skill, `scripts/watchdog` beside its `SKILL.md`, with symlinks resolved. Its module docs
describe each subcommand. The status file is `farhelm-plan-direct-agent-pinned-spinner-watchdog.json` in the parent
directory of the executing checkout, derived as `scode-build-goal`'s "Placing the files" says, and never in the record's
directory. Resolve all of these to absolute paths before starting.

- Watch the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory, and any
  worktree or build directory you later make on another filesystem (restart the sampler with it added). Use a 60-second
  interval and the default alert levels.
- In Claude Code, run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout. When either is
  re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An expiry notice is
  routine. A monitor exit is a monitoring failure.
- In Codex, use `skillette-codex-wake-on-exit` for two runs: `observe` with `--exit-on-event` first, then `sample`, then
  run `check`. On each observer callback, acknowledge it and arm a fresh observer. After `STALE`, also stop the hung
  sampler with `wake-on-exit stop`, act on any alert in its `stdout.log`, and arm a new one. Then run `check`.
- On `ALERT`, `WORSE` or a failing `check`: stop launching delegates, remove gated worktrees and build caches this run
  owns, and wait for or kill the delegate most likely responsible. Resume launches only once `check` passes. If nothing
  you own frees enough, log a blocker and keep launches paused. A `STALE` or `ERROR` line, a monitor exit, or a `check`
  that fails on heartbeat age or an unreadable source also pauses launches until monitoring is restored. A sampler that
  dies again before its first sample is a logged blocker, retried only at the next natural boundary.
- Run `watchdog check --status <file>` before every workload launch and at natural boundaries.
- In each session, prove the mechanism first on throwaway status files in your scratch directory with `--interval 5`: a
  sampler with `--synthetic-alert` delivers `ALERT`, a sampler killed through the `pid` in its status file is reported
  as an exit, and one with `--stall-after 2`, watched by an observer armed first, produces `STALE`. Then stop them.
- If neither mechanism works, say so in the log, run the sampler as a plain background process and rely on `check`.
  Don't poll on a timer. Without `deno`, launches pause until it's installed.
- Record the handles, paths and mechanism in the log and carry them through every handoff. On resume, stop an earlier
  session's monitors (through their handles, else the `pid` in a fresh status file) before starting your own. Stop the
  monitors when the plan closes.

## Decisions and blocking

Log major design choices in the working log with a DECISION label as they happen, especially ones that could reasonably
have gone another way.

Resolve routine forks within the agreed scope yourself. Drop planner-proposed machinery that turns out to be unneeded
when the requested behavior and the repository's rules still hold. A material scope expansion, a weakened guarantee or
an omitted behavior needs a fallback agreed here or the maintainer's decision. Without either, record the tradeoff, keep
going on independent work, and block per `plans/.agents/executing.md`, "Executing one plan", step 10. Neither a review
finding nor a log entry is authorization.

Never ask the maintainer anything in conversation, not even an optional question or an offer of more work. Every fork is
decided and logged, or it is a block. Things worth knowing and possible follow-ups go in the report as statements.

## Done

The goal is done when every PR in the stack exists and has passed its review gate, the acceptance criteria hold, and the
latest `## Decisions` entry, if any, is satisfied. Delivering the report and closing are the executor's own steps
(`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12).

In the report, show the before and after captures beside the reference frames, say where to see the images and what
deliberately differs. Reassess the effort: what this work taught, and how much to take on next or whether to stop. The
brief asks that the maintainer sees the combined result of the redesign before direct Codex is planned, so recommend
that viewing rather than starting on Codex.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

The planning review ran on this plan. The executor runs the execution-time review at `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, and follows `.agents/spec-compliance-review.md`, "Repeating a review". A rule
change not listed here that needs the maintainer is a block. Verified local text and spec corrections don't restart
ordinary code review, scope reassessment or unaffected runtime checks.

### Must honor

- R-YHQG8, R-XNP4W: at most ten ticks a second, active windows only, none under reduced motion.
- R-4WW0S: looping indicators move in discrete steps and stand still while the window is unfocused or hidden.
- R-S3PJN, R-6JJR1, R-43P5B, R-SCPF4: one clock handle for the view, no private timers, and the pane stays uncached.
- R-3WY57: turn time includes waits; unknown or discontinuous spans are omitted.
- R-N40W8, R-K1HWE, R-TS3VJ: the exact request stays above the editor, and redraws leave its guard, target, pick and
  presented-frame check alone.
- R-Q76YA, R-9AFFA: the line is outside the transcript, so it adds no rows, moves no reader and leaves row identity and
  selection alone.
- R-7Q1B1, R-WHJ9X, R-40VYY: no new Tab stop, the existing order holds, and an inert surface shows no motion or
  controls.
- R-QHC43: the slash menu opens above the whole prompt area and keeps its least room.
- R-EF4P7, R-27FD6, R-2P4J5: the recording's status and handoff keep their place and controls below the line.
- R-HD5JQ: the pane loses no height in the steady state.
- R-0HQSX: the closed line still replaces the editor, with the activity line above it.
- R-R6TZG: the line's text reaches assistive technology without announcing ticks.
- R-ATSYP, R-DBDAA, R-HCKBW, R-MQKCY: when a prompt goes, queues, settles or is taken back doesn't change, nor do its
  waiting rows. Nothing is resent or handed back because the line stopped saying `Sending` (R-A70GF).
- R-Z6HX9, R-Q52B9, R-XJGTX, R-WNZFC: the action stays host text at the terminal text size.
- R-MG4R6, R-7SXR6, R-5B6V2: activity after a gap needs fresh evidence, and calls carry across prompts.
- R-CZFGC: a parked surface keeps its prompts and notes while it drops its clock and spinner.
- R-ACCKR: the host decides whether a prompt queues, whatever the app guessed.
- R-48XTJ, R-K9N6P: no harness branches and no invented progress.
- R-5P4TJ, R-ARD2Y, R-SF45Q, R-VE9DD: cost is measured in an optimized build, captures of motion use the ticker's active
  override, and fit tests use the real text system.

### Must change

Each goes in the PR that makes the old text false. The maintainer approved two summaries word for word on 2026-12-22:
R-0STE1's in the first PR (removing the `Agent ready` row) and R-4WW0S's in the third (the spinner's rate). The rest
follow from the brief, the queue entries and the answers under "Decisions already made".

First PR:

- R-P2FZ3 detail (`CONTRACT/direct-agents.md`). Current: "For a ready agent with an open turn the header shows what the
  harness reports. A pending permission request comes first, then the latest known unfinished tool action, then thinking
  if that is the current activity. Otherwise it says `working`." New: "For a ready agent the header shows a pending
  permission request first, whether or not a turn is open. With an open turn it then shows what the harness reports: the
  latest known unfinished tool action, then thinking if that is the current activity, and otherwise `working`."
- R-0STE1 (`CONTRACT/direct-agents.md`).
  - Summary, current: "The surface shows connecting, starting, ready, or failed-to-start status with a distinct ready
    transition and an `Agent ready` row that clears as soon as the first prompt is submitted or a turn begins (`/clear`,
    lost connection, and reconnect gaps in detail)." New: "The surface shows connecting, starting, ready, or
    failed-to-start status with a distinct ready transition (`/clear` and lost connection in detail)."
  - Detail heading: "Startup and the ready cue" becomes "Startup and readiness".
  - Detail, current: "`● Ready` in green whenever it takes prompts and no turn is running, before and after turns
    alike". New: "`● Ready` in green whenever it takes prompts, no turn is running and no permission request waits,
    before and after turns alike".
  - Detail, after "until the desktop app has the session's transcript," insert "`not connected` once the connection has
    stopped and only the user can restart it, if anyone can (an ended, failed or lost agent keeps its own words),".
  - The file's front-matter `scope`: "startup and ready cue" becomes "startup and readiness".
  - Detail, current, from "The move from starting to ready" to the end of that paragraph (the accepted gap included).
    New: "The move from starting to ready is the visible transition: the header turns green and the `›` lights up. When
    a launch prompt's turn already runs at that move, the header shows that turn instead. After a Restart the new run
    starts again from `◐ starting…`."
- R-F20D9 (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`).
  - Summary, current: "A ready agent's header shows a running turn's current operation on one line, else `● Ready`."
    New: "While connected, a ready agent's header shows a waiting request, else a running turn's current operation, on
    one line, else `● Ready`."
  - Startup: "for a ready agent the turn's own header while a turn runs, else `● Ready`" becomes "for a ready agent a
    waiting permission request, else the turn's own header while a turn runs, else `● Ready`". Remove everything about
    the `Agent ready` row and about which turns count towards it, from "the `Agent ready` row shows while" up to "Its
    checkout-preparation notices". Keep "The current run starts after the last Restart separator" for the notices that
    follow. Add at the end: "While the stream is stopped on an error band, the header reads `not connected`, with no
    operation, plan or count. Once it is attaching again it reads `connecting…`. An ended, failed or lost agent keeps
    its own words."
  - Operations: "Only for a ready agent with a running turn, show the operation on one line in this order (R-P2FZ3)."
    becomes "For a ready agent, show the operation on one line in this order (R-P2FZ3). Everything after the first item
    needs a running turn."
  - Clock: "Hold neither for frozen durations alone or once retired." becomes "Count running turns, tools and approval
    waits only while the stream is live, since the view can't learn of their end otherwise. Reply ages go on. Hold
    neither clock for frozen durations alone, once retired, or while the surface is hidden or parked."
- `spec-lore/HISTORY.md` (R-0STE1): the maintainer's answer about the row, superseding the cue approved on 2026-12-10
  and the reconnect gap accepted on 2026-12-11, which goes with it. A line in the module history too, whose 2026-12-21
  R-F20D9 entry says the row depends on whether there has been a turn.

Second PR:

- R-P2FZ3.
  - Summary, current: "and a sticky turn header with the current operation on one line, plan progress (`plan n/m`) and
    elapsed time." New: "and one activity line pinned above the prompt editor with the agent's state or current
    operation, plan progress (`plan n/m`) and elapsed time."
  - Detail, replacing the first PR's text: "The activity line sits outside the transcript, directly above the recording
    status, permission request, warnings and editor, and stays in place between turns. The pane has no other status
    header or turn clock. For a ready agent a pending permission request comes first, whether or not a turn is open.
    With an open turn the line then shows what the harness reports: the latest known unfinished tool action, then
    thinking if that is the current activity, and otherwise `Working`." The paragraph's last sentence stays.
- R-0STE1 detail: "The turn header" and every "the header" become "the activity line", and `connecting…`,
  `not connected`, `◐ starting…` and `ended` become `Connecting…`, `Not connected`, `◐ Starting…` and `Ended`.
- R-F20D9: "header" becomes "activity line" wherever it means this line ("reduce the header's text size" and "in the
  running header" included). A drawer's header stays. The line's own words take capitals: `Connecting…`, `◐ Starting…`,
  `✕ Setup failed`, `✕ Agent connection lost`, `Not connected`, `Ended`, `Waiting for your answer`, `Thinking`,
  `Working`. The ask bar's `waiting` and `waited` stay lowercase. Summary: "While connected, the activity line above the
  editor shows a ready agent's waiting request, else a running turn's current operation, on one line, else `● Ready`."
- R-TVR0D detail (`CONTRACT/direct-agents.md`): "The sticky header's current operation" becomes "The activity line's
  current operation".
- R-67S0N detail (module CONTRACT): "the sticky header's operation" becomes "the activity line's operation", and "leave
  the ticking seconds out of the header's accessible name" becomes "leave the ticking seconds and the state glyph out of
  the line's accessible name".
- R-51AQN detail (module INTERNALS): "It opens above one element holding the ask bar and the editor" becomes "It opens
  above one element holding the activity line, the ask bar and the editor".
- `spec-lore/HISTORY.md` (R-P2FZ3, R-0STE1, R-TVR0D) and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`
  (R-F20D9, R-67S0N, R-51AQN): the maintainer moved the pinned header above the editor on 2026-12-22 (the brief), and
  separately the layout answer for the states between turns.

Third PR:

- R-P2FZ3.
  - Summary, replacing the activity-line clause: "and one activity line pinned above the prompt editor with the agent's
    state or current operation, plan progress (`plan n/m`) and elapsed time. Its spinner moves while the agent works or
    a prompt is on its way to an idle agent, and a steady mark stands in while a request waits (when nothing moves is in
    detail)."
  - Detail, after "otherwise `Working`.": "A prompt submitted to an idle agent shows `Sending`, with no elapsed time,
    from the next frame until its turn starts, a permission request arrives, the host queues or refuses it, or the agent
    or the connection stops (an unrelated warning can end it early, R-A70GF). The spinner keeps moving through quiet
    stretches. A steady mark replaces it while a request waits. The spinner stands still under reduced motion and while
    the window is unfocused or hidden (R-4WW0S), and goes when the turn ends or the connection drops."
- R-0STE1 detail: after the `● Ready` clause add "(`Sending` replaces it while a prompt is on its way to the idle agent,
  R-P2FZ3)".
- R-F20D9.
  - Summary: "While connected, the activity line above the editor shows a ready agent's waiting request, else a running
    turn's current operation, else `Sending` for a prompt on its way to an idle agent, on one line, else `● Ready`."
  - Startup: "(a prompt waiting or on its way does not change it)" becomes "(a queued prompt does not change it)".
  - After the operations list add: "With no turn and no waiting request, show `Sending` while a prompt sent on this
    attachment is on its way to the agent rather than its queue, or a prompt's echo has arrived without its turn. A live
    warning or error notice ends it for the prompts sent before that notice, since a refusal names no prompt (R-A70GF)."
  - After the clock paragraph add: "Hold one animation handle for the view, only while something it draws moves: the
    reconnect card, or the activity line of a live, drawn and not inert surface that is working with no request waiting
    or shows `Sending`. Drop it while the window is inactive. Under reduced motion draw a static `●`." If the
    measurement picks four a second, say instead that the line holds a pulse handle and the card its spinner, never both
    at once.
- R-A70GF detail (module CONTRACT), after "is never resent (R-PXT0D)." in its first accepted gap: "The activity line
  stops saying `Sending` at the next live warning, which may be that refusal (R-F20D9)."
- R-4WW0S (`CONTRACT/session-status-row.md`).
  - Summary, current: "Looping indicators step a few times per second, not continuously, and all stand still while the
    window is unfocused or hidden." New: "Looping indicators move in discrete steps, at most ten a second (R-YHQG8),
    never continuously, and all stand still while the window is unfocused or hidden."
  - Detail, current: "Looping indicators such as the running pulse change in a few discrete steps per second, and all of
    them stand still while the Farhelm window is not focused or not visible." New: "Looping indicators change in
    discrete steps, never continuously. The running pulse takes four a second and spinners at most ten (R-YHQG8). All of
    them stand still while the Farhelm window is not focused or not visible."
- Both history files: `Sending`, the refusal rule and the answer about the rate.

`enforced_by` lists change with the tests each PR adds, renames or removes.

### Concern answers

- Older or newer components, wire or stored formats (R-3BX7G, R-6D400, R-ZM4W8): no. Only the desktop app's drawing
  changes.
- Restarts and running sessions (R-QMPWJ): no.
- Installer, updater, release site (R-C5698, R-RDJKN): no.
- The agent-facing CLI, or what an agent sees: no.
- New connections, credentials, trust or destructive actions: no. The approval's guard and target are must-honor above.
- Per-harness branches: no.

## Release note

No release note needed.
