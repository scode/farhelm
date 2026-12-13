# Keep ACP prompt echo and turn-start adjacent on the viewer stream

## Checkout and resume protocol

This goal runs inside the checkout the executing session runs in, verified as a checkout of `scode/farhelm` on GitHub
(nearest Git worktree or jj workspace containing the working directory; a `.git` file counts; compare remotes by host,
owner, and repo ignoring a trailing `.git`; root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Never try an
enclosing checkout. If the nearest checkout is not `scode/farhelm`, stop before creating or writing anything (including
the working log) and report that the goal must be started from a Farhelm checkout. Every repository file path below is
relative to the checkout root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md` steps 1–12. Right after winning the claim, resolve the plan's
working log path as `log.md` in the directory printed by `cargo xtask records path plan/acp-viewer-step-order`
(`plans/.agents/outside-files.md`), and invoke the `agent-resumeable` skill with that absolute path. If `log.md` already
exists or open `plan/acp-viewer-step-order/*` PRs exist, read the entire log, `notes/`, open PRs, and any `## Decisions`
entries, reconcile against GitHub and VCS state, and run the step 7 resume check before continuing; otherwise start
fresh. Any `## Decisions` entry in this file wins over anything in the body it contradicts.

## Execution mode and sub-agents

This goal runs in explicit **no-workhorse mode**. Do not send any unit of your own decomposition to a weaker model or
lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point;
if galaxy-brain is already active, stop it immediately.

Same-model sub-agents at your own model and effort are allowed at your judgment when they finish work sooner without
costing quality (using separate worktrees or jj workspaces if concurrent writers would collide, with you owning the
`jjstack` stack and every PR). The mandatory sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires"
(resume check, cold reads of Blocked questions and reports, and spec-compliance reviews) are exempt from any
no-delegation constraint and run as fresh-context, read-only native sub-agents on your own model.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build, start the `scode-build-goal` skill's Deno
watchdog (`scripts/watchdog` resolved via `realpath` from the `scode-build-goal` skill directory). Put its status file
at `farhelm-plan-acp-viewer-step-order-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files"), never inside the `plan/acp-viewer-step-order` record directory. Watch the
executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status file, your scratch directory, and any
other filesystem used for worktrees or build outputs, at a 60-second interval with default alert thresholds. Verify the
delivery mechanism on throwaway status files in scratch space (`--interval 5`, `--synthetic-alert`, killed `pid`,
`--stall-after 2`) before arming the real observer and sampler (Claude Code Monitor, Codex
`skillette-codex-wake-on-exit`, or plain background fallback per `scode-build-goal`). Run `watchdog check` before new
workload launches and at natural boundaries, act immediately on `ALERT`/`WORSE`/`STALE`/`ERROR`, record handles in the
working log, and stop your owned monitors when closing.

## Goal and acceptance criteria

Prevent per-viewer refusal warnings from splitting events emitted in one synchronous `DirectAgent` runtime step on the
supervisor's viewer stream, closing the race where a refusal warning lands between `UserPrompt` and `TurnStarted` (which
causes the desktop app to drop an early startup Escape/Ctrl+C or strand a held startup prompt as waiting).

Acceptance criteria:

- `SharedState::viewers` broadcasts each synchronous runtime step's fresh events as one immutable batch
  (`Arc<[DirectAgentOutput]>`), and `DirectSender::stream` sends every event in a received batch sequentially before
  returning to `tokio::select!` with `self.refusals.recv()`.
- Wire framing on the direct-agent data channel stays byte-identical: each `DirectAgentOutput` is still encoded and
  written as its own `Frame::data(channel, bytes)` frame.
- `DirectSender::run` shutdown teardown still interrupts promptly even if backpressured mid-batch.
- Deterministic tests prove a waiting refusal warning never lands between `UserPrompt` and `TurnStarted` (nor splits
  `UserPrompt` + `TurnStarted` + deferred `PhaseChanged { Ready }` or mid-turn `TurnFinished` + `UserPrompt` +
  `TurnStarted`), including under repeated trials and channel backpressure, and prove mid-batch shutdown interruption.
- `crates/farhelm-supervisor/src/service/CONTRACT.md` adds the three under-declared product parts found by the planning
  spec review (`session-creation`, `agent-cli-environments`, `terminal-tabs`) to `implements`, passing
  `python3 -B scripts/spec-for check`.
- Bookkeeping completed in the same PR: remove `review_feedback_queue/trailing-startup-prompt-order.md` and its entry in
  `review_feedback_queue/INDEX.md`, graduate the matching entry in `TRIAGE_OUTCOMES.md` to `TRIAGE_OUTCOMES_ARCHIVE.md`
  (`review_feedback_queue/AGENTS.md`, "Lifecycle"), remove the `TODO.md` entry, and leave a changelog fragment under
  `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments").

## Decisions already made

- **Fix shape (settled by maintainer triage in `TRIAGE_OUTCOMES.md`, 2026-12-12, `Outcome: fix code`, actual-complexity
  gate):** Deliver each synchronous runtime step's fresh events as one atomic batch to `DirectSender` so
  `DirectSender::stream` sends all events of a step before polling `self.refusals.recv()`. Do not use `biased;` select
  alone or special-case `UserPrompt` with `try_recv()` (neither closes the multi-threaded race against
  `runtime::publish`, and awaiting `TurnStarted` would deadlock on `session/load` replays).
- **Review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter.
- **Release note:** `No release note needed.`

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled triage:** Keep `UserPrompt` and `TurnStarted` adjacent on the direct-agent viewer stream by
  bundling each synchronous step's events so refusal warnings never interleave (`TODO.md`, "Keep ACP prompt echo and
  turn-start adjacent on the viewer stream"; `TRIAGE_OUTCOMES.md` entry for `trailing-startup-prompt-order.md`).
- **Binding repository constraints:** `R-6A50T` (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), `R-ZE9PQ`,
  `R-HCKBW`, `R-S4ME6` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-05KGH`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), `R-1RGP7` (`crates/farhelm-proto/CONTRACT.md`),
  `R-W3HK1`, `R-4DZA6`, `R-9Z1BY`, `R-G31KT`, `R-S6GA7`, `R-48XTJ`, `R-WKWRY`.
- **Planner-proposed implementation choices:** Use `pub(crate) type DirectEventBatch = Arc<[DirectAgentOutput]>` on
  `SharedState::viewers` (reusing `Core::fresh`/`take_fresh()` and `broadcast::channel(VIEWER_BACKLOG)` without cloning
  individual events per viewer); keep per-viewer `refusals` separate from `SharedState::viewers` and keep `DirectSender`
  separate from `GridStream`.

### Stack outline (1 PR)

**PR 01 (`plan/acp-viewer-step-order/01-batch-viewer-steps`) — Batch synchronous direct-agent steps on the viewer
stream**

1. In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`:
   - Define `pub(crate) type DirectEventBatch = Arc<[DirectAgentOutput]>` and switch `SharedState::viewers` to
     `broadcast::Sender<DirectEventBatch>`.
   - Update `publish()` to send `Arc::from(fresh)` when `core.take_fresh()` is non-empty, and update `VIEWER_BACKLOG`'s
     comment (now counting steps/batches).
   - Update `DirectAgentHandle::attach()` and runtime unit test helpers in
     `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs` to flatten received batches.
2. In `crates/farhelm-supervisor/src/service/direct_stream.rs` and `crates/farhelm-supervisor/src/service/handlers.rs`:
   - Plumb `broadcast::Receiver<DirectEventBatch>` through `AttachTarget::Direct` into `DirectSender`.
   - In `DirectSender::stream`, send every event in `batch.iter()` via `self.send(event).await` before looping back to
     `tokio::select!` with `self.refusals.recv()`. Do not add redundant shutdown checks inside the batch loop
     (`DirectSender::run`'s outer `select!` already cancels mid-batch). Remove any now-obsolete
     `#[allow(clippy::large_enum_variant)]` on `Next` (`R-WKWRY`).
   - Add deterministic tests in `crates/farhelm-supervisor/src/service/direct_stream.rs` (reusing existing `service`
     test seams without inventing a new wrapper type) proving queued refusal warnings never split
     `[UserPrompt, TurnStarted]`, `[UserPrompt, TurnStarted, PhaseChanged { Ready }]`, or
     `[TurnFinished, UserPrompt, TurnStarted]` across repeated trials and backpressure, and proving shutdown cancels
     mid-batch.
3. Manifest fix (`fix in this work` from planning spec review): add `"session-creation"`, `"agent-cli-environments"`,
   and `"terminal-tabs"` to `implements` in `crates/farhelm-supervisor/src/service/CONTRACT.md`.
4. Bookkeeping: remove `review_feedback_queue/trailing-startup-prompt-order.md` and its `review_feedback_queue/INDEX.md`
   line, graduate the `TRIAGE_OUTCOMES.md` entry to `TRIAGE_OUTCOMES_ARCHIVE.md`, remove the `TODO.md` entry, and add a
   changelog fragment under `releasing/changelog.d/`.

## Scope reassessment

Before implementing a substantial departure from the outline — or after repeated corrective reviews of the same
component — run a fresh-context sub-agent at your own model and effort with the original request, decisions, outline,
current diff, and proposed departure, using this charter verbatim:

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

## Stack, PR discipline, and validation

- Base the stack on `main@origin` (or the plan's own open PRs on resume, never another plan's PRs) using the `jjstack`
  skill. Bookmark format: `plan/acp-viewer-step-order/<nn>-<short-name>`.
- Keep PRs as drafts; never mark ready and never merge. Restructure commits instead of stacking fixups on top. Never
  edit files under `plans/`.
- Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation"), `.agents/validation.md`,
  `.agents/test-evidence.md`, and `.agents/test-authoring.md` (run `python3 -B scripts/spec-for check` because
  `service/CONTRACT.md` changes, and run the test-sleep checker for Rust test changes).

## Review gate

Before finishing each PR, launch a single fresh-context **Opus 5.5** agent at **high** effort (natively or via
`scode-harness-shellout`, honoring Opus 5.5 high as an explicit demand). Supply the checkout root, the commit range or
bookmark, the acceptance criteria, and a findings file path in your scratch directory, with this charter: review the
PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against acceptance
criteria), design (whether the change fits the codebase and goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to the named file, most severe first, with file, quoted code, what is wrong,
and the smallest fix; edit nothing and touch no VCS state. Address every valid finding before moving on.

## Decision logging and unattended fallback

Log every major design choice in the working log with a scannable `DECISION` label and the alternatives considered.

Never ask the maintainer anything in conversation — no harness question tools, no approval prompts, no optional
follow-up questions, and no turn ending waiting for confirmation (`plans/AGENTS.md`, "Unattended means no questions").
Resolve routine implementation forks within the agreed scope and log them as `DECISION`. Any decision only the
maintainer can make (including a material scope expansion, weakened guarantee, or an unlisted rule change that needs the
maintainer) is a block per `plans/.agents/executing.md` step 10. Things the maintainer should know and possible
follow-ups go into the closing report.

## Done criterion

The goal is achieved when every PR in the stack exists as a draft PR on GitHub, has passed its Opus 5.5 high review gate
and required spec-compliance reviews, covers all acceptance criteria and bookkeeping removals, and satisfies the latest
`## Decisions` entry (if any). Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step
11), not part of this goal.

## Spec compliance

Reviewed at planning across 2 shards (`crates/farhelm-supervisor/src/service/direct_stream.rs`,
`crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `crates/farhelm-supervisor/src/service/handlers.rs`) plus
`--part direct-agents`.

### Must honor

- `R-6A50T`, `R-W3HK1`, `R-MG4R6` (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`): Keep `UserPrompt` directly
  followed by `TurnStarted` (and startup-step prompts ahead of `PhaseChanged { Ready }`), one `t`-tagged JSON
  `DirectAgentOutput` per `Frame::data` frame, protocol-neutral and live-only phase changes.
- `R-ZE9PQ`, `R-HCKBW`, `R-S4ME6`, `R-BWGME` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) and `R-05KGH`,
  `R-CR9TC` (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): Keep snapshot + subscriber pairing atomic under
  one lock, detach on lag or viewer-resetting transitions, keep mid-turn prompt steps adjacent, keep input delivery
  under the attachments lock, and keep batching protocol-neutral.
- `R-1RGP7`, `R-0V1J5`, `R-K81QC`, `R-SC433` (`crates/farhelm-proto/CONTRACT.md`): Never drop agent events for
  backpressure; keep per-frame pause/resume and bounded droppable per-viewer refusal warnings.
- `R-4DZA6`, `R-9Z1BY`, `R-G31KT` (`crates/farhelm-helm/src/sessions/CONTRACT.md`): Preserve per-frame pause parking and
  stall-deadline enforcement mid-batch.
- `R-CQ5K5`, `R-FA3JX`, `R-25MYT`, `R-X59H1`, `R-7VNHE` (`CONTRACT/terminal-core.md`), `R-6BWN3`
  (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`), `R-7GRHV`
  (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`), `R-HECB1`, `R-JS9B1`, `R-N7GHQ`, `R-R9RPJ`, `R-NX4XQ`, `R-T7TZV`,
  `R-PG6P2`, `R-0STE1`, `R-ATSYP`, `R-QHC43`, `R-7SXR6`, `R-JE2Q9`, `R-A70GF`, `R-48NJ4`, `R-F20D9`, `R-48XTJ`,
  `R-S6GA7`, `R-SDPP7`, `R-0GZCQ`, `R-WKWRY`.

### Must change

None (no rule text changes). Carry the manifest-honesty edit to `crates/farhelm-supervisor/src/service/CONTRACT.md`
(`implements` adds `"session-creation"`, `"agent-cli-environments"`, `"terminal-tabs"`) in PR 01.

### Planning checklist of concerns

- **R-3BX7G (supervisor wire):** Yes (live stream ordering only; no format or version change). Opened
  `crates/farhelm-proto/CONTRACT.md` and `crates/farhelm-proto/src/direct_agent/CONTRACT.md`.
- **R-6D400 (terminal/agent host wire):** No.
- **R-RDJKN (release site/web):** No.
- **R-ZM4W8 (persisted state):** No.
- **R-QMPWJ (running sessions):** No.
- **R-C5698 (installer/updater layout):** No.
- **Path-independent concerns:** Wire ordering only (yes, inspected proto/direct-agent contracts above); restart
  survival (no); installer/updater/release site (no); agent CLI/terminal output (no);
  outbound/credentials/trust/destructive (no); per-harness/per-provider branching outside map (no).

Execution MUST run the spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11) on PR 01 (because it edits
`crates/farhelm-supervisor/src/service/CONTRACT.md`) and on the full stack before delivery. Any rule change not listed
above, if it needs the maintainer, is a block.

## Release note

No release note needed.
