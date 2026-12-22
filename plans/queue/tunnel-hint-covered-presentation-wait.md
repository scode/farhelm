# Require Visible Uncovered Presentation on Link Disclosures

Clear awaiting_presentation in disclosure::witnessed only after a presented frame where the panel fit and was uncovered,
re-arming whenever clipped or covered.

## Goal

Execute the recorded triage outcome `## trailing-tunnel-hint-presentation-clears-while-covered.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/tunnel-hint-covered-presentation-wait/01-disclosure-covered-wait`, and draft PR on
`scode/farhelm`.

**Dependency:** This plan runs after `osc8-file-disclosure-presentation-wait.md` lands on `main` (also declared in
`plans/queue/INDEX.md`).

`disclosure::witnessed` (`crates/gui/farhelm-gui/src/terminal/disclosure.rs`) clears `awaiting_presentation` after the
first paint even if the disclosure panel was clipped or covered by an approval card or overlay, letting a later
uncovered dirty draw admit clicks before presentation. Widen `prompt::when_shown` in
`crates/gui/farhelm-gui/src/prompt.rs` to pass `(&mut Window, &mut App)` (updating its 5 other call sites in
`prompt.rs`, `focus.rs`, `direct_agent/view.rs`, and `direct_agent/slash.rs` while keeping `prompt::when_shown` as the
sole `#[allow(clippy::disallowed_methods)]` owner under `R-6ZC3N`) so `disclosure::witnessed` evaluates fit and
`!layers::pointer_covers(...)` on the completed frame (after higher layers paint), re-arming whenever clipped or
covered, and update `R-7RPY1`, `R-M5XPE`, `R-SZ05K`, `R-PZMVY`, and `R-E8249`.

### Acceptance criteria

- Widen `prompt::when_shown` in `crates/gui/farhelm-gui/src/prompt.rs` to pass `(&mut Window, &mut App)` and update its
  existing call sites (`prompt.rs`, `focus.rs`, `direct_agent/view.rs`, `direct_agent/slash.rs`) so `prompt::when_shown`
  remains the sole `#[allow(clippy::disallowed_methods)]` owner (`R-6ZC3N`, `scripts/check-gui-lints.py`).
- Update `disclosure::witnessed` (`crates/gui/farhelm-gui/src/terminal/disclosure.rs`) so `awaiting_presentation` clears
  only inside `when_shown` when the panel fit the content area and
  `!layers::pointer_covers(panel.hitbox, panel.bounds, window, cx)` holds on the completed frame, and re-arms whenever a
  frame paints clipped or covered until a subsequent visible, uncovered frame presents.
- Update `R-7RPY1` (`CONTRACT/terminal-links.md`), `R-M5XPE` (`CONTRACT/file-links.md`), `R-SZ05K`
  (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md` — fixing its summary defect so the remote-session display
  obligation for tunnelable loopback links is stated explicitly), and `R-PZMVY` / `R-E8249`
  (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`) to state the visible, uncovered presentation requirement and
  clipped/covered re-arming, plus `spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/terminal/HISTORY.md`
  (`R-SMCM7`).
- Add deterministic GPUI regression tests in `terminal/disclosure/tests.rs`, `terminal/attached/tests.rs`, and
  `direct_agent/tests.rs` covering approval-card cover and clipped-window uncover transitions.
- Remove `review_feedback_queue/trailing-tunnel-hint-presentation-clears-while-covered.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-tunnel-hint-presentation-clears-while-covered.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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

- Triage outcome `trailing-tunnel-hint-presentation-clears-while-covered.md` (Q2, `fix spec+code`).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-TS3VJ`) & `crates/gui/farhelm-gui/src/layers/CONTRACT.md`
  (`R-PKRA3`): cover checks (`layers::pointer_covers`) must evaluate after higher-priority overlays and `display_only`
  covers have painted.
- `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` (`R-SZ05K`) & `INTERNALS.md` (`R-E8249`).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Ordered `(after osc8-file-disclosure-presentation-wait.md)` so `tunnel_hint: bool` is already gone and
  `disclosure::witnessed` is updated once cleanly.
- Widen `prompt::when_shown` to pass `(&mut Window, &mut App)` rather than adding a second function or moving the
  `R-6ZC3N` lint exception owner in `scripts/check-gui-lints.py` and `docs/gpui/foundation-ownership.md`.

## Implementation outline

