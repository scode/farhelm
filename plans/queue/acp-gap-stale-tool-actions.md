# Add Unified ACP Lost-Tool-State Guard on Output Gaps (Checkpoint Format 7)

Retire pre-gap running tool calls in AcpDriver::on_gap, introduce Option<ToolStateLoss> on AcpState persisted via
checkpoint format 7, and update R-2G0T3, R-AE47K, and R-5B6V2.

## Goal

Execute the recorded triage outcome `## trailing-acp-gap-keeps-stale-tool-actions.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/acp-gap-stale-tool-actions/01-acp-gap-tool-state-guard`, and draft PR on
`scode/farhelm`.

**Dependency:** This plan runs after `acp-duplicate-call-id-isolation.md`, `acp-malformed-tool-call-field-parse.md`
lands on `main` (also declared in `plans/queue/INDEX.md`).

`AcpDriver::on_gap` currently leaves pre-gap running `CallRef`s and their `CallAction`s intact and does not guard
against unknown calls started inside the gap. Per Q6, the planning review (dropping redundant per-call epochs), and the
maintainer's planning-page confirmations (persisting via checkpoint format 7 and preserving the guard across
`TurnEnd::Superseded` and idle `Phase::Ready` gaps): introduce a single `tool_state_lost: Option<ToolStateLoss>` (3 unit
variants: `Gap`, `DroppedNotification`, `EvictedRunning`) on `AcpState` with zero changes to `CallRef`, retire pre-gap
running calls in `on_gap` (emitting undated `ToolCallFinished { Cancelled }` so drawers do not stick open under
`R-F20D9`/`R-MG4R6`), bump checkpoint format 6 -> 7 with `v7/` golden fixtures, and update `R-2G0T3`, `R-AE47K`, and
`R-5B6V2`.

### Acceptance criteria

- Add `tool_state_lost: Option<ToolStateLoss>` (3 unit variants: `Gap`, `DroppedNotification`, `EvictedRunning`; kept
  separate from `Turn::uncertain` because `Turn::uncertain` governs turn continuity/timing while `tool_state_lost`
  governs permission admission) on `AcpState` in `crates/farhelm-supervisor/src/direct_agent/acp.rs` — with ZERO new
  fields on `CallRef`.
- In `AcpDriver::on_gap`, retire pre-gap running calls
  (`call.running = false; call.action = None; call.unshowable = false;`, emitting undated
  `ToolCallFinished { outcome: Cancelled, finished_at_ms: None }` so pre-gap drawers close cleanly under
  `R-F20D9`/`R-MG4R6` and post-gap `tool_call` mints a new stream `id` under `R-5B6V2`) and set
  `self.state.tool_state_lost = Some(ToolStateLoss::Gap)`.
- In `AcpDriver::on_request`, when `running.is_none() && self.state.tool_state_lost.is_some()` (covering both a request
  whose `toolCallId` is not currently tracked as running and a request with no `toolCallId`, since `fresh` is false when
  `key.is_none()`), cancel immediately with a warning naming the loss cause. Calls freshly started after the loss by
  `tool_call` enter `self.state.calls` with `running = true` and `action = Some(...)` (`running.is_some()`) and proceed
  normally.
- Clear `self.state.tool_state_lost = None` ONLY when the agent answers the open turn's prompt (`on_response`'s
  `Call::Prompt` arm, after its check that the answer is for the open turn, for a result and an error alike) or on
  `/clear` (`new_conversation_opened`, once the new ID is accepted). Never clear it in `end_turn`: a cancel of an
  uncertain turn also ends it with `TurnEnd::Over`, but the agent may not have read the cancel yet and can still ask for
  permission. So the guard survives that cancel and `TurnEnd::Superseded`, including `on_gap`'s immediate `send_queued`
  (`R-S4ME6`). An answer to a turn already ended here is ignored, as today, so a later turn's answer clears the guard.
  When triggered while `Phase::Ready` with `turn.is_none()`, keep it active until a later turn's answer or `/clear`.
- After adopting formats 1–6, treat an open turn marked `uncertain` as an output gap: retire the running calls and set
  `tool_state_lost = Some(ToolStateLoss::Gap)` as `on_gap` does, and drop the kept action (`PermissionWait::details`) of
  every request waiting there, so that each can only be refused, with one warning saying why.
