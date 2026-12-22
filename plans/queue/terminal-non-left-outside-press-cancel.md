# Cancel Terminal Link Gestures on Non-Left Release and Outside Press

Add window-level non-left MouseUp and capture outside MouseDown cancellation inside AttachedTerminal's canvas listener
and document the single-undisturbed-gesture rule.

## Goal

Execute the recorded triage outcome `## trailing-terminal-ignores-non-left-release-and-outside-press.md`
(`fix spec+code`) in `TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage
outcomes": build one reviewable commit, bookmark
`plan/terminal-non-left-outside-press-cancel/01-terminal-gesture-cancel`, and draft PR on `scode/farhelm`.

**Dependency:** This plan runs after `terminal-tab-switch-link-press.md` lands on `main` (also declared in
`plans/queue/INDEX.md`).

`AttachedTerminal` ignores non-left `MouseUpEvent`s (including macOS Control-click translation) and has no window-level
capture `MouseDownEvent` listener, leaving `link_press` and unfinished `select` stranded while suppressing hover
disclosures. Add non-left `MouseUp` and capture outside `MouseDown` cancellation inside `room`'s existing canvas paint
listener (reusing `AttachedTerminal::cancel_gesture`, preserving PTY `self.reporting` and `terminal-grid`'s
`capture_any_mouse_down`), and document the single-undisturbed-gesture rule in
`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`.

### Acceptance criteria

- In `AttachedTerminal`'s existing `room` canvas paint closure (`crates/gui/farhelm-gui/src/terminal/attached.rs`),
  handle non-left `MouseUpEvent` and window-level capture `MouseDownEvent` by invoking `self.cancel_gesture(cx)` while
  preserving PTY `self.reporting` and a new left press's capture-phase visibility check.
- `cancel_gesture` leaves `press_visibility` alone, and copies text that a double-click, triple-click or Shift-click has
  already selected instead of dropping it uncopied (2026-12-22, second planning page). See "Corrections to
  `cancel_gesture`" below. This holds for the tab switch too, which shares the function.
- Add the new single-undisturbed-gesture rule (minting a fresh `R-XXXXX` ID at execution time) under
  `**Link hovers and clicks**` in `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, plus a dated `R-SMCM7` entry in
  `spec-lore/crates/gui/farhelm-gui/src/terminal/HISTORY.md`. The entry records Q2 (terminals cancel like the
  transcript) and the second planning page of 2026-12-22: pressing another button while dragging over text stops the
  selection without copying it, where it used to carry on and copy, and text already selected by a double-click,
  triple-click or Shift-click is still copied.
- Leave the TODO entry about held link presses in place: `terminal-dictation-and-links` runs after this plan and its PR
  removes it.
- Add deterministic GPUI tests in `crates/gui/farhelm-gui/src/terminal/attached/tests.rs` covering non-left release
  (including Control-click) and outside capture `MouseDown` cancellation without disturbing PTY `self.reporting`, plus
  the tests listed under "Corrections to `cancel_gesture`".