Widen `prompt::when_shown` (and update its 5 other call sites in `prompt.rs`, `focus.rs`, `direct_agent/view.rs`, and
`direct_agent/slash.rs`), update `disclosure::witnessed` in `crates/gui/farhelm-gui/src/terminal/disclosure.rs` to
verify fit and `!layers::pointer_covers` post-frame and re-arm on clipped/covered frames, update `R-7RPY1`, `R-M5XPE`,
`R-SZ05K`, `R-PZMVY`, and `R-E8249` + `HISTORY.md`, and add GPUI tests for approval-card cover and clipped-window
uncover.

### Planned paths

- `crates/gui/farhelm-gui/src/prompt.rs`
- `crates/gui/farhelm-gui/src/focus.rs`
- `crates/gui/farhelm-gui/src/direct_agent/view.rs`
- `crates/gui/farhelm-gui/src/direct_agent/slash.rs`
- `crates/gui/farhelm-gui/src/terminal/disclosure.rs`
- `crates/gui/farhelm-gui/src/terminal/disclosure/tests.rs`
- `crates/gui/farhelm-gui/src/terminal/attached/tests.rs`
- `crates/gui/farhelm-gui/src/direct_agent/tests.rs`
- `CONTRACT/terminal-links.md`
- `CONTRACT/file-links.md`
- `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`
- `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`
- `spec-lore/HISTORY.md`
- `spec-lore/crates/gui/farhelm-gui/src/terminal/HISTORY.md`

### Planned PR

1. **`plan/tunnel-hint-covered-presentation-wait/01-disclosure-covered-wait`** — implements
   `## trailing-tunnel-hint-presentation-clears-while-covered.md` (`fix spec+code`), including any listed
   spec/manifest/history updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog fragment (if required).

### Validation