- Bump direct-agent checkpoint format 6 -> 7 (`FORMAT_V7` in
  `crates/farhelm-supervisor/src/direct_agent/checkpoint.rs`): persist `AcpState.tool_state_lost`, refuse
  `tool_state_lost` in raw JSON under formats 1–6 (even when `null`, `R-HADPJ`), keep formats 1–6 readable adopting
  `tool_state_lost = None` unless the open turn is uncertain (above), add
  `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/*.blob` and `*.view.json` golden fixtures, claim
  them via `[[owns]]` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, and add golden adoption tests.
- Update `R-2G0T3` and `R-AE47K` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) and `R-5B6V2` and `R-MG4R6`
  (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`) with the exact wording recorded under `## Spec compliance`, plus
  `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` and `spec-lore/crates/farhelm-proto/HISTORY.md`
  (`R-SMCM7`).
- Add unit/checkpoint/adoption tests covering post-gap cancellation (including a post-gap permission request with no
  `toolCallId`), fresh post-gap `tool_call` minting a new ID and proceeding, `TurnEnd::Superseded` preservation,
  idle-gap persistence until the next turn's answer, pre-gap drawer cancellation, format 7 goldens, format 1–6 rejection
  of `tool_state_lost`, and mid-turn supervisor re-adoption preserving the guard. Also cover the guard ending with a
  result and with an error; a request arriving after the user cancelled an uncertain turn being cancelled, with the
  guard lasting until the next turn is answered; and a format 6 state with an open turn, uncertain and not. When
  uncertain, a new request is cancelled, and one already waiting offers only its refusal, with one warning and none
  again after the next adoption; one that already had no details gets no second warning. When not uncertain, both work
  as today. The existing test `no_step_sends_more_than_the_declared_bound` asks, after a gap, about a call that never
  started, which the guard now cancels: start that call after the gap, with the title its requests give, and keep the
  test's counts and bounds.
- Remove `review_feedback_queue/trailing-acp-gap-keeps-stale-tool-actions.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-acp-gap-keeps-stale-tool-actions.md` entry from `TRIAGE_OUTCOMES.md` to the end of
  `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the same PR
  (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-acp-gap-keeps-stale-tool-actions.md` (Q6, `fix spec+code`).
- Planning-page decisions (2026-12-22): Maintainer confirmed (1) persisting `tool_state_lost` via checkpoint format 6 ->
  7 (`R-AE47K`), and (2) that the `R-2G0T3` guard survives `TurnEnd::Superseded` and idle `Phase::Ready` losses.
- The guard also protects two more cases (2026-12-22, second planning page): it ends only when the agent answers the
  turn or on `/clear`, never at the user's cancel; and an uncertain open turn in a checkpoint of formats 1–6 counts as
  an output gap whose waiting requests can only be refused. The maintainer approved the `R-2G0T3` and `R-AE47K` wording
  for both.
- Measured on 2026-12-22 with Antigravity 1.6.2 through Farhelm's supervisor: in two turns it made three permission
  requests (a command, a read and a file edit), each after it had reported the tool call with the same ID, so the guard
  should seldom cancel a harmless request, though three requests are a small sample.
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-AE47K`, `R-HADPJ`, `R-PS4ZX`, `R-S4ME6`, `R-2G0T3`) &
  `INTERNALS.md` (`R-FTVTY`): frozen driver struct (`deny_unknown_fields`), raw-JSON presence checks on formats 1–6,
  immutable `v1/`–`v6/` goldens, `[[owns]]` claims on `v7/` goldens.
- `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-5B6V2`, `R-MG4R6`) &
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-F20D9`): synthetic cancellation omits `finished_at_ms`.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Per planning review, drop per-call `loss_epoch`/`started_epoch` entirely in favor of one `Option<ToolStateLoss>` on
  `AcpState` + existing `CallRef::action = None`, so format 7 adds only one optional top-level field on `AcpState` and
  zero fields on `CallRef`.
- Keep `tool_state_lost` separate from `Turn::uncertain` so follow-up plans (`acp-overlong-tool-call-guard.md`,
  `acp-max-open-tools-eviction-guard.md`) can set `tool_state_lost` without breaking turn continuity or withdrawing
  pending permissions.
