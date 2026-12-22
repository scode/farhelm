# Preserve Conflicting Slash Pick Across Outside-Press Popover Closures

Expose Layer::on_dismiss on Popover in layers.rs so only explicit Escape dismisses a slash pick, preserving picks across
outside mouse-down switches, and update R-51AQN, R-P8XKC, and R-F8PMQ.

## Goal

Execute the recorded triage outcome `## trailing-slash-pick-wiped-on-mouse-down-switch.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/slash-pick-mouse-down-preserve/01-slash-pick-outside-press`, and draft PR on
`scode/farhelm`.

Clicking another session in the sidebar or a shell tab closes the slash popover on `MouseDown` while the switch runs on
`MouseUp`, causing an intermediate frame to misclassify the close as `Closed::ByUser` and wipe `PromptDraft::pick` so
Enter on return runs Farhelm's `/clear`. Reuse `Layer::on_dismiss` in `layers.rs` (which already fires exclusively on
Escape via `layers::dismiss`, never on `close_on_outside_press` or anchor loss) by exposing `.on_dismiss(DismissHook)`
on `Popover` (~10 lines), deleting `Slash::opened_on`, and updating `R-51AQN`, `R-P8XKC`, and `R-F8PMQ`.

### Acceptance criteria

- Expose an optional `.on_dismiss(DismissHook)` builder on `Popover` in `crates/gui/farhelm-gui/src/layers.rs` and
  forward it through `open_popover` to `open` (reusing existing `Layer::on_dismiss` which `layers::dismiss` already
  invokes exclusively on Escape, never on `close_on_outside_press` or anchor loss; do NOT intercept Escape directly in
  `DirectAgentView` or add closed-layer history in `layers.rs`).
- In `Slash::open` (`crates/gui/farhelm-gui/src/direct_agent/slash.rs`), attach a small hook setting a per-open
  `dismissed_by_escape: Rc<Cell<bool>>` and returning `Dismissal::Close`, use that flag in `Slash::follow` instead of
  `opened_on.drawn_bounds().is_some()`, remove `Slash::opened_on`, and update stale comments on `Closed::ByUser` and
  `Slash::follow`.
- Update `R-51AQN` and `R-F8PMQ` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) and `R-P8XKC`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) — summary, detail, and `enforced_by` — plus
  `direct_agent/HISTORY.md`, and update `R-DBKX9`, `R-KB711`, and `R-X7RG1` in
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` plus `spec-lore/crates/gui/farhelm-gui/src/layers/HISTORY.md` and
  `layers_tests.rs` to document and test `Popover::on_dismiss` (invoked on Escape via `layers::dismiss`, bypassed by
  outside presses, anchor loss, opener close, and reset).
- Add a deterministic GPUI regression test in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` covering `MouseDown` ->
  intermediate frame -> `MouseUp` switching sessions or shell tabs and returning, proving the lost pick is preserved and
  Enter does not run `/clear`.
- Remove `review_feedback_queue/trailing-slash-pick-wiped-on-mouse-down-switch.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-slash-pick-wiped-on-mouse-down-switch.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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

- Triage outcome `trailing-slash-pick-wiped-on-mouse-down-switch.md` (Q3, `fix spec+code`).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-X7RG1`, `R-RWZ0K`, `R-X9JFN`, `R-SH3DN`, `R-9B0KF`): preserve
  Escape priority (armed capture -> focus-taking layer -> dictation -> never-focus slash popover) and never-focus
  popover behavior.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Per planning review, reuse `Layer::on_dismiss` via `Popover::on_dismiss` (~10 lines) instead of adding close-reason
  history in `layers.rs` or handling Escape directly in `DirectAgentView`; this also eliminates `Slash::opened_on` and
  fixes the same-frame Escape + anchor-loss gap.

## Implementation outline

Expose `.on_dismiss(DismissHook)` on `Popover` in `crates/gui/farhelm-gui/src/layers.rs`, wire a per-open
`dismissed_by_escape` hook in `Slash::open` (`direct_agent/slash.rs`), delete `Slash::opened_on`, update `R-51AQN`,
`R-P8XKC`, `R-F8PMQ`, `R-DBKX9`, `R-KB711`, and `R-X7RG1` in `layers/CONTRACT.md` (+ `layers/HISTORY.md` and
`layers_tests.rs`), and add a GPUI regression test.

### Planned paths

- `crates/gui/farhelm-gui/src/layers.rs`
- `crates/gui/farhelm-gui/src/layers_tests.rs`
- `crates/gui/farhelm-gui/src/layers/CONTRACT.md`
- `spec-lore/crates/gui/farhelm-gui/src/layers/HISTORY.md`
- `crates/gui/farhelm-gui/src/direct_agent/slash.rs`
- `crates/gui/farhelm-gui/src/direct_agent/tests.rs`
- `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`
- `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`
- `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`

