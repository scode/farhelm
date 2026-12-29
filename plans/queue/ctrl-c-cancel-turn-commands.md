# Goal: Keep Ctrl+C from cancelling a chat turn while a minimized blocking question still shows

## Goal

Execute triage outcome `trailing-ctrl-cancel-turn-commands-blocking.md` per
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": stop `Ctrl+C` in an empty direct-agent
chat editor from cancelling an active turn (and ending running commands) when the agent withdraws a minimized blocking
question before the updated frame is presented on screen, and keep offline `Ctrl+C` feedback consistent with that same
blocking-question rule.

### Acceptance criteria

1. `Stoppable` in `crates/gui/farhelm-gui/src/direct_agent/view.rs` records whether a blocking question waits
   (`blocking_question: bool`, populated from `self.blocking_question()` in `stoppable_drawn`).
2. `OfflineStop::from_frame(shown: &Stoppable)` suppresses `interrupt` when `shown.blocking_question` is `true`, while
   leaving `escape` and `request_only` governed by `turn = shown.turn.is_some() || shown.starting.is_some()` so
   disconnected `Escape` behavior over a minimized blocking question (and alongside a permission request) is unchanged.
3. `DirectAgentView::interrupt` sends no turn stop (and arms no offline stop warning for a live session) when either
   live `self.blocking_question()` or the presented frame's `shown.blocking_question` is `true`. Because `Stoppable`
   derives `PartialEq` and `ActionFrame::capture` compares snapshots by equality
   (`crates/gui/farhelm-gui/src/prompt.rs`), a redraw after withdrawal also mints a fresh unpresented `ShownAction`
   (`shown() == None`) until the post-withdrawal frame is presented.
4. Once the updated frame without the blocking question is presented, a fresh `Ctrl+C` in the empty editor stops the
   open turn as usual.
5. Regression tests cover:
   - In `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs`: `Ctrl+C` in the empty editor arriving after
     withdrawal of a minimized blocking question and before presentation of the updated frame — both before redraw
     (exercising `!shown.blocking_question` in `interrupt`) and after a pre-key dirty redraw without presentation
     (exercising `Stoppable: PartialEq` invalidation) — verifying no stop is sent, followed by `Ctrl+C` after
     presentation stopping the turn.
   - In a private `#[cfg(test)]` module inside `crates/gui/farhelm-gui/src/direct_agent/view.rs` (keeping `Stoppable`
     and `OfflineStop` private): `OfflineStop::from_frame` with `blocking_question: true` on an open or starting turn
     (including alongside `request: Some(...)`) setting `interrupt == false` while keeping `escape == true` and
     `request_only == false`.
6. **Size gate (verbatim from `TRIAGE_OUTCOMES.md`):** If this takes more than about 100 lines of diff (code, tests, and
   docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal, or the changelog fragment — nor
   `TRIAGE_OUTCOMES_ARCHIVE.md`), block per `plans/.agents/executing.md`, "Executing one plan", step 10, and bring the
   item back to the maintainer.