- Handle the older checkpoints in `on_restored`, when the open turn is `uncertain` and `tool_state_lost` is `None`. That
  needs no format number there: under format 7 an uncertain open turn always has the guard set, since only `on_gap`
  marks a turn uncertain and only that turn's answer, a later turn's, or `/clear` clears the guard. Retiring also covers
  calls that started after the gap, which the older state can't tell apart.
- Reuse the refuse-only path of requests adopted without details (`permission_request`, `R-2G0T3`). A restore can only
  report to viewers, so it can't cancel them. `unkept_request_notice`'s words ("saved a waiting permission request
  without the details") aren't true of these requests and stay for formats 1 and 2. Give these their own, for example
  "some of the agent's output was lost before Farhelm was updated, so Farhelm cannot rely on the details of a waiting
  permission request and does not show them", with the same two endings.

## Implementation outline

Introduce `ToolStateLoss` and `AcpState.tool_state_lost: Option<ToolStateLoss>` in
`crates/farhelm-supervisor/src/direct_agent/acp.rs`, retire pre-gap running calls with undated
`ToolCallFinished { Cancelled }` in `on_gap`, check `running.is_none() && tool_state_lost.is_some()` in `on_request`,
clear only in `on_response` when the agent answers the open turn, or on `/clear`, treat an uncertain open turn adopted
from formats 1–6 as a gap in `on_restored`, bump checkpoint format to `FORMAT_V7` in `checkpoint.rs` with `v7/`
goldens + `[[owns]]`, update `R-2G0T3`, `R-AE47K`, `R-5B6V2`, `R-MG4R6` + `HISTORY.md`, and add full unit + golden
adoption tests.

### Planned paths

- `crates/farhelm-supervisor/src/direct_agent/acp.rs`
- `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs`
- `crates/farhelm-supervisor/src/direct_agent/checkpoint.rs`
- `crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs`
- `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs`
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`
- `crates/farhelm-proto/src/direct_agent/CONTRACT.md`
- `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/`
- `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`
- `spec-lore/crates/farhelm-proto/HISTORY.md`

### Planned PR

1. **`plan/acp-gap-stale-tool-actions/01-acp-gap-tool-state-guard`** — implements
   `## trailing-acp-gap-keeps-stale-tool-actions.md` (`fix spec+code`), including any listed spec/manifest/history
   updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and
   changelog fragment (if required).

### Validation

- Run targeted tests in `farhelm-supervisor` (`direct_agent::acp::tests`, `direct_agent::checkpoint::tests`,
  `direct_agent::runtime::tests`) via `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py` and `python3 -B scripts/spec-for check`.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new parser, persistence layer,
recovery protocol, compatibility layer, duplicated mechanism, or unplanned generalization), run a fresh-context review
at the executing session's own model and effort with this exact charter:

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

Supply the original triage outcome, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and what simpler alternative was ruled out). Resolve routine forks within agreed scope
after reassessment and log them as `DECISION`; block under Unattended fallback if the departure expands scope, weakens a
guarantee, or omits required behavior. Also reassess necessity before launching a repeated corrective review of the same
component. If delegating a bounded unit to a same-model sub-agent and it discovers an unplanned mechanism, it must stop
that part and report back honestly rather than inventing unapproved machinery.

## Execution protocol

### Checkout check

This goal runs inside a checkout of `scode/farhelm` (the checkout the executing session runs in). Confirm first that the
nearest Git worktree or jj workspace containing the working directory has a remote pointing at `scode/farhelm`
(comparing host, owner, and name; never fall back to an enclosing checkout). If it does not, stop immediately before the
resume protocol, write nothing (not even a log), and report the mismatch. Every repository file path in this goal is
relative to that checkout's root.

### Resume protocol

Immediately after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/acp-gap-stale-tool-actions` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/acp-gap-stale-tool-actions/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
`plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
anything; otherwise start fresh.

### Execution mode

Run in **no-workhorse mode**:

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than the executing
  session's own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when the run starts, this goal file is the maintainer's explicit instruction to stop it.