### Planned PR

1. **`plan/slash-pick-mouse-down-preserve/01-slash-pick-outside-press`** — implements
   `## trailing-slash-pick-wiped-on-mouse-down-switch.md` (`fix spec+code`), including any listed spec/manifest/history
   updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and
   changelog fragment (if required).

### Validation

- Run targeted GPUI tests in `direct_agent::tests` and `layers_tests` via `python3 scripts/record-test-run.py`.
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
`cargo xtask records path plan/slash-pick-mouse-down-preserve` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/slash-pick-mouse-down-preserve/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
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
`farhelm-plan-slash-pick-mouse-down-preserve-watchdog.json` in the parent directory of the executing checkout (derived
per `scode-build-goal`, "Placing the files" — never inside the `plan/slash-pick-mouse-down-preserve` record directory).
Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the
executing session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second
interval with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor
pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run
`watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal`
requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/slash-pick-mouse-down-preserve/01-slash-pick-outside-press`. Keep the PR
a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on
top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/slash-pick-mouse-down-preserve` and `executor` records first (`plans/.agents/outside-files.md`, "When records are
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

Record consequential implementation choices in `plan/slash-pick-mouse-down-preserve`'s `log.md` with a scannable
`DECISION` label and the alternatives considered.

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

The goal is achieved when draft PR `plan/slash-pick-mouse-down-preserve/01-slash-pick-outside-press` exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate,
passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text
changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/layers.rs crates/gui/farhelm-gui/src/layers/CONTRACT.md crates/gui/farhelm-gui/src/direct_agent/slash.rs crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md
```

### Must honor

- `R-QHC43` (`CONTRACT/direct-agents.md`): Escape closes the slash-command menu without clearing the draft or cancelling
  a turn; explicitly picking, Tab-completing, or recalling an agent command keeps it as an agent prompt.
- `R-CZFGC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Switching sessions keeps direct-agent stream
  ownership and terminal-set parking unchanged (unparked switches drop and remount the view, relying on
  `PromptDraft::pick` under `R-F8PMQ`; parked out-of-view surfaces lose their anchor without dismissal).
- `R-RWZ0K`, `R-X9JFN`, `R-SH3DN`, `R-9B0KF`, `R-JARBF` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`) & `R-D2GV0`
  (`crates/gui/farhelm-gui/src/layers/INTERNALS.md`): Never-focus popover contract (takes no focus, traps no Tab,
  returns no focus, closes alone, closes on anchor loss, capped above editor/ask bar) and overlay invariant stay intact.
- `R-H223C`, `R-G5V54`, `R-6Z885`, `R-HW2AY`, `R-MJM9P`, `R-P1QYF`, `R-6E7NY`
  (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): Dismissible dialog veils still route through the dismissal hook;
  pass-through popovers still ignore Escape and outside presses; tab-through popovers still close on focus leave;
  approval cards and inline questions still intercept Escape first.
- `R-DBDAA` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Escape closing the slash menu never retracts a
  queued prompt or cancels a turn.
- `R-RPNXY`, `R-REG31`, `R-6V6DF`, `R-2805S`, `R-9GM3R`, `R-Y35VV` (`CONTRACT/keyboard-focus.md`) & `R-2P4J5`
  (`CONTRACT/voice-dictation.md`): Escape closes one layer per press, active dictation cancels before never-focus
  popovers, and hover never moves the slash menu's highlight.
- `R-G9KB0`, `R-YT23K` (`CONTRACT/helm-connection.md`): Named input guards against acting on unintended targets stay
  intact.

### Must change

- **`R-51AQN`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from maintainer Q3
  decision_:
  - **Current text (detail paragraph 2):**
    `It closes when the editor goes (an inert, failed, lost or ended surface, or one kept attached out of view while another session is shown, R-CZFGC). Automatic closure is no dismissal by the user.`
  - **Proposed text (detail paragraph 2):**
    `It closes when the editor goes (an inert, failed, lost or ended surface, or one kept attached out of view while another session is shown, R-CZFGC) or on an outside press (R-RWZ0K, such as clicking another session or shell tab). Neither automatic closure nor an outside press is a dismissal by the user; only explicit Escape dismisses the pick.`
  - **Current text (detail paragraph 4 ending):**
    `and for a pick automatic closure lost it lasts until the user edits the draft.`
  - **Proposed text (detail paragraph 4 ending):**
    `and for a pick automatic or outside-press closure lost it lasts until the user edits the draft.`
  - _(Summary stays unchanged; record decision in `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` and add
    regression test to `enforced_by`.)_

- **`R-P8XKC`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) — _follows directly from maintainer Q3
  decision_:
  - **Current text (summary):**
    `a pick lost when the editor goes, the view is remade or a history walk closes a hidden menu never authorizes /clear in its place`
  - **Proposed text (summary):**
    `a pick lost when the editor goes, an outside press closes the menu, the view is remade or a history walk closes a hidden menu never authorizes /clear in its place`
  - **Current text (detail):**
    `when the editor goes, the view is made again or a history walk closes a hidden menu and restores the draft, R-51AQN governs the pick the menu lost, whose loss never lets the draft run Farhelm's /clear in its place;`
  - **Proposed text (detail):**
    `when the editor goes, an outside press closes the menu, the view is made again or a history walk closes a hidden menu and restores the draft, R-51AQN governs the pick the menu lost, whose loss never lets the draft run Farhelm's /clear in its place;`
  - _(Add regression test to `enforced_by`.)_

- **`R-F8PMQ`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from maintainer Q3
  decision_:
  - **Current text (detail):**
    `and the slash-command menu's pick (the open menu's highlighted row, or a pick it lost when the editor went or a history walk closed the hidden menu) while the draft is still the text it was picked over (R-51AQN);`
  - **Proposed text (detail):**
    `and the slash-command menu's pick (the open menu's highlighted row, or a pick it lost when the editor went, an outside press closed it, or a history walk closed the hidden menu) while the draft is still the text it was picked over (R-51AQN);`
  - _(Summary stays unchanged; record in `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` and add
    regression test to `enforced_by`.)_

- **`R-DBKX9`** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`) — _routine module CONTRACT alignment for
  `Popover::on_dismiss`_:
  - **Current text (summary):**
    `The topmost dialog's dismissal hook decides each dismissal; an editor with a save in flight or an unsaved draft stays (an unsaved draft asks first).`
  - **Proposed text (summary):**
    `The topmost layer's dismissal hook decides each dismissal; an editor with a save in flight or an unsaved draft stays (an unsaved draft asks first).`
  - **Current text (detail):**
    `The topmost dialog's dismissal hook (Dialog::on_dismiss) decides each dismissal: an editor whose save is in flight stays open; an editor leaving an unsaved draft stays and asks first, then closes itself if the answer says to leave.`
  - **Proposed text (detail):**
    `The topmost layer's dismissal hook (Dialog::on_dismiss or Popover::on_dismiss) decides each dismissal: an editor whose save is in flight stays open; an editor leaving an unsaved draft stays and asks first, then closes itself if the answer says to leave.`
  - _(Record in `spec-lore/crates/gui/farhelm-gui/src/layers/HISTORY.md` and add `layers_tests.rs` test to
    `enforced_by`.)_

- **`R-KB711`** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`) — _routine module CONTRACT alignment for
  `Popover::on_dismiss`_:
  - **Current text (summary):**
    `A dialog's Close control goes through the dismissal hook; closes by opener, subject or reset do not.`
  - **Proposed text (summary):**
    `A dialog's Close control goes through the dismissal hook; a popover's outside press (unlike a dismissible dialog's veil) and closes by opener, anchor/subject loss, or reset do not.`
  - **Current text (detail):**
    `A dialog's own Close control goes through the same dismissal hook as Escape. A close its opener makes, its subject going, and a reset do not ask.`
  - **Proposed text (detail):**
    `A dialog's own Close control goes through the same dismissal hook as Escape. A popover's outside press (unlike a dismissible dialog's veil, R-H223C), leaving a popover by focus or Tab, a close its opener makes, its anchor or subject going, and a reset do not ask.`
  - _(Record in `spec-lore/crates/gui/farhelm-gui/src/layers/HISTORY.md` and add `layers_tests.rs` test to
    `enforced_by`.)_

- **`R-X7RG1`** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`) — _routine module CONTRACT alignment for
  `Popover::on_dismiss`_:
  - **Current text (summary):**
    `... unless the topmost dialog's dismissal hook or focus on an approval card prevents it.`
  - **Proposed text (summary):**
    `... unless the topmost layer's dismissal hook or focus on an approval card prevents it.`
  - **Current text (detail paragraph 2):**
    `Exceptions: while a mode the product says captures the keyboard (the quick-launch sequence) is armed, or while the topmost dialog's dismissal hook keeps it open, Escape closes nothing, not even a tooltip.`
  - **Proposed text (detail paragraph 2):**
    `Exceptions: while a mode the product says captures the keyboard (the quick-launch sequence) is armed, or while the topmost layer's dismissal hook keeps it open, Escape closes nothing, not even a tooltip.`
  - _(Escape priority order in `R-X7RG1` remains unchanged; add `layers_tests.rs` test if `Dismissal::Stay` on a popover
    is tested.)_

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (prevents silent `/clear` after outside-press switch;
  opened `direct_agent/CONTRACT.md`, `direct_agent/INTERNALS.md`, `layers/CONTRACT.md`); all others **No**.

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