7. Triage bookkeeping per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": in the same
   PR, move `trailing-ctrl-cancel-turn-commands-blocking.md` (with its final `Execution:` field recording change ID,
   bookmark, and PR URL) from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`, remove
   `review_feedback_queue/trailing-ctrl-cancel-turn-commands-blocking.md` and its `review_feedback_queue/INDEX.md`
   entry, and add a `releasing/changelog.d/` fragment per `AGENTS.md`, "Changelog fragments".

## Decisions already made

### From `TRIAGE_OUTCOMES.md` (`trailing-ctrl-cancel-turn-commands-blocking.md`, verbatim)

- **Outcome:** `fix code`
- **Decision:** Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": R-DBDAA and R-ATSYP state the required behavior directly with no `open-question:`, HEAD contradicts them, and
  the fix follows directly.
- **Completion criteria:** Include blocking-question state in `Stoppable` (and `OfflineStop::from_frame`), suppress
  `Ctrl+C` turn stops in `interrupt()` when either the shown frame or live state has a waiting blocking form, and add a
  test covering `Ctrl+C` arriving between withdrawal of a minimized blocking question and frame presentation, then after
  presentation. If this takes more than about 100 lines of diff (code, tests, and docs, not counting
  `TRIAGE_OUTCOMES.md`, the queue removal, or the changelog fragment), block and bring the item back to the user.

### From planning (2026-12-29)

- **Execution mode:** Explicit `no-workhorse` mode (stops `scode-galaxy-brain` if active).
- **Per-PR review gate:** Option 1 — a single fresh-context agent with the general charter on `opus` at `high` effort.
- **Release note:** `No release note needed.` (narrow sub-frame timing race in experimental direct agents; covered in
  the folded full list via its changelog fragment).

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** `TRIAGE_OUTCOMES.md` (`trailing-ctrl-cancel-turn-commands-blocking.md`),
  `review_feedback_queue/trailing-ctrl-cancel-turn-commands-blocking.md`, and the 2026-12-29 planning decisions above.
- **Binding repository constraints:**
  - `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` — `R-DBDAA` (`Escape`, `Ctrl+C`, and `Stop turn` act on the
    presented frame; while a blocking form waits, open or put away, and even alongside a permission request, `Ctrl+C`
    clears draft text and sends or arms no stop), `R-F8PMQ` (`Ctrl+C` draft clearing and prompt history).
  - `CONTRACT/direct-agents.md` — `R-ATSYP` (`Escape`/`Ctrl+C` stopping rules and offline warning), `R-YC4WY` (blocking
    vs. nonblocking forms), `R-N40W8` (permission request handling alongside an open turn).
  - `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` — `R-TS3VJ` ("Shown, not drawn"), `R-DT3YT`, `R-2TZ5M`.
  - `CONTRACT/helm-connection.md` — `R-G9KB0`, `R-YT23K` (input acts on the frame shown; named guards still hold).
  - `CONTRACT/harness-antigravity.md` — `R-7SXR6` (cancelling a turn can end running commands).
  - `CONTRACT/harness-codex.md` — `R-H7VBZ`, `R-ADNGT`.
  - `CONTRACT/keyboard-focus.md` — `R-Y35VV`.
  - `INTERNALS.md` — `R-48XTJ` (no per-harness branching in shared code).
- **Planner-proposed implementation choices (reviewed and settled for smallest coherent design):**
  - Extend the existing `Stoppable` snapshot carried by `escape_frame: ActionFrame<Stoppable, u64>` rather than adding a
    parallel `ActionFrame<bool, u64>` (which would duplicate capture, clear paths, and `OfflineStop` synchronization).
  - Put the `OfflineStop::from_frame` unit test inside a private `#[cfg(test)]` module in
    `crates/gui/farhelm-gui/src/direct_agent/view.rs` rather than in `tests/action_notes.rs` or `tests/questions.rs`, so
    `Stoppable` and `OfflineStop` remain private and no third test file is touched.
  - Exercise both before-redraw and after-dirty-redraw-without-presentation sequentially inside one GPUI regression test
    in `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs` so both halves of the fix
    (`!shown.blocking_question` and `Stoppable: PartialEq` frame invalidation) are pinned without padding the ~100-line
    diff gate.

### Existing mechanisms reused and smallest design

Reuse `Stoppable`, `OfflineStop::from_frame`, `ActionFrame<Stoppable, u64>` (`crates/gui/farhelm-gui/src/prompt.rs`),
and `DirectAgentView::blocking_question()` (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`).

1. **Production edits in `crates/gui/farhelm-gui/src/direct_agent/view.rs`:**
   - Add `blocking_question: bool` to `Stoppable`.
   - In `OfflineStop::from_frame`, compute `let turn = shown.turn.is_some() || shown.starting.is_some();` and
     `let interrupt = !shown.blocking_question && turn;`, keeping `escape` and `request_only` governed by `turn` (not
     `interrupt`) so offline `Escape` over a minimized blocking question — including alongside a permission request —
     behaves unchanged.
   - In `stoppable_drawn`, populate `blocking_question: self.blocking_question()`.
   - In `interrupt`, guard `self.stop_shown(&shown, StopKey::CtrlC, cx)` with `!shown.blocking_question` (retaining the
     live `self.blocking_question()` refusal check as well).
   - Keep `submit` / `prompt_frame`, `escape_shown`, and `stop_shown` untouched. Keep docstrings/comments local to the
     snapshot and offline-feedback mechanism, citing `R-DBDAA` and `R-TS3VJ`.
2. **Test edits:**
   - In `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs` (beside
     `escape_stops_a_turn_that_waits_on_a_form_and_ctrl_c_never_does`), add a GPUI regression test covering minimized
     blocking question -> mid-turn withdrawal without presentation -> `Ctrl+C` sends nothing (both before redraw and
     after a pre-key dirty redraw without presentation) -> `present()` -> `Ctrl+C` sends `stop(1)`.
   - In a private `#[cfg(test)]` module in `crates/gui/farhelm-gui/src/direct_agent/view.rs` (beside existing private
     test modules like `recall_tests`, `history_exit_tests`, `path_tests`), add a compact unit test checking
     `OfflineStop::from_frame` with `blocking_question: true` on an open/starting turn (including a case with
     `turn: Some(1)`, `blocking_question: true`, and `request: Some("r1".into())` asserting `interrupt == false`,
     `escape == true`, and `request_only == false`).