- Remove `review_feedback_queue/trailing-terminal-ignores-non-left-release-and-outside-press.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-terminal-ignores-non-left-release-and-outside-press.md` entry from `TRIAGE_OUTCOMES.md` to the
  end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the
  same PR (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-terminal-ignores-non-left-release-and-outside-press.md` (Q2, `fix spec+code`).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.
- **Correction (2026-12-22, second planning page):** the maintainer approved correcting the two held-link plans, because
  read the wrong way they would block clicks on some links, and together they could leave double-clicked text
  highlighted but not copied. The maintainer also accepted that pressing another button while dragging over text stops
  the selection without copying it. `terminal-tab-switch-link-press.md` was already being built, so both corrections are
  made here.

### Binding repository constraints

- `CONTRACT/terminal-links.md` (`R-Y6G4A`, `R-AKPGS`, `R-TDWGH`, `R-D132T`): preserve PTY mouse reporting
  (`self.reporting`) and completed selections.
- `crates/gui/farhelm-gui/src/terminal/INTERNALS.md` (`R-5MHWF`): preserve capture-phase visibility check for a new left
  press.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Reuse `AttachedTerminal::cancel_gesture` (from `terminal-tab-switch-link-press.md`) and `room`'s existing canvas
  listener rather than adding a second `press_follower` canvas element or merging with `TranscriptLinks::press_follower`
  (which does not handle PTY `self.reporting`).

## Implementation outline

Extend `room`'s canvas paint closure in `crates/gui/farhelm-gui/src/terminal/attached.rs` to cancel pending gestures via
`cancel_gesture` on non-left `MouseUp` and capture outside `MouseDown`, add the new rule to
`crates/gui/farhelm-gui/src/terminal/INTERNALS.md` + `terminal/HISTORY.md`, and add GPUI tests in
`terminal/attached/tests.rs`.

### Corrections to `cancel_gesture` (2026-12-22, second planning page)

`terminal-tab-switch-link-press.md` asks for a `cancel_gesture` that clears `link_press`, `press_visibility`, unfinished
`select` and `drag_notice.pressed`. Read what landed. If it has either problem below, fix it in this plan's PR. If it
has neither, add only the tests that are missing.

1. **Don't clear `press_visibility`.** The `terminal-grid` element's `capture_any_mouse_down` records it for the very
   press that is arriving, and it runs before `room`'s window listener. Clearing it there makes `press` fall back to
   `Err(Hidden::NotVisible)`, so a link that must show its destination first would never open. Take it out of
   `cancel_gesture`. `tab_hidden` may clear it itself if the tab switch needs that.
   `crates/gui/farhelm-gui/src/direct_agent/links.rs` leaves its own alone for the same reason.
2. **Copy text the press itself already selected.** A double-click, a triple-click and a Shift-click that extends a
   selection select text at mouse down, but `end_selection` copies it only when the gesture ends. Dropping `select`
   leaves it highlighted and not copied (`R-TASG4`). Remember in `SelectGesture` the selection the press made. When
   canceling, if that selection isn't empty and is still the current one, call `end_selection(None, cx)`, which copies
   it. Otherwise drop the gesture without copying: that is a drag in progress, including one that began with a
   double-click and has since grown.

Tests, in addition to those above:

- With the new listeners in place, a fresh click on a link that must show its destination first still opens it.
- Double-click a word, then release the right button before the left: the word is on the clipboard. The same for a
  Shift-click that extends a selection, with a press outside the grid.
- Drag over text, then press another button: the clipboard is unchanged, and moving on doesn't extend the selection.
- In `terminal/set/tests.rs`: double-click a word and switch tabs before the release. The word is on the clipboard.

### Planned paths

- `crates/gui/farhelm-gui/src/terminal/attached.rs`
- `crates/gui/farhelm-gui/src/terminal/attached/tests.rs`
- `crates/gui/farhelm-gui/src/terminal/set/tests.rs`
- `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`
- `spec-lore/crates/gui/farhelm-gui/src/terminal/HISTORY.md`

### Planned PR

1. **`plan/terminal-non-left-outside-press-cancel/01-terminal-gesture-cancel`** — implements
   `## trailing-terminal-ignores-non-left-release-and-outside-press.md` (`fix spec+code`), including any listed
   spec/manifest/history updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog fragment (if required).

### Validation

- Run targeted GPUI tests in `terminal::attached::tests` and `terminal::set::tests` via
  `python3 scripts/record-test-run.py`.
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
`cargo xtask records path plan/terminal-non-left-outside-press-cancel` (`plans/.agents/outside-files.md`, "Files outside
the repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or
open `plan/terminal-non-left-outside-press-cancel/*` PRs exist on GitHub, read the entire log and open PRs and run step
7 of `plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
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
`farhelm-plan-terminal-non-left-outside-press-cancel-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/terminal-non-left-outside-press-cancel`
record directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the
status file, the executing session's scratch directory, and any worktree or build directory created on another
filesystem, at a 60-second interval with default alert thresholds. Verify delivery on throwaway scratch files first; use
Claude Code's Monitor pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is
available; run `watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as
`scode-build-goal` requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/terminal-non-left-outside-press-cancel/01-terminal-gesture-cancel`. Keep
the PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup
commits on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/terminal-non-left-outside-press-cancel` and `executor` records first (`plans/.agents/outside-files.md`, "When
records are pushed").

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

Record consequential implementation choices in `plan/terminal-non-left-outside-press-cancel`'s `log.md` with a scannable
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

The goal is achieved when draft PR `plan/terminal-non-left-outside-press-cancel/01-terminal-gesture-cancel` exists on
GitHub, satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review
gate, passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible
text changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-gui/src/terminal/INTERNALS.md
```

### Must honor

- `R-Y6G4A`, `R-AKPGS`, `R-TDWGH`, `R-D132T`, `R-5QGED`, `R-CVZHA`, `R-FYYPX` (`CONTRACT/terminal-links.md`): PTY mouse
  reporting and completed selections remain undisturbed.
- `R-TASG4` (`CONTRACT/terminal-links.md`): Every completed selection re-copies, including text selected by the press,
  as the new rule below says.
- `R-7RPY1` (`CONTRACT/terminal-links.md`), `R-E8249`, `R-PZMVY` (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`): A
  click still needs its display visible at the press, and a fresh press keeps that check.
- `R-2P4J5` (`CONTRACT/voice-dictation.md`): Only hiding the tab leaves the voice target. A cancelled gesture doesn't.
- `R-1JGRX` (`CONTRACT/file-links.md`), `R-KB6F9` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): The copy goes
  through the counted clipboard write.
- `R-5MHWF`, `R-ESYF1` (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`): Capture-phase cover check on a new left
  press remains intact.
- `R-KJ5VF` (`CONTRACT/global.md`): Matches `DirectAgentView`'s single-undisturbed-gesture rule (`R-NFHM0`).

### Must change

**New rule (mint fresh ID at execution)** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, under
`**Link hovers and clicks**`) — _follows directly from maintainer Q2 decision; what is and isn't copied follows the
maintainer's answer on the second planning page (2026-12-22)_:

- **Current text:** No current rule.
- **Proposed summary:**
  `A terminal link click requires one undisturbed primary press and release on the same link; any other mouse press or non-left release anywhere in the window, or hiding the tab, cancels pending link presses, selection drags in progress and drag-notice tracking without disturbing PTY mouse reporting. Text the press itself selected (a double-click, triple-click or Shift-click) is still copied.`
- **Proposed detail:**
  `Beyond R-Y6G4A and R-AKPGS: Like a directly integrated agent's transcript (R-NFHM0), a terminal link click requires a single undisturbed primary press and its matching release on the same link. Any other mouse press (capture phase) or non-left release anywhere in the window cancels pending link presses, selection drags in progress, and drag-notice press tracking while leaving PTY mouse reporting (self.reporting) and a new left press's capture-phase visibility check undisturbed. Switching away from a main terminal or shell tab (AttachedTerminal::tab_hidden) cancels the same gesture state, clears the last-painted grid record (R-ESYF1), and leaves the voice target (R-2P4J5). A cancelled drag is not a completed selection (R-D132T, R-TASG4): it stops where it is and is not copied, even if it began with a double-click and has since grown. Text that a double-click, triple-click or Shift-click selected at the press is complete, so canceling the gesture copies it.`
  (Plus `enforced_by` and `spec-lore/crates/gui/farhelm-gui/src/terminal/HISTORY.md` entry.)

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (hardens terminal link click gesture cancellation; opened
  `CONTRACT/terminal-links.md`, `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`); all others **No**.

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