- Same-model sub-agents at the executing session's own model and effort are allowed at the executor's judgment (using
  separate worktrees or jj workspaces if concurrent writers would otherwise conflict); the executing session owns the
  `jjstack` stack and PR.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" — the resume check, the spec-compliance
  review (at the executing session's model), cold reads of Blocked questions and reports, and (when user-visible in-app
  text changes) the step-11 holistic user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) — are
  mandatory and exempt from any delegation restriction, and are never routed through galaxy-brain.

### Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's Deno resource watchdog
(`scripts/watchdog` next to the `scode-build-goal` skill, resolved with `realpath` at run time). Put its status file at
`farhelm-plan-acp-gap-stale-tool-actions-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the `plan/acp-gap-stale-tool-actions` record directory). Watch
the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the executing
session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second interval
with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor pair, Codex's
`skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run `watchdog check` before
launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal` requires; and stop owned
monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/acp-gap-stale-tool-actions/01-acp-gap-tool-state-guard`. Keep the PR a
draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on
top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/acp-gap-stale-tool-actions` and `executor` records first (`plans/.agents/outside-files.md`, "When records are
pushed").

### Review gate

Before finishing the PR (and before launching the step-8/step-11 spec-compliance review so code-review fixes do not
invalidate it), delegate a fresh-context review of the PR to a single agent on **opus high** (launched natively when
available or via `$scode-harness-shellout`, never hardcoding a shell command here) using this exact charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file in the executor's
> scratch directory, most severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit
> nothing and touch no VCS state.

Supply the full charter, the executing checkout root, the commit range or bookmark, and the scratch file path for
findings (plus the full text of `.agents/test-authoring.md` verbatim whenever the PR changes tests or fixtures, per
`AGENTS.md`, "Tests and validation"); address every valid finding before proceeding.

### Decision logging

Record consequential implementation choices in `plan/acp-gap-stale-tool-actions`'s `log.md` with a scannable `DECISION`
label and the alternatives considered.

### Unattended fallback

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no question tool, no approval prompt, no optional follow-up offer, and no turn waiting for a reply.
Resolve routine implementation forks within agreed scope and log them as `DECISION`. If a decision only the maintainer
can make arises — a material scope expansion, weakened guarantee, omitted required behavior, exceeded size gate, or
unapproved maintainer-gated rule change (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") — push
consistent work, write the Blocked question per `plans/.agents/maintainer-writing.md`, have a fresh-context sub-agent
cold-read it, push records, run `queue block`, and close (`plans/.agents/executing.md`, step 10). Put things the
maintainer should know and non-blocking follow-ups into the delivery report as statements.

### Done criterion

The goal is achieved when draft PR `plan/acp-gap-stale-tool-actions/01-acp-gap-tool-state-guard` exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate,
passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text
changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/checkpoint.rs crates/farhelm-supervisor/src/direct_agent/CONTRACT.md crates/farhelm-proto/src/direct_agent/CONTRACT.md
```

### Must honor

- `R-AE47K`, `R-HADPJ` (`direct_agent/CONTRACT.md`) & `R-FTVTY` (`direct_agent/INTERNALS.md`): Keep formats 1–6 readable
  without mutating `v1/`–`v6/` goldens; refuse `tool_state_lost` under formats 1–6 even when null; claim `v7/` goldens
  in `[[owns]]`.
- `R-PS4ZX`, `R-S4ME6` (`direct_agent/CONTRACT.md`) & `R-7SXR6` (`CONTRACT/harness-antigravity.md`): Keep worst-case
  outbound bounds and preserve `tool_state_lost` across `TurnEnd::Superseded`.
- `R-MG4R6`, `R-6A50T`, `R-W3HK1` (`farhelm-proto/src/direct_agent/CONTRACT.md`), `R-BHMV9`, `R-62WE3`
  (`farhelm-proto/CONTRACT.md`): Undated synthetic cancellations; no wire protocol bump.
- `R-FNSZQ`, `R-D5JYH` (`crates/agent-host/CONTRACT.md`): Checkpoints remain opaque blobs under 16 MiB.
- `R-W4Y0S` (`gui/direct_agent/INTERNALS.md`): New stream IDs after gap reset fold state cleanly.

### Must change

**`R-2G0T3`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — _confirmed with the maintainer on Q6 and the
planning questions page, with the end of the guard and the older checkpoints as approved later that day (2026-12-22,
second planning page)_. The sentence on when the guard clears is reworded to say which answer counts; the approved
behavior is unchanged (wording approved by the maintainer on the third page):