3. **Optional spec metadata:** Adding the new regression test name to `R-DBDAA`'s `enforced_by:` list in
   `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` is optional and only done if total diff stays comfortably
   within the ~100-line gate (if done, run `python3 -B scripts/spec-for check`). No rule text changes.
4. **Bookkeeping:** Triage archive/removal and `releasing/changelog.d/` fragment in the same PR.

### PR slicing

- **1 draft PR:** `plan/ctrl-c-cancel-turn-commands/01-suppress-stale-ctrl-c-stop`, per
  `review_feedback_queue/.agents/execute-outcomes.md` (one PR per triaged outcome).

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/test-authoring.md`, and the applicable
entries in `.agents/validation.md` (running slow builds/tests on boats or the SSH test worker when the slot's settings
give them, per `plans/.agents/outside-files.md`, "The maintainer's settings"):

- Targeted GPUI tests via `python3 scripts/record-test-run.py`:
  `cargo nextest run -p farhelm-gui --lib -E 'test(direct_agent::tests::questions::) | test(direct_agent::view::)'`
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter prepared in `docs/test-sleep-check.md`).
- `cargo fmt --all -- --check` and `cargo clippy -p farhelm-gui --all-targets -- -D warnings`.
- `python3 -B scripts/spec-for check` (if `enforced_by:` is edited) and `python3 releasing/check-changelog.py format`.

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing agent's
own model and effort with the following charter verbatim:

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

Supply the original request (`TRIAGE_OUTCOMES.md` entry), decisions, outline, current diff, and proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A new parser, installation registry,
recovery protocol, or compatibility layer can signal such a departure, and so can a new mechanism that does the job of
an existing one or a generalization the outline did not plan; these are examples, not a blacklist. A close
reuse-versus-duplication call that planning did not foresee is a routine fork under that boundary when every option
stays within the agreed scope: decide it after the reassessment and log it as `DECISION`. Repeated corrective reviews of
the same component also require reassessing its necessity before another repair round. Reuse an existing review or
delegation checkpoint that can answer this question rather than scheduling periodic swarms or reviewing every helper.
Apply the same decision boundary as `## Unattended fallback`. If you use same-model sub-agents, give them bounded units
within the outline; unapproved new mechanisms are outside their task, and if discovered mid-unit, the sub-agent leaves
that part unimplemented and reports the dependency back honestly rather than building it to satisfy completion.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by the GitHub repository `scode/farhelm`
(never by a hardcoded path). The checkout is the nearest Git worktree or jj workspace containing the session's working
directory (a `.git` file counts as well as a `.git` directory) — the innermost one, never falling back to an enclosing
checkout. A checkout matches `scode/farhelm` when any of its remotes points at `scode/farhelm`, compared as host, owner,
and repository name (SSH and HTTPS match, with or without `.git`).