- Run targeted GPUI tests in `terminal::{disclosure,attached}::tests` and `direct_agent::tests` via
  `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py`, `python3 scripts/check-gui-lints.py`, and
  `python3 -B scripts/spec-for check`.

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
`cargo xtask records path plan/tunnel-hint-covered-presentation-wait` (`plans/.agents/outside-files.md`, "Files outside
the repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or
open `plan/tunnel-hint-covered-presentation-wait/*` PRs exist on GitHub, read the entire log and open PRs and run step 7
of `plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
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
`farhelm-plan-tunnel-hint-covered-presentation-wait-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/tunnel-hint-covered-presentation-wait`
record directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the
status file, the executing session's scratch directory, and any worktree or build directory created on another
filesystem, at a 60-second interval with default alert thresholds. Verify delivery on throwaway scratch files first; use
Claude Code's Monitor pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is
available; run `watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as
`scode-build-goal` requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/tunnel-hint-covered-presentation-wait/01-disclosure-covered-wait`. Keep
the PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup
commits on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/tunnel-hint-covered-presentation-wait` and `executor` records first (`plans/.agents/outside-files.md`, "When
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

Record consequential implementation choices in `plan/tunnel-hint-covered-presentation-wait`'s `log.md` with a scannable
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

The goal is achieved when draft PR `plan/tunnel-hint-covered-presentation-wait/01-disclosure-covered-wait` exists on
GitHub, satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review
gate, passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible
text changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/prompt.rs crates/gui/farhelm-gui/src/focus.rs crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/slash.rs crates/gui/farhelm-gui/src/terminal/disclosure.rs CONTRACT/terminal-links.md CONTRACT/file-links.md crates/gui/farhelm-gui/src/terminal/CONTRACT.md crates/gui/farhelm-gui/src/terminal/INTERNALS.md
```

### Must honor

- `R-6ZC3N` (`crates/gui/INTERNALS.md`): `prompt::when_shown` remains the sole `#[allow(clippy::disallowed_methods)]`
  owner for `Window::on_next_frame`.
- `R-TS3VJ` (`prompt/CONTRACT.md`) & `R-3R00D` (`focus/INTERNALS.md`): `prompt::when_shown` keeps its one-shot
  post-presentation semantics across all call sites (`prompt.rs`, `focus.rs`, `direct_agent/view.rs`,
  `direct_agent/slash.rs`, `terminal/disclosure.rs`) and cannot admit a replaced or covered revision.
- `R-99F5K` (`direct_agent/CONTRACT.md`) & `R-51AQN`, `R-K1HWE`, `R-NFHM0` (`direct_agent/INTERNALS.md`): Direct-agent
  slash-menu presentation, ask-bar presentation guard, and transcript link disclosures stay intact.
- `R-PKRA3`, `R-2B4KQ`, `R-FV5SS`, `R-B0G0D`, `R-4PRNS` (`layers/CONTRACT.md`) & `R-5MHWF` (`terminal/INTERNALS.md`):
  Layer z-order, display-only cover checks, and capture-phase checks stay intact.
- `R-FAJVX` (`CONTRACT/file-links.md`), `R-G9KB0`, `R-YT23K` (`CONTRACT/helm-connection.md`): All link and file
  disclosures honor visible/uncovered presentation and refusal semantics.

### Must change

**`R-SZ05K`** (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`) — _follows directly from maintainer Q2 decision_:

- **Current summary (after `osc8-file-disclosure-presentation-wait.md`):**
  `On macOS, tunnelable loopback links Farhelm handles (R-VSRPH) require known session locality unchanged from mouse down through release and, in remote sessions, a presented, fully visible, uncovered remote-host display; a click without that is refused with an explanation (scope in detail).`
- **Proposed summary:**
  `On macOS, tunnelable loopback links Farhelm handles (R-VSRPH) require known session locality unchanged from mouse down through release and, in remote sessions, a remote-host display that is fully visible and uncovered after having been presented on screen that way (re-arming if clipped or covered, R-E8249); a click without that is refused with an explanation (scope in detail).`
  _(Expanded further in `non-strict-loopback-mac-refusal.md` for non-tunnelable loopback links.)_
- **Proposed detail:** Add the visible, uncovered presentation wait and clipped/covered re-arming requirement
  referencing `R-E8249`.

**`R-7RPY1`** (`CONTRACT/terminal-links.md`) — _follows directly from maintainer Q2 decision_:

- **Current summary (after `osc8-file-disclosure-presentation-wait.md`):**
  `The hover discloses the target only once presented on screen, while fully visible and uncovered; a click (or a Cmd-click tunnel open) without that is refused with an explanation.`
- **Proposed summary:**
  `The hover discloses the target only once presented on screen, fully visible and uncovered (re-arming if clipped or covered); a click (or a Cmd-click tunnel open) without that is refused with an explanation.`
- **Proposed detail:** Add that painting clipped or covered re-arms the presentation wait until a subsequent fully
  visible, uncovered frame presents.

**`R-M5XPE`** (`CONTRACT/file-links.md`) — _follows directly from maintainer Q2 decision_:

- **Current summary (after `osc8-file-disclosure-presentation-wait.md`):**
  `A file transfer needs a press while the disclosure has been presented on screen and is fully visible and uncovered, and a release on the same unchanged link; a redraw that changes the link text, or a cover observed at press or release, blocks it (details in detail).`
- **Proposed summary:**
  `A file transfer needs a press while the disclosure is fully visible and uncovered after having been presented on screen that way (re-arming if clipped or covered), and a release on the same unchanged link; a redraw that changes the link text, or clipping or a cover observed at press (or a cover at release), blocks it (details in detail).`
- **Proposed detail:** Add that painting clipped or covered re-arms the presentation wait until a subsequent fully
  visible, uncovered frame presents.

**`R-PZMVY`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`) — _follows directly from maintainer Q2 decision_:

- **Current summary (after `osc8-file-disclosure-presentation-wait.md`):**
  `A file click needs a presented, fully visible display at press and the same display and ready check at release, with the link found again from the live text; a new check never inherits an earlier press.`
- **Proposed summary:**
  `A file click needs a presented, fully visible, uncovered display at press (re-arming if clipped or covered, R-E8249) and the same display and ready check at release, with the link found again from the live text; a new check never inherits an earlier press.`

**`R-E8249`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`) — _follows directly from maintainer Q2 decision_:

- **Current summary (after `osc8-file-disclosure-presentation-wait.md`):**
  `When a clickable link has a display (OSC 8 hyperlink, remote loopback disclosure, or file disclosure), a click is blocked before any open or transfer unless the display has been presented on screen (R-TS3VJ), lies inside the content area, and no other Farhelm surface (a surface that blocks the pointer, or the sequence pill, the launch pill or a tooltip, R-PKRA3) covers any part of it.`
- **Proposed summary:**
  `When a clickable link has a display (OSC 8 hyperlink, remote loopback disclosure, or file disclosure), a click is blocked before any open or transfer unless the display lies inside the content area, is uncovered by any other Farhelm surface (a surface that blocks the pointer, or the sequence pill, the launch pill or a tooltip, R-PKRA3), and has been presented on screen in a frame where both held (R-TS3VJ; painting clipped or covered re-arms the wait).`
- **Proposed detail:** State the post-frame `fits` + `!layers::pointer_covers` check inside `prompt::when_shown` and
  re-arming whenever a frame paints clipped or covered.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (hardens link/file disclosure presentation guard against
  covered/clipped frames; opened `CONTRACT/terminal-links.md`, `CONTRACT/file-links.md`,
  `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`,
  `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`); all others **No**.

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
