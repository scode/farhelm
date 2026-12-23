# Treat Farhelm's own approval cards as covering a direct agent's permission request

## Goal

When any Farhelm agent approval card (`PendingApproval`) is open in the connected UI session, treat it as covering a
directly integrated agent's permission request ask bar in the desktop app, pausing and resetting the 400 ms safety guard
and per-option visibility check until all approval cards clear.

### Acceptance criteria

1. **Cover predicate**: While any `PendingApproval` is open in `session::current_store(cx)`,
   `DirectAgentView::ask_uncovered` returns `false`. Neither the 400 ms safety guard (`ASK_GUARD`) nor per-option
   full-visibility presentation (`RenderedAsk::visible`) starts or advances while an approval card is open. A standalone
   `Notice::LateAnswer` banner with no `PendingApproval` waiting does **not** count as covering.
2. **Immediate disarm without redraw**: When an approval card enters the store over an already-armed ask bar — even if
   `DirectAgentView` does not redraw between the card arriving and clearing — the ask bar disarms immediately (clearing
   `shown_at`, every option's `ActionFrame` presentation, and any in-progress mouse press `pressed`), while keeping the
   highlighted option (`pick`) and scroll offsets for an unchanged request.
3. **Same-tick pre-redraw protection**: A keypress or click arriving on the same tick after a `PendingApproval` enters
   the store, before any redraw runs, is immediately refused because `ask_uncovered` reads live store state.
4. **Automatic guard restart on clear**: Once the last pending approval card clears, `DirectAgentView` requests a redraw
   when an ask is present (`rendered_ask.is_some() || transcript.ask().is_some()`) so the next uncovered presented frame
   restarts the 400 ms guard and per-option visibility check from scratch without waiting for an unrelated event. When a
   second card arrives and the first clears while one still remains, the ask bar stays covered until all cards clear.
5. **No unintended scope creep**: Approval card placement, focus behavior (`R-GF2M4`, `R-0FVHQ`, `R-YNWCW`), and z-order
   (`R-GZTRS`) stay unchanged; typing in the prompt editor, scrolling, and switching sessions stay usable while cards
   wait. No module dependency cycle is introduced between `direct_agent` and `approvals`.
6. **Specs, history, tests, changelog, and TODO**: Update `R-N40W8`, `R-WSGMQ`, `R-Y35VV`, `R-K1HWE`,
   `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`implements_rules`), and their `spec-lore/` history entries;
   add focused deterministic GPUI tests; amend `releasing/changelog.d/permission-guard-while-covered.md` (if still
   unreleased, otherwise add a `fixed` fragment); and remove the covered TODO entry in `TODO.md`.

### Out of scope

- Geometric overlap tracking between `#approval-region` and the ask bar.
- Counting a standalone `Notice::LateAnswer` banner (when no `PendingApproval` waits) as covering.
- Changes to `approvals/`, `layers/`, `farhelm-proto`, `farhelm-supervisor`, or `farhelm-helm`.
- Editing `plans/` or `website/src/content/docs/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").

## Decisions already made

Settled with the maintainer on the planning questions page (2026-12-23):

- **State-based covering over geometric overlap**: Treat any open `PendingApproval` in the current UI session's store as
  covering the ask bar, even in a tall window where the card does not overlap the bar. This guarantees zero same-tick or
  cross-frame race and matches the TODO wording without coupling `DirectAgentView` to `approvals::Region`'s layout
  passes. The maintainer explicitly confirmed the matching rule edits to `R-N40W8`, `R-WSGMQ`, and `R-Y35VV`.
- **Standalone `Notice::LateAnswer` excluded**: Count open `PendingApproval` cards only. A standalone
  `Notice::LateAnswer` dismissal banner with no pending approval card does not block the ask bar (avoiding a second
  observer on `notices::entity(cx)`).
- **Per-PR review gate**: A single fresh-context reviewer on `opus` at `high` effort with the general review charter.
- **No-workhorse mode**: Execute at the session's own model and effort; no galaxy-brain delegation.

## Requirement sources and implementation outline

### Requirement sources

- **User request (verbatim TODO entry)**:
  > **Treat Farhelm's own approval cards as covering a direct agent's permission request.** When an agent asks Farhelm
  > for approval (to start a session, for example), its approval card renders over the top of the session without taking
  > focus. In a short window or with a tall permission request, the card can hide part or all of the direct agent's ask
  > bar while its 400 ms safety guard keeps running underneath, letting a keypress answer a request the user could not
  > see. Count an open approval card as covering the ask bar (restarting the 400 ms guard and per-option visibility
  > check once it clears, updating `R-N40W8` and `R-K1HWE`). From plan `ask-bar-covered-guard`.
- **Maintainer decisions**: Recorded in "Decisions already made" and in `## Spec compliance` below.
- **Binding repository constraints**: `AGENTS.md`, `plans/AGENTS.md`, `plans/.agents/executing.md`,
  `.agents/spec-compliance-review.md`, `CONTRACT/direct-agents.md`, `CONTRACT/agent-cli-approvals.md`,
  `CONTRACT/keyboard-focus.md`, `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT.md, INTERNALS.md}`,
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, `crates/gui/farhelm-gui/src/store/CONTRACT.md`, and
  `crates/gui/farhelm-gui/INTERNALS.md`.
- **Planner-proposed implementation choices**: Keep a 5-line private `approval_card_open(cx: &App) -> bool` helper in
  `crates/gui/farhelm-gui/src/direct_agent/view.rs` reading `session::current_store(cx)` (same idiom as
  `approvals/region.rs` and `sounds/owner.rs`, avoiding a `direct_agent -> approvals -> terminal -> direct_agent` module
  cycle) and track edge transitions via one `approvals_open: bool` latch in `DirectAgentView::follow_store` rather than
  notifying on every unrelated store update.

### Existing mechanisms reused

- `session::current_store(cx)` and `DirectAgentView::follow_store` (existing `session::observe_current` subscription).
- `DirectAgentView::ask_uncovered`, `DirectAgentView::disarm_ask`, and `RenderedAsk::disarm` (preserving `pick` and
  scroll handles).
- Existing cover test harness in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` (`harness_with`,
  `a_cover_restarts_the_guard`, `approvals::region_tests::{push, stop, waiting}`).

### Planned stack (1 PR)

**PR 1 (`plan/approval-cards-cover-ask-bar/01-approval-cards-cover`)** —
`fix: treat open approval cards as covering the direct-agent ask bar`

1. **`crates/gui/farhelm-gui/src/direct_agent/view.rs`**:
   - Add private helper `fn approval_card_open(cx: &App) -> bool` returning
     `session::current_store(cx).is_some_and(|store| !store.read(cx).collections().ordered::<PendingApproval>().is_empty())`.
   - Add `approvals_open: bool` to `DirectAgentView`, initialized from `approval_card_open(cx)` in
     `DirectAgentView::new`.
   - In `DirectAgentView::ask_uncovered(&self, window: &Window, cx: &App) -> bool`, add `&& !approval_card_open(cx)`.
   - In `DirectAgentView::follow_store(&mut self, cx: &mut Context<Self>)`, read
     `let approvals_open = approval_card_open(cx);`. When `approvals_open != self.approvals_open`, set
     `self.approvals_open = approvals_open`, call `self.disarm_ask()`, and if
     `self.rendered_ask.is_some() || self.transcript.ask().is_some()`, call `cx.notify()`.
   - Update docstrings on `ask_uncovered`, `ask_bar`, and `follow_store` (citing `R-N40W8`, `R-K1HWE`, and `R-WSGMQ`
     without restating `approvals/` or `layers/` contracts).
2. **`crates/gui/farhelm-gui/src/direct_agent/tests.rs`**:
   - Add regression tests (following `.agents/test-authoring.md` and running `python -B scripts/check-test-sleeps.py`):
     - `the_guard_starts_over_when_an_approval_card_goes`: covers an armed ask bar with a non-first highlight (keeps
       highlight, cancels any in-progress mouse press `pressed`, stays covered while multiple cards overlap until the
       last clears, and restarts the 400 ms guard after clear) and a new ask arriving while a card is open.
     - `an_approval_card_that_comes_and_goes_without_a_redraw_still_restarts_the_guard`: pushes a `PendingApproval` and
       removes it without drawing in between; asserts `shown_at` disarmed and the ask requires a fresh uncovered
       presented frame plus 400 ms.
     - `a_click_or_key_on_the_frame_before_an_approval_card_draws_answers_nothing`: pushes `PendingApproval` and
       delivers same-tick click and keypress before redraw; asserts neither answers.
     - `an_approval_card_resets_per_option_visibility`: confirms an option presented before the card requires a fresh
       uncovered presented frame after the card clears.
     - Pin in tests that a standalone `Notice::LateAnswer` with no `PendingApproval` does not cover the ask bar.
   - When adding a `PendingApproval` arm to `a_cover_restarts_the_guard` (if reused), seed `harness_with` with
     `vec![approvals::region_tests::waiting(&[])]` so the collection exists in the initial snapshot.
3. **Specs, manifest, and history**:
   - Apply every edit listed in `## Spec compliance` (`### Must change`): `CONTRACT/direct-agents.md` (`R-N40W8`),
     `CONTRACT/agent-cli-approvals.md` (`R-WSGMQ`), `CONTRACT/keyboard-focus.md` (`R-Y35VV`),
     `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (add `"R-WSGMQ"` to `implements_rules`),
     `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-K1HWE`), `spec-lore/HISTORY.md`, and
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.
   - Run `python3 -B scripts/spec-for check`.
4. **Changelog & TODO**:
   - Amend `releasing/changelog.d/permission-guard-while-covered.md` if it is still present and unreleased on `main`, or
     otherwise add a `fixed` fragment per `AGENTS.md`, "Changelog fragments". Validate with
     `python3 releasing/check-changelog.py format`.
   - Remove the covered entry from `TODO.md`.

### Scope reassessment

Before implementing a substantial departure from the outline above (for example, introducing cross-module dependencies
on `approvals/`, geometric bounds tracking, or new shared store/layer infrastructure), or before a second corrective
review round on the same component, run a fresh-context review at the executing session's own model and effort with this
charter:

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

Supply the request, decisions, outline, current diff, and proposed departure (what changed, why it is necessary, and
which simpler alternative was ruled out). A close reuse-versus-duplication call within agreed scope is a routine fork:
decide it after reassessment and log it as `DECISION`. Any same-model sub-agent gets bounded units within the outline;
do not let a sub-agent invent unapproved mechanisms to satisfy a checkpoint.

## Execution rules

### Checkout check

Run inside the nearest Git worktree or jj workspace containing the executing session's working directory (a `.git` file
counts as well as a `.git` directory; never fall back to an enclosing checkout). Before opening or writing any log or
file, confirm that one of that checkout's remotes points at GitHub repository `scode/farhelm` (comparing host, owner,
and name regardless of SSH/HTTPS or `.git`). If it does not, stop immediately without writing anything and tell the user
to run from a checkout of `scode/farhelm`. Every project file path in this goal is relative to the executing checkout's
root.

### Resume protocol

Right after confirming the checkout, resolve the plan's working log path via
`cargo xtask records path plan/approval-cards-cover-ask-bar` (`plans/.agents/outside-files.md`, "Files outside the
repository"; `log.md` in that directory is the working log — never create a log file beside the checkout) and invoke the
`agent-resumeable` skill with that resolved `log.md` path. If `log.md` already exists or open
`plan/approval-cards-cover-ask-bar/*` PRs exist on GitHub, read the log and open PRs and perform the resume check in
`plans/.agents/executing.md`, "Executing one plan", step 7, reconciling against GitHub and VCS state rather than
starting over; otherwise treat this as a fresh start.

### Execution mode (no-workhorse)

Run in no-workhorse mode:

- Never send any unit of your own decomposition to a weaker model or lower effort than your own.
- Never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, treat this goal as the maintainer's express instruction to stop it.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
  questions and reports, spec-compliance review, and final holistic user-facing text review if in-app wording changes),
  along with the per-PR review gate and any scope reassessment review, are explicitly exempt from any delegation ban and
  are never routed through galaxy-brain.
- Same-model, same-effort sub-agents are allowed at your judgment when they speed up independent work without costing
  quality (using separate worktrees or jj workspaces if concurrent writers would conflict; you own the `jjstack` stack
  and every PR). Launch any foreign model (including the `opus` review gate if not native) through
  `scode-harness-shellout`.

### Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's `scripts/watchdog`
script (resolved via `realpath` at run time) to monitor memory and disk for the rest of the run:

- **Status file**: `farhelm-plan-approval-cards-cover-ask-bar-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files" — never inside the plan record directory).
- **Watched paths (`--path`)**: the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, the executing session's scratch directory, and any worktree or build directory created on another filesystem
  (restart the sampler with it added). Interval: 60 seconds, default alert levels.
- **Harness wiring, verification, acting on alerts, and lifecycle**: Follow `scode-build-goal`, "Resource watchdog"
  (Claude Code two-Monitor setup, Codex `skillette-codex-wake-on-exit` observer-first setup, or plain background sampler
  fallback with `watchdog check` before launches and at natural boundaries; prove delivery once per session on throwaway
  scratch status files with `--interval 5`, `--synthetic-alert`, pid kill, and `--stall-after 2`; reconcile any fresh
  heartbeat from an earlier session; pause launches on any shortage or monitoring failure until `check` passes; stop
  owned monitors at close).

### Stack, PR discipline, and conventions

- **Base and bookmarks**: Set up the stack base per `plans/.agents/executing.md`, "Executing one plan", step 6 (from
  `main@origin`, or rebasing existing `plan/approval-cards-cover-ask-bar/*` PRs on resume; never base on another plan's
  PRs, and never rebase onto `main@origin` mid-stack or before delivery). Use `jjstack` with bookmark
  `plan/approval-cards-cover-ask-bar/01-approval-cards-cover`. Keep PRs as drafts; never mark ready or merge.
  Restructure in place rather than stacking fixup commits.
- **Conventions**: Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "The
  live install is off-limits"; `.agents/test-evidence.md`, `.agents/test-authoring.md`, and `.agents/validation.md` (run
  only targeted checks covering `farhelm-gui`'s `direct_agent` tests, clippy/fmt, `check-test-sleeps.py`,
  `spec-for check`, and `check-changelog.py format` — never mechanically run the full test battery); and
  `plans/AGENTS.md`, "Editing rules" and "Trivial fixes go in the work, not the report". Never edit `plans/` or
  `website/src/content/docs/`.

### Per-PR review gate

Before finishing PR 1 (and before launching its spec-compliance review, per `plans/.agents/executing.md`, step 8), run a
fresh-context code review with this explicit demand:

- **Model & effort**: `opus` at `high` effort (single fresh-context agent, natively if available or via
  `scode-harness-shellout`; do not substitute another model or run a swarm).
- **Prompt inputs**: the executing checkout root, the exact commit range or bookmark to review, the private findings
  file in the executing session's scratch directory, the verbatim text of `.agents/test-authoring.md` (since tests
  change), and the complete charter below:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
  > first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.
- Address all findings before running the spec-compliance review.

### Decision logging and unattended fallback

Log every consequential implementation decision in the plan working log with a scannable `DECISION` label and the
alternatives considered.

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no direct questions, no harness question-tool prompts, no "should I also...?" offers, and no turn ending
on confirmation. Resolve routine implementation forks within the agreed scope and log them as `DECISION`. Fold small,
obvious, unambiguous cleanups into the PR instead of leaving them as report leftovers (`plans/AGENTS.md`, "Trivial fixes
go in the work, not the report"). For any material scope expansion, weakened guarantee, omitted required behavior, or
unlisted rule change that needs the maintainer under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", push consistent work and block per `plans/.agents/executing.md`, "Executing one plan", step 10 (Blocking).
Things the maintainer should know and optional follow-ups go in the delivery report as statements.

### Done criterion

The goal is achieved when the linear stack (1 draft PR, open and not merged) implements all acceptance criteria, removes
the covered TODO entry, passes its `opus` `high` review gate, passes its targeted validation checks, passes the combined
step-8/step-11 spec-compliance review (and user-facing text review if any user-visible in-app wording changed), and
satisfies the latest `## Decisions` entry if any. Delivering the report is the executor's closing step, not part of the
goal.

## Spec compliance

Execution-time spec-compliance reviews run per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (for
this 1-PR plan, one spec review commissioned for both scopes satisfies both steps), with follow-up handling governed by
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed in `### Must change` below that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10). Verified
local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-GF2M4`, `R-1AA63` (`CONTRACT/keyboard-focus.md`): Opening or closing an approval card never moves focus or opens
  anything over what the user is doing.
- `R-9K1CK` (`CONTRACT/keyboard-focus.md`): Answering by keyboard still requires a fresh, non-held, non-composing
  keypress.
- `R-0FVHQ`, `R-YNWCW`, `R-GZTRS`, `R-8JN3P`, `R-EN4P4`, `R-P1QYF` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`):
  Approval region stays a non-layer slot at rung 5 with unchanged focus, occlusion, and Escape rules.
- `R-P8XKC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Empty-editor Enter answers only per `R-N40W8`;
  drafts, chips, and slash-command dispatch are unaffected.
- `R-7Q1B1` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Disarming keeps scroll offsets, highlighted
  option, and tab stops intact; only wholly visible, uncovered, presented options can answer.
- `R-27FD6` (`CONTRACT/voice-dictation.md`): Voice prompt attachment and auto-send rules stay unchanged.
- `R-G9KB0`, `R-YT23K` (`CONTRACT/helm-connection.md`): Input acts only on the shown frame and explicit guards hold
  against same-tick / early input.
- `R-TA0MY`, `R-NY4Y2`, `R-H800G` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`): Follow each UI session's store via
  `session::observe_current`, read live store state at decision time rather than a private copy, and rely on store
  notifications.
- `R-6A4K7`, `R-RQX27`, `R-F8C4B` (`crates/gui/farhelm-gui/INTERNALS.md`): Notify only from updates/handlers (never
  prepaint), add no `cfg(test)` behavior branches, and access shared concerns through their owning modules.
- `R-8MRC4`, `R-4K6V3`, `R-G645K`, `R-1CA9Z` (`crates/gui/INTERNALS.md`): Use the executor clock
  (`cx.background_executor().now()`), no threads/sleeps/detached tasks, no `unwrap`/`expect` in production GUI code.
- `R-C3KTG`, `R-07KG1`, `R-48XTJ`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9` (`crates/INTERNALS.md`, `INTERNALS.md`): No helm
  dependency in GUI crates, no per-harness branching, and record maintainer-confirmed decisions and reconciled rules in
  `spec-lore/` history.

### Must change

All edits below land in PR 1 alongside the code change:

1. **`R-N40W8`** (`CONTRACT/direct-agents.md`) — **confirmed with the maintainer (2026-12-23)**:
   - **Current**: Detail reads:
     `"Neither the guard nor the check that an option has been shown in full starts while the ask bar is covered (by a reconnect card, an inert dimmed surface, or a focus-taking dialog, menu or popover), while the window is inactive, or while the surface is hidden behind another tab or parked out of view."`
   - **Planned new text**: Detail reads:
     `"Neither the guard nor the check that an option has been shown in full starts while the ask bar is covered (by a reconnect card, an inert dimmed surface, an open agent approval card, or a focus-taking dialog, menu or popover), while the window is inactive, or while the surface is hidden behind another tab or parked out of view."`
     Keep the summary unchanged and add the new tests to `enforced_by`.
2. **`R-WSGMQ`** (`CONTRACT/agent-cli-approvals.md`) — **confirmed with the maintainer (2026-12-23)**:
   - **Current**: Summary reads:
     `"At ordinary sizes the rest of the app stays usable while cards wait, and cards stay answerable over open dialogs."`
     (no detail body).
   - **Planned new text**: Summary reads:
     `"At ordinary sizes the rest of the app stays usable while cards wait (except that a direct agent's ask bar is treated as covered while a card waits, R-N40W8), and cards stay answerable over open dialogs."`
     Add one detail sentence before `enforced_by`:
     `"While any approval card waits, a direct agent's permission ask bar is treated as covered and accepts no answers until all waiting cards clear, even when the card does not overlap the bar (R-N40W8)."`
3. **`R-Y35VV`** (`CONTRACT/keyboard-focus.md`) — **confirmed with the maintainer (2026-12-23, reconciling 2026-12-08
   approval 18 under `R-F64VS`/`R-4DGJ9`)**:
   - **Current**: Summary ends:
     `"A waiting item takes none of a directly integrated agent's prompt editor's keys either. Its own ask bar, open slash-command menu and active dictation still take their keys (R-N40W8, R-QHC43, R-6VHWT)."`
   - **Planned new text**: Summary ends:
     `"A waiting item takes none of a directly integrated agent's prompt editor's keys either. Its open slash-command menu and active dictation still take their keys, while its own ask bar takes answer keys only when uncovered (not while an approval card waits, R-N40W8; R-QHC43, R-6VHWT)."`
     Detail sentence (`The surface's own permission request answers to its keys only as R-N40W8 says.`) stays unchanged.
4. **`R-K1HWE`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — **follows directly from settled behavior**:
   - **Current**: Detail checks live, not inert, not behind `layers::focus_layer_open`, and active window; does not
     mention `PendingApproval` or `follow_store` disarm/redraw.
   - **Planned new text**: Keep summary unchanged. Update detail to include:
     `no agent approval card is waiting (PendingApproval in session::current_store; a standalone Notice::LateAnswer does not count)`
     and note that losing any condition (including `follow_store` seeing `PendingApproval` become non-empty or empty,
     even without an intervening draw, which disarms and requests a redraw when an ask is present) disarms the guard,
     each option's presentation, and any click begun before it while keeping the highlighted answer. Add the new tests
     to `enforced_by`.
5. **Manifest (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`)** — **follows directly from settled behavior**:
   - **Current**: `implements_rules` omits `"R-WSGMQ"`.
   - **Planned new text**: Add `"R-WSGMQ"` to `implements_rules` (narrow pin; do not add whole-part
     `agent-cli-approvals`).
6. **History (`spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`)** — **follows
   directly from settled behavior**:
   - Record the 2026-12-23 maintainer confirmation of state-based approval-card covering (excluding standalone
     `Notice::LateAnswer`) for `R-N40W8`, `R-WSGMQ`, `R-Y35VV` (reconciling 2026-12-08 approval 18), and `R-K1HWE`.

### Planning concern checklist

- **`R-3BX7G` (supervisor wire)**: No — desktop GUI view only; reads existing pushed `PendingApproval` collection.
- **`R-6D400` (terminal/agent host wire, adoption, checkpoints)**: No.
- **`R-RDJKN` (release site and web fetches)**: No.
- **`R-ZM4W8` (persisted state, schemas, defaults)**: No — ephemeral in-memory UI guard state only.
- **`R-QMPWJ` (older sessions compatibility)**: No.
- **`R-C5698` (installer, updater, release site)**: No.
- **Path-independent concerns**:
  - Wire/persisted format or snapshot fixtures: No.
  - Restart survival or running session after update: No.
  - Installer/updater/Mac bundle/release site: No.
  - CLI surface or terminal output: No.
  - Outbound connection, credential flow, trust decision, or destructive action: **Yes** (consent/permission safety
    guard) — tightens when a direct agent's permission ask bar accepts keys and clicks (`R-N40W8`, `R-K1HWE`) and
    narrows approval-card usability (`R-WSGMQ`). Opened `CONTRACT/direct-agents.md`, `CONTRACT/agent-cli-approvals.md`,
    `CONTRACT/keyboard-focus.md`, `CONTRACT/destructive-consent.md`,
    `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`,
    `crates/gui/farhelm-gui/src/approvals/{CONTRACT.md, INTERNALS.md}`, and
    `crates/gui/farhelm-gui/src/layers/CONTRACT.md`. Adding `"R-WSGMQ"` to `direct_agent/CONTRACT.md`'s
    `implements_rules` closes the unrouted edge.
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No.

## Release note

No release note needed.