Your first action is to confirm that the nearest checkout matches `scode/farhelm`. If it does not, stop before the
resume protocol, write nothing (including the working log), and report the mismatch. Every project file path in this
goal file is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after the checkout check, resolve the plan's working log by running
`cargo xtask records path plan/ctrl-c-cancel-turn-commands` (`plans/.agents/outside-files.md`, "Files outside the
repository"): the working log is `log.md` in the directory that command prints. Invoke the `agent-resumeable` skill with
that resolved path.

If `log.md` already exists (or open `plan/ctrl-c-cancel-turn-commands/*` PRs exist), read the entire log and resume
where the previous session left off, cross-checking the log against authoritative VCS and GitHub state per
`plans/.agents/executing.md`, "Executing one plan", step 7 (never inspecting an earlier holder's checkout or scratch
directory; handoff notes live in the record's `notes/`). If `log.md` does not exist and no open PRs exist, this is a
fresh start.

## Execution mode

This goal runs in explicit **no-workhorse** mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because `no-workhorse` was
  explicitly chosen during planning, if `scode-galaxy-brain` is already active when the run starts, this goal file is
  the maintainer's express instruction to stop it before doing dependent work.
- Same-model sub-agents at your own model and effort are allowed and worth considering when they will finish work sooner
  without costing quality; concurrent writers that might conflict can run in separate worktrees or jj workspaces whose
  results you merge back. You still own the `jjstack` stack and every PR.
- The per-PR review gate keeps the model and effort demanded in `## Review gate` (`opus` at `high` effort), and scope
  reassessment runs at your own model and effort.
- The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from any delegation ban and
  are never routed through galaxy-brain: the resume check, cold reads of a Blocked question or report, the whole-stack
  spec-compliance review (`.agents/spec-compliance-review.md`, `plans/.agents/executing.md`, step 11), and the final
  holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort
  via Antigravity when user-visible in-app wording changes; skipped here if no user-facing wording changes).
- Launch sub-agents natively when the required model is available as a native sub-agent type, or via
  `scode-harness-shellout` otherwise.

## PR discipline

- Manage the linear PR stack with the `jjstack` skill. Set up the base once per `plans/.agents/executing.md`, "Executing
  one plan", step 6 (`main@origin`, or this plan's own open `plan/ctrl-c-cancel-turn-commands/*` PRs on resume, never
  another plan's PRs). Stay on that base for the rest of the run: do not rebase onto `main@origin` mid-stack or before
  delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- Use bookmark `plan/ctrl-c-cancel-turn-commands/01-suppress-stale-ctrl-c-stop`.
- PRs stay drafts: never mark a PR ready and never merge.
- Restructure an existing PR in place rather than stacking a correction PR on top (including open PRs of this plan from
  an earlier run).
- Commit messages and PR titles/descriptions follow `AGENTS.md`, "Conventional Commits". Include the changelog fragment
  under `releasing/changelog.d/` in the same commit per `AGENTS.md`, "Changelog fragments" (and note any divergence from
  `## Release note` in the fragment's context paragraphs per `plans/.agents/executing.md`, step 8).
- Never edit anything under `plans/` (plan state moves only through `queue`).
- Do not edit user-facing docs pages under `website/src/content/docs/` (except `custom-agent-contract.md` when public
  custom-agent CLI contract changes) or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs
  pages"); leave a brief factual pointer note in `website/docs-notes.d/` only if a subtle gotcha would otherwise be
  missed from the diff and `CONTRACT/`.
- Follow `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", for `TRIAGE_OUTCOMES.md`,
  `TRIAGE_OUTCOMES_ARCHIVE.md`, and `review_feedback_queue/` bookkeeping in the same PR. (There are no `TODO.md` entries
  to remove.)

## Review gate

Before finishing the PR, delegate an independent review of its changes to a single fresh-context agent on **`opus` at
`high` effort** (no skill; not a swarm). Launch it natively when `opus` at `high` effort is available as a native
sub-agent type, or through `scode-harness-shellout` otherwise; do not hardcode a launch command.

Give the reviewer the repo root (filled in at run time), the commit range or bookmark to review, the acceptance criteria
and diff-size gate from this file, the full text of `.agents/test-authoring.md` verbatim (because this PR changes
tests), a private findings file in your scratch directory, and this charter verbatim:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every finding before moving on. Per `plans/.agents/executing.md`, "Executing one plan", step 8, do **not** run a
per-PR spec-compliance review; whole-stack spec-compliance review runs once before delivery at step 11.

## Resource watchdog

Right after the resume protocol and before the first delegation or workload launch, start the `scode-build-goal`
resource watchdog to monitor memory and disk for the rest of the run:

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Place the status file at `farhelm-plan-ctrl-c-cancel-turn-commands-watchdog.json` in the parent directory
  of the executing checkout (derived at run time per `scode-build-goal`, "Placing the files", never inside the
  `plan/ctrl-c-cancel-turn-commands` record directory).
- **Watched paths (`--path` to `sample`):** the root of the executing checkout, the user's home directory, the system
  temporary directory, the directory holding the status file, the executing session's own scratch directory, and any
  worktree or build directory later created on another filesystem (restart the sampler with it added; a missing path is
  measured at its nearest existing parent).
- **Interval and defaults:** 60 seconds; default alert levels (a filesystem under 5 GiB free — or under a quarter of its
  size for one smaller than 20 GiB — or under 10% free while also under 20 GiB; memory, including any cgroup limit,
  under 10% available while also under 4 GiB).
- **Claude Code:** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout. Keep
  the two in step: whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run
  `check`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample` with the same
  arguments, as two separate runs through `skillette-codex-wake-on-exit`, then run `check`. On an observer callback
  (exit 10), acknowledge and arm a fresh observer; after `STALE`, also stop the hung sampler via `wake-on-exit stop`,
  act on any alert in its `stdout.log`, arm a new sampler, and run `check`. A non-interactive `codex exec` session uses
  the fallback below.
- **Verification:** Before starting the real monitors in each session, prove the mechanism on fresh throwaway status
  files in your scratch directory with `--interval 5`: `--synthetic-alert` delivers `ALERT`, killing the sampler's `pid`
  from its status file reports an exit, and `--stall-after 2` with an observer armed first delivers `STALE` within two
  intervals of the missed sample. Stop the throwaway runs afterwards.
- **Acting on it:** An `ALERT` or `WORSE` line, or `check` reporting a shortage, stops new launches until you free space
  or memory you own (removing gated worktrees/caches, waiting for or killing a runaway delegate) and `check` passes
  again; if nothing you own can free enough, log a blocker and keep launches paused. A `STALE` or `ERROR` line, monitor
  exit, or failed `check` on heartbeat/readability pauses launches until monitoring is restored and `check` passes (stop
  any hung sampler first so two never write one status file; repeated immediate death or persistent unreadable source is
  logged as a blocker). Run `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback:** If the harness has neither notification mechanism or verification fails, log that, run `watchdog sample`
  as a plain background process, and rely on `check` before launches and at boundaries (never poll on a timer or
  lengthen the interval). Without `deno`, launches pause until `deno` is available.
- **Lifecycle:** Record monitor handles, status/watched paths, and delivery mechanism in `log.md`, and carry watchdog
  state in handoff notes. If the status file's heartbeat is already fresh at session start, stop the earlier session's
  monitors (by recorded handle or status-file `pid`) before starting yours, ignore callbacks from runs you did not arm,
  run `check` before the first launch, and stop your owned monitors when the goal is done.

## Decision logging

Log major design decisions in the `plan/ctrl-c-cancel-turn-commands` record's `log.md` as they happen, with a scannable
`DECISION` label and the alternatives considered, so the maintainer can inspect and revisit them later.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct question, no harness question
prompt, no confirmation request, and no menu of optional next steps (`plans/AGENTS.md`, "Unattended means no
questions"). Every fork goes one of two ways:

- **Routine implementation forks within agreed scope:** choose the option that best fits this goal, `## Decisions`, and
  the specs; log consequential choices as `DECISION` with alternatives considered; and continue. Remove unnecessary
  planner-invented machinery when the requested behavior and repository constraints still hold.
- **Blocking decisions:** any material scope expansion, weakened guarantee, omitted required behavior, exceeding the
  ~100-line diff gate from `TRIAGE_OUTCOMES.md`, or any unlisted rule change that needs the maintainer
  (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block per `plans/.agents/executing.md`,
  "Executing one plan", step 10 (push consistent work, write and cold-read the Blocked question per
  `plans/.agents/maintainer-writing.md`, run `queue block`, and close). Things to know and optional follow-ups go in the
  delivery report as statements, never as questions or blocks.

## Done criterion

The goal is achieved when the draft PR (`plan/ctrl-c-cancel-turn-commands/01-suppress-stale-ctrl-c-stop`) exists on
GitHub as an open draft PR (not marked ready and not merged), passes its `opus` `high` review gate and required checks,
satisfies the ~100-line diff gate and all acceptance criteria, and satisfies the latest `## Decisions` entry if any.
Running step 11's whole-stack spec-compliance review (and user-facing text review if any user-visible wording changed)
and delivering the report are the executor's closing steps per `plans/.agents/executing.md`, "Executing one plan", step
11, not part of the goal.

## Spec compliance

### Planning routing commands

- **Paths (1 shard):**
  `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs`
- **Product parts (1 shard each, all routed by the paths command):**
  - `python3 -B scripts/spec-for --part direct-agents`
  - `python3 -B scripts/spec-for --part harness-antigravity`
  - `python3 -B scripts/spec-for --part helm-connection`
- **Structural check:**
  `python3 -B scripts/spec-for check --warnings crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs --list-open-questions`
  (0 errors, 0 warnings on touched paths, 0 open questions).

### Must honor

- `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, `R-DBDAA`: `Ctrl+C` and `Escape` act only on what the
  presented frame showed (`Stoppable`); `Ctrl+C` clears draft text first and sends or arms no stop while a blocking form
  waits (shown or live, open or put away, even with a permission request); `Escape` still stops the turn over a
  minimized blocking form; and `OfflineStop` matches each key's presented-frame meaning (with `request_only` remaining
  governed by an open/starting turn rather than `interrupt`).
- `CONTRACT/direct-agents.md`, `R-ATSYP`: While a blocking form waits (open or put away), `Ctrl+C` clears draft text and
  otherwise does nothing (live or offline), whereas a nonblocking form leaves `Ctrl+C` and `Escape` unchanged and
  `Ctrl+C` stops the turn once the post-withdrawal frame is presented.
- `CONTRACT/direct-agents.md`, `R-YC4WY`: Nonblocking forms never trigger the blocking-form `Ctrl+C` suppression;
  `Stop turn` and `Escape` continue to work as specified for blocking forms.
- `CONTRACT/direct-agents.md`, `R-N40W8`: Coexisting permission requests keep their existing approval-card and
  offline-`Escape` handling (`request_only` stays `false` when a turn is open alongside a blocking form and permission
  request).
- `CONTRACT/harness-antigravity.md`, `R-7SXR6`: Prevent unintended `Ctrl+C` turn cancellation (which would end carried
  commands) while preserving intentional cancellation after presentation.
- `CONTRACT/harness-codex.md`, `R-H7VBZ`, `R-ADNGT`: Preserve uniform blocking-form `Ctrl+C` suppression and intentional
  turn/steer stops on Codex (Farhelm).
- `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `R-TS3VJ`, `R-DT3YT`, `R-2TZ5M`: Capture `blocking_question` in
  `Stoppable` so a dirty redraw after withdrawal mints a fresh unpresented `ShownAction` (`shown() == None`) until
  `when_shown` fires, and retain live `self.blocking_question()` refusal in `interrupt()`.
- `CONTRACT/helm-connection.md`, `R-G9KB0`, `R-YT23K`: `Ctrl+C` acts only on the presented frame's preconditions and
  honors the named blocking-form guard against early input.
- `CONTRACT/keyboard-focus.md`, `R-Y35VV`: Preserve editor, form, dictation, and permission-answer key routing.
- `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, `R-F8PMQ`: Preserve `Ctrl+C` draft clearing and prompt-history
  retention ahead of the blocking-form check.
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-HCKBW`, `R-FW5K0`: Preserve wire stop target semantics
  and blocking-vs-nonblocking form semantics.
- `INTERNALS.md`, `R-48XTJ`: No per-harness branching in `DirectAgentView`.
- `crates/INTERNALS.md`, `R-WKWRY`, and `crates/gui/farhelm-gui/INTERNALS.md`, `R-T7BJX`, `R-HSMRA`: Keep clippy clean
  and test with deterministic GPUI frame presentation.

### Must change

None. `R-DBDAA` and `R-ATSYP` already state the required behavior verbatim. (Optionally appending the new regression
test name to `R-DBDAA`'s `enforced_by:` list changes no rule text and is gated on staying well inside the ~100-line
budget.)

### Planning checklist of concerns

- **Root `INTERNALS.md` triggers:**
  - `R-3BX7G` (supervisor wire): No — purely GUI-local `Stoppable`/`OfflineStop` snapshot state.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): No.
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  1. Older/newer component wire/persisted format/default/snapshot fixture: No.
  2. Surviving restart of helm, supervisor, or desktop app / running session across update: No.
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: **Yes** — closes a sub-frame timing
     gap on `Ctrl+C` cancelling a direct-agent turn and its running commands. Contracts opened:
     `CONTRACT/direct-agents.md` (`R-ATSYP`, `R-YC4WY`, `R-N40W8`), `CONTRACT/harness-antigravity.md` (`R-7SXR6`),
     `CONTRACT/harness-codex.md` (`R-H7VBZ`, `R-ADNGT`), `CONTRACT/helm-connection.md` (`R-G9KB0`, `R-YT23K`),
     `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-TS3VJ`, `R-DT3YT`, `R-2TZ5M`), and
     `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-DBDAA`). All are routed by `direct_agent`'s manifest.
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Not applicable to modal locking
  — `Ctrl+C` is a synchronous local shortcut reading `ActionFrame<Stoppable, u64>` and strictly narrowing when a stale
  key press can act across an unpresented frame change.

### Execution-time review and repeat rule

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11, and follow `.agents/spec-compliance-review.md`, "Repeating a review", for any follow-up edits. Any rule change
not listed above that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a
block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