- **Current summary:**
  `Pending permission requests survive viewer disconnects and supervisor restarts with their fixed arrival action and options independent of trimmed history; cancel oversize, unshowable, or gap-invalidated requests with a notice, a stdout line dropped past 4 MiB counting as a gap unless it starts as a notification; a gap in a ready session retires unanswered mode and setting changes with a warning, a switch to a mode that does not ask counting as made (older checkpoints, title mismatch, and post-gap read in detail). Omit optional times before refusing an otherwise admissible request for size.`
- **Proposed summary:**
  `Pending permission requests survive viewer disconnects and supervisor restarts with their fixed arrival action and options independent of trimmed history; cancel oversize, unshowable, or lost-tool-state/gap-invalidated requests with a notice (an output gap retires pre-gap running calls and engages the persisted lost-tool-state guard until the agent answers the turn or a fresh conversation (/clear); a stdout line dropped past 4 MiB counts as a gap unless it starts as a notification); a gap in a ready session retires unanswered mode and setting changes with a warning, a switch to a mode that does not ask counting as made (older checkpoints, title mismatch, and post-gap read in detail). Omit optional times before refusing an otherwise admissible request for size.`
- **Current detail (para 1, sentences 2–3):**
  `When the journal evicted output the checkpoint had not yet covered, the runtime knows it has a gap: a request it held may have been answered or withdrawn inside it, so it is withdrawn with a notice. A gap also makes the turn in progress uncertain: a cancel then ends it locally rather than waiting on an agent whose turn may have ended inside the gap.`
- **Proposed detail (para 1, sentences 2–4):**
  `When the journal evicted output the checkpoint had not yet covered, the runtime knows it has a gap: a request it held may have been answered or withdrawn inside it, so it is withdrawn with a notice. In a ready session, a gap also retires every pre-gap running tool call (clearing its kept action and reporting it cancelled without a finish time, R-5B6V2, R-MG4R6) and engages the lost-tool-state guard (persisted from checkpoint format 7, R-AE47K): any subsequent permission request whose call is not currently tracked as running (including one with no toolCallId) is cancelled at once with a warning naming the loss cause, while a call freshly started after the gap by tool_call proceeds normally. The guard survives a mid-turn superseding prompt (TurnEnd::Superseded, R-S4ME6), a cancel that ends the turn here before the agent answers, and an idle-session gap. It clears only when the agent answers the prompt of the turn that is open here when the answer arrives, or when /clear opens a fresh conversation (R-BWGME). A late answer to a turn already ended here is ignored (R-S4ME6), so after such a cancel, a superseding prompt or a loss in an idle session, a later turn's answer clears it. A gap also makes the turn in progress uncertain: a cancel then ends it locally rather than waiting on an agent whose turn may have ended inside the gap.`
- **Current detail (para 6, sentence 1):**
  `A request whose action cannot be held whole is answered cancelled at once, with a warning naming the cause: a path the stream cannot carry, content it cannot show (a terminal, an image), more than 512 paths or parts, more than the bounds above, or a running call whose action was not kept, told apart from one whose earlier report held content Farhelm cannot show.`
- **Proposed detail (para 6, sentence 1):**
  `A request whose action cannot be held whole is answered cancelled at once, with a warning naming the cause: a path the stream cannot carry, content it cannot show (a terminal, an image), more than 512 paths or parts, more than the bounds above, a running call whose action was not kept (told apart from one whose earlier report held content Farhelm cannot show), or an unestablished call while the lost-tool-state guard is active (naming whether an output gap caused the loss).`
- **Current detail (para 6, sentence 2):**
  `(one adopted from a format 1 or 2 checkpoint, R-AE47K, kept its title alone)`
- **Proposed detail (para 6, sentence 2):**
  `(one adopted from a format 1 or 2 checkpoint, which kept its title alone, or from a format 3 to 6 one whose open turn is marked uncertain, whose details are dropped, R-AE47K)`
- Plus `direct_agent/HISTORY.md` (`R-SMCM7`) and `enforced_by`.

**`R-AE47K`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — _confirmed with the maintainer on the
planning questions page, with the adoption of formats 1–6 as approved later that day (2026-12-22, second planning
page)_:

- **Current detail (para 2, sentence 1 & last sentence):** `Format 6 is what this build writes.` ...
  `On a waiting prompt under format 6, such a list makes the checkpoint unreadable (R-HADPJ).`
- **Proposed detail (new para 2 + updated Format 6 para):** Add new para 2:
  `Format 7 is what this build writes. Its only addition to format 6's frozen state is optional tool_state_lost on AcpState (R-2G0T3). Check field presence in raw JSON and refuse tool_state_lost under formats 1–6 even when null (R-HADPJ). Adopting formats 1–6 starts with tool_state_lost absent, unless the open turn is marked uncertain, which counts as an output gap and withholds approval of the requests waiting there (R-2G0T3). Accepted gap: they record no other loss.`
  Update Format 6 para: `Format 6 is still read and adopted.` and
  `On a waiting prompt under formats 6–7, such a list makes the checkpoint unreadable (R-HADPJ).`
- **Current detail (para 3, sentence 5):** `Formats 5 and 6 keep the observations in the embedded events (R-FTVTY).`
- **Proposed detail (para 3, sentence 5):** `Formats 5–7 keep the observations in the embedded events (R-FTVTY).`
- **Current detail (para 5, sentence 3):** `Refuse open_tools from formats 1 and 2 under formats 3–6.`
- **Proposed detail (para 5, sentence 3):** `Refuse open_tools from formats 1 and 2 under formats 3–7.`
- Plus `v7/` `[[owns]]` entries, `enforced_by` tests, and `direct_agent/HISTORY.md` (`R-SMCM7`).

**`R-5B6V2`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`) — _follows directly from maintainer Q6 decision_:

- **Current summary:**
  `Each tool call gets a unique supervisor-minted id across /clear, Restart, and lost output (pre-format-3 checkpoints and lost-output cases in detail); a start matching a running call's agent ID keeps its id.`
- **Proposed summary:**
  `Each tool call gets a unique supervisor-minted id across /clear, Restart, and lost output (pre-format-3 checkpoints and lost-output cases in detail); a start matching a running call's agent ID keeps its id unless an output gap retired that call.`
- **Current detail (para 3, sentence 1):**
  `A start under the agent ID of a call still running is that call reported again and keeps its id; a start under the agent ID of a call that ended is a new call with a new id.`
- **Proposed detail (para 3, sentence 1):**
  `A start under the agent ID of a call still running is that call reported again and keeps its id; a start under the agent ID of a call that ended—including a pre-gap running call retired by an output gap (R-2G0T3)—is a new call with a new id.`
- Plus `spec-lore/crates/farhelm-proto/HISTORY.md` and `enforced_by`.

**`R-MG4R6`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`) — _follows directly from Q6 synthetic cancellation
in `on_gap`_:

- **Current detail (para 3, sentence 3):**
  `A tool cancelled solely because the turn ended has no observed finish, even when the turn ends live.`
- **Proposed detail (para 3, sentence 3):**
  `A tool cancelled solely because the turn ended, a load replay finished, or output was lost has no observed finish, even when that happens live.`

### Concern answers

- Root triggers: `R-3BX7G` **Yes** (`R-5B6V2` stream-ID minting; no wire shape/protocol bump); `R-6D400`, `R-ZM4W8`,
  `R-QMPWJ` **Yes** (checkpoint format 6 -> 7, keeping formats 1–6 readable; opened `direct_agent/CONTRACT.md`,
  `agent-host/CONTRACT.md`, `terminal-host/SPEC.md`, `SHARED/running-sessions.md`,
  `CONTRACT/durability-and-upgrades.md`); `R-RDJKN`, `R-C5698` **No**.
- Path-independent checklist: wire/persisted format/fixtures **Yes** (checkpoint format 7 + `v7/` goldens); restart
  survival **Yes** (guard persists across restarts); trust/destructive action **Yes** (tightens ACP permission approval
  safety); all others **No**.

### Execution-time review

Run the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (because this is a
one-PR plan, a single fresh-context spec-compliance review commissioned for both step 8 and step 11 scopes — exact base,
final candidate, full plan reconciliation, current `## Decisions`, and complete coverage — satisfies both steps) and
follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change`
above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Release note

No release note needed.
