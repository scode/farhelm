# Dim blocked Antigravity question-form action buttons and explain open approval dialogs

NOTE: This is a plan for an unattended run, not a spec. The module spec tree (`AGENTS.md`, "Farhelm agent instructions")
stays authoritative over anything this file says, except where this file carries a spec edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning.

## Checkout and resume protocol

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at `scode/farhelm` (SSH and
HTTPS URLs both match, with or without `.git`). If none does, stop before the resume protocol, write nothing (no log
either), and say that the goal must be started from a checkout of `scode/farhelm`. Every project path in this file is
relative to the root of the checkout the executing session runs in.

Follow `plans/.agents/executing.md`, "Executing one plan". Once you hold the plan's claim, run
`cargo xtask records path plan/dim-blocked-question-actions`; `log.md` in that directory is this plan's working log
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that
`log.md` path. If `log.md` already exists, read all of it and resume where the previous session left off, cross-checking
against VCS state and any open `plan/dim-blocked-question-actions/*` PRs rather than starting over. If it does not
exist, this is a fresh start.

## Execution mode, PR discipline, and watchdog

- **No-workhorse mode (explicit maintainer requirement):** Do not send any unit of your own decomposition to a weaker
  model or lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at
  any point; if galaxy-brain is already active, stop it (this file is the maintainer's instruction to do so). Sub-agents
  at your own model and effort are allowed whenever they finish work sooner without costing quality (concurrent writers
  use separate worktrees or jj workspaces whose results you merge back). Launch any model you cannot reach natively via
  `scode-harness-shellout`. You own the stack and every PR.
- **Exempt reviews:** The review gate below, scope reassessment (at your own model and effort), and the sub-agents
  listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, spec-compliance review,
  user-facing text review) are exempt from any delegation ban.
- **PR discipline:** Build a linear stack of draft PRs using the `jjstack` skill on `main@origin` (or on this plan's own
  open PRs when resuming), never on another plan's PRs. Use the bookmark
  `plan/dim-blocked-question-actions/<nn>-<short-name>`. Restructure any PR that needs fixing instead of stacking a
  correction on top. Never mark a PR ready and never merge. Follow `AGENTS.md`, "Conventional Commits", "Changelog
  fragments", and "Tests and validation" (plus `.agents/test-evidence.md` and `.agents/validation.md`). Never edit
  anything under `plans/`, `website/src/content/docs/` (except `custom-agent-contract.md`), or `scripts/docs-shots/`.
- **Decision logging:** Log every non-trivial design choice as `DECISION` in the working log with the alternatives
  considered.
- **Resource watchdog:** Right after the resume protocol and before any delegation or large build, arm the watchdog
  script `scripts/watchdog` next to the `scode-build-goal` skill's `SKILL.md` (with symlinks resolved via `realpath`),
  following `scode-build-goal`, "Resource watchdog". Status file:
  `farhelm-plan-dim-blocked-question-actions-watchdog.json` in the parent directory of the executing checkout (never
  inside the record directory). Watched paths: the executing checkout root, `$HOME`, `/tmp`, the status file's parent
  directory, your scratch directory, and any worktree/build directory on another filesystem. Interval: 60 seconds,
  default alert levels.

### Scope reassessment

Before implementing a substantial departure from the outline below (a new subsystem, persistent state, compatibility
layer, or duplicate of an existing mechanism), or after repeated corrective reviews of the same component, run a
fresh-context sub-agent at your own model and effort with this charter in full, supplying this file, the current diff,
what changed and why, and the simpler alternative ruled out:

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

### Review gate

Before finishing any PR, run one fresh-context reviewer on **Opus at high effort** (explicit demand; launch natively or
via `scode-harness-shellout`). Supply the checkout root, commit range, output findings path in your scratch directory,
this file's goal/decisions/outline, the full text of `.agents/test-authoring.md` whenever tests or fixtures changed, and
this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve all findings before moving on, then run the spec-compliance review per `plans/.agents/executing.md`, "Executing
one plan", steps 8 and 11.

### Unattended fallback

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, and no turn that ends waiting for a reply (`plans/AGENTS.md`, "Unattended means no questions").
Resolve routine implementation forks within the agreed scope yourself and log them as `DECISION`. If a decision only the
maintainer can make is needed (a material scope change, weakened guarantee, omitted behavior, or an unlisted rule change
that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push what is consistent and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. Put things worth knowing and possible follow-ups in the
delivery report as statements.

## Goal

Make open Antigravity question forms dim `Submit` / `Submit answers`, `Decline`, and `Cancel question` whenever they
cannot act, brighten them automatically when the 0.4-second safety pause ends, blank the footer key hint (keeping its
room) while action buttons are blocked, show `"Answer the approval above first"` in the footer, hover help, and spoken
names when an approval dialog holds a live non-sending form back (without displacing validation errors or shifting
layout), keep option picking, step navigation, typing, and `Minimize` responsive, and share one 0.4-second guard and
redraw-deadline helper with permission requests.

Original `TODO.md` entry (verbatim):

> **Dim blocked Antigravity question-form action buttons and explain open approval dialogs.** Open question forms
> (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`) should dim `Submit`, `Decline`, and
> `Cancel question` whenever they cannot act (during the 0.4-second safety pause, when the window is inactive or
> covered, or while an approval dialog is open), brighten them automatically once the 0.4-second pause ends, and show
> "Answer the approval above first" in the footer, hover help, and spoken names while an approval dialog holds them back
> (without displacing validation errors or shifting layout), while keeping option picking, step navigation, typing, and
> Minimize responsive. Share the 0.4-second timing and redraw guard with permission requests so the two copies stop
> drifting apart. From plan `permission-request-blocked-reason`.

### Acceptance criteria

- `RenderedAsk` (`view.rs`) and `Dock` (`view/question_dock.rs`) share one guard helper (`AnswerGuard` wrapping
  `Option<Rc<OnceCell<AskShown>>>`) that arms `prompt::when_shown`, records `now()` before scheduling
  `ticker::after(ASK_GUARD, ...)`, cancels pending callbacks and deadlines on disarm, and closes the pre-presentation
  cover race in `follow_dock`.
- `act_button_with` draws `Submit` / `Submit answers`, `Decline`, and `Cancel question` with `.busy(!dock_ready)` (never
  `.disabled(...)`, keeping them focusable for keyboard scrolling per `R-7Q1B1`).
- Those buttons brighten automatically once the 400 ms guard finishes with no user input required.
- Option picking, step navigation (`Go` buttons, step tabs, `Edit`, `Clear selection`), text input, and `Minimize` stay
  responsive during the 400 ms guard, inactive/covered states, and while an approval card waits (remaining gated only by
  `dock.sending || !self.is_live()`, and `Minimize` never busy).
- While `!dock_ready`, the footer key-hint text inside `DOCK_KEYS_ID` is invisible (its space kept) so layout never
  shifts and blocked keys such as `Enter Submit` are never advertised.
- When `card_waits` (`approval_card_open(cx) && !dock.sending && self.is_live()`):
  - `DOCK_KEYS_ID` overlays `"Answer the approval above first"` (`Role::Status`, `aria_label`) inside its existing
    `flex_1().flex_basis(px(KEYS_WIDTH)).min_w_0().relative()` box without displacing validation errors
    (`DOCK_PROBLEM_ID`), status notes (`direct-agent-question-status`), or shifting button bounds.
  - Hover help (`tooltip`) on `Submit` / `Submit answers`, `Decline`, and `Cancel question` shows
    `"Answer the approval above first"`.
  - `Button::accessible_name` on each of those buttons reads `format!("{label}: {ASK_BLOCKED_TEXT}")`.
- When `dock.sending || !self.is_live()`, `"Answer the approval above first"` is suppressed even if an approval dialog
  is open (the buttons stay dimmed via `.busy(!dock_ready)`).
- Open-form GUI golden scenes (`Question`, `QuestionBoth`, `QuestionBatch`, `QuestionReview`, `QuestionLarge` in
  `crates/gui/farhelm-gui/src/goldens/direct_agent.rs`) present cleanly past the 400 ms guard (updating
  `crates/gui/farhelm-gui/tests/goldens.txt` via `scripts/check-gui-goldens.py --update` and
  `scripts/gui-goldens.py publish` after visual inspection if needed).
- `R-N40W8` (`CONTRACT/direct-agents.md`), `R-K1HWE` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`),
  `spec-lore/HISTORY.md`, and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` are updated together.
- The covered `TODO.md` entry is removed in this PR.

## Decisions already made

### By the maintainer (2026-12-26)

- **Footer key hint during non-approval blocks:** Blank the key hint (keeping its space) whenever action buttons are
  blocked (`!dock_ready`), matching permission requests (`R-N40W8`) and avoiding advertising `Enter Submit` while Submit
  is blocked.
- **Approval-card message while sending or disconnected:** Suppress `"Answer the approval above first"` while
  `dock.sending || !self.is_live()` (buttons still stay dimmed).
- **Review gate:** Single fresh-context reviewer on Opus at high effort.
- **Release note:** `No release note needed.` (no highlight; leave a `kind: fixed` changelog fragment per `AGENTS.md`).

### Repository constraints

- `R-7Q1B1`: Use `.busy(!dock_ready)` rather than `.disabled(...)` so focused buttons remain keyboard-scrollable.
- `R-2HHWP`, `R-S3PJN`, `R-8MRC4`, `R-6A4K7`: Use `prompt::when_shown` and `ticker::after` (cancelled on disarm/drop),
  calling `cx.notify()` outside prepaint, with no private clocks or timers.
- `R-A9CWW`: Keep `min_w_0` on the flexible `DOCK_KEYS_ID` child.
- `R-R6TZG`, `R-4J7VJ`, `R-NJES0`, `R-KYSGE`: Expose `"Answer the approval above first"` via `Role::Status` +
  `aria_label`, button tooltip, and `Button::accessible_name`.
- `R-ZXHK1`: Use theme tokens and keep GUI goldens in sync after inspecting rendered images.

### Planner choices

- Share `AnswerGuard` in `crates/gui/farhelm-gui/src/direct_agent/view.rs` (accessible to `question_dock.rs` via
  `use super::*;`), checking `Rc::strong_count` / `Weak::upgrade` inside the `when_shown` callback before arming
  `ticker::after` or running an optional post-show hook (`tabs.scroll_to_item(step); window.refresh();`) so a disarmed
  pre-presentation callback creates no throwaway deadline and performs no stale tab scroll.

## Implementation outline

One PR on `main@origin`:

1. **`plan/dim-blocked-question-actions/01-dim-blocked-question-actions`** —
   `fix(gui): dim blocked question-form actions and explain open approvals`
   - `crates/gui/farhelm-gui/src/direct_agent/view.rs`:
     - Extract `AnswerGuard` wrapping `Option<Rc<OnceCell<AskShown>>>` so `disarm(&mut self) -> bool` is simply
       `self.cell.take().is_some()` (letting `Dock` avoid bumping `drawing` on repeated covered redraws while
       unconditionally cancelling pre-presentation `when_shown` callbacks via `Weak::upgrade`, with no separate
       `pending` flag that can drift).
     - Provide `arm`, `arm_with(window, cx, on_shown)`, `disarm`, and `elapsed(cx)` (reading
       `cx.background_executor().now()` before scheduling `ticker::after(ASK_GUARD, ...)`).
     - Switch `RenderedAsk` to `AnswerGuard`.
   - `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`:
     - Replace `Dock.shown_at: Rc<Cell<Option<Instant>>>` with `guard: AnswerGuard`.
     - In `follow_dock`: disarm unconditionally when `!uncovered || asked` (bumping `drawing` only when `guard.disarm()`
       or `pressed.take().is_some()` changed state); when uncovered and `dock.open`, arm via `guard.arm_with` so
       `tabs.scroll_to_item(step); window.refresh();` runs only if the guard was not disarmed before presentation.
     - In `dock_footer`: compute `ready = self.dock_ready(window, cx)` and
       `card_waits = approval_card_open(cx) && !dock.sending && live`. Wrap `DOCK_KEYS_ID` as a `relative()`
       `flex_1().flex_basis(px(KEYS_WIDTH)).min_w_0()` container holding the key hint with
       `.when(!ready, |d| d.invisible())` and `.when(card_waits, ...)` overlaying `DOCK_BLOCKED_ID`
       (`absolute().inset_0().truncate()`, `Role::Status`, `aria_label(ASK_BLOCKED_TEXT)`).
     - In `act_button_with`: pass `busy = !ready` and `card_waits`; set `.busy(busy)`, tooltip
       `if card_waits { ASK_BLOCKED_TEXT } else { help }`, and
       `.when_some(card_waits.then(|| format!("{label}: {ASK_BLOCKED_TEXT}")), Button::accessible_name)`.
     - Keep all navigation (`Go`), option picking, step tabs, `Edit`, `Clear selection`, text inputs, and `Minimize`
       unaffected by `!ready` (still gated only on `dock.sending || !live`, and `Minimize` never busy).
   - `crates/gui/farhelm-gui/src/goldens/direct_agent.rs`:
     - Check the 5 open-form golden scenes (`Question`, `QuestionBoth`, `QuestionBatch`, `QuestionReview`,
       `QuestionLarge`). Reuse the existing `frame.asks()` activation + `present_request` / `fixture.presented` path for
       `frame.form().is_some()` if needed so they show ready (non-dimmed) action buttons, visually inspect any rendered
       diffs, and update `crates/gui/farhelm-gui/tests/goldens.txt` via `scripts/check-gui-goldens.py --update` and
       `scripts/gui-goldens.py publish` if rendered scenes change.
   - Specs and history:
     - Update `R-N40W8` (`CONTRACT/direct-agents.md`, summary + detail + `enforced_by`) and `R-K1HWE`
       (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, summary + `follow_store` sentence + form detail +
       `enforced_by`) per `## Spec compliance`.
     - Add dated entries to `spec-lore/HISTORY.md` (`R-N40W8`) and
       `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (`R-K1HWE`).
   - Tests in `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs`:
     - Both single-screen (`Submit`) and multi-step review (`Submit answers`) action buttons (`Submit`/`Submit answers`,
       `Decline`, `Cancel question`) are dimmed during the 400 ms guard and brighten automatically once 400 ms elapses
       with no user input, while navigation/picking/typing/`Minimize` stay non-busy and responsive.
     - Pre-presentation cover race: draw form uncovered, cover before `present()`, call `present()`, confirm guard does
       not start, tabs do not scroll, and no deadline fires.
     - Dimmed when inactive, covered by focus layer, or blocked by an approval card; footer key hint is blanked (keeping
       its space) during non-approval blocks (including while typing in a single-screen form during the 400 ms guard).
     - While an approval card waits on a live non-sending form: footer shows `"Answer the approval above first"` with
       `Role::Status` and `aria_label`, button tooltips and `accessible_name` carry `"Answer the approval above first"`,
       validation errors remain visible, and button/footer geometry does not shift across ready, guard-dimmed,
       approval-blocked, and validation-error states.
     - While `dock.sending` or disconnected with an approval card open: `"Answer the approval above first"` is
       suppressed while buttons remain dimmed, and option picking, step navigation, and typing stay locked while
       `Minimize` stays responsive (`R-YC4WY`).
   - Remove the covered entry from `TODO.md` and add a `releasing/changelog.d/` fragment (`kind: fixed`).

## Done criterion

The PR exists and passes:

- `python3 scripts/record-test-run.py -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::/)'`
- `python3 scripts/record-test-run.py -- python3 scripts/check-gui-goldens.py --scene 'direct_agent*'` (and full
  `check-gui-goldens.py` if goldens updated)
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all --check`,
  `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/check-gui-lints.py`, `python -B scripts/check-test-sleeps.py`
- Opus high review gate, step-8/step-11 spec-compliance review, and step-11 user-facing text review (since
  `"Answer the approval above first"` is newly exposed on question forms), plus any latest `## Decisions` entry.

## Spec compliance

Planning routing commands:

- `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/goldens/direct_agent.rs`
- `python3 -B scripts/spec-for --part direct-agents`

Execution runs the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change` below, if
it meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-YC4WY` (`CONTRACT/direct-agents.md`): Form flow, option picking, step navigation, typing, `Minimize`, validation
  errors above buttons, and multi-step tab reveal stay intact.
- `R-WSGMQ` (`CONTRACT/agent-cli-approvals.md`): Open forms remain covered for `Submit`/`Decline`/`Cancel question`
  while approval cards wait, while filling in the form stays usable.
- `R-R6TZG` (`CONTRACT/keyboard-focus.md`), `R-4J7VJ` (`CONTRACT/desktop-chrome-and-ui.md`), `R-NJES0`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-KYSGE` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`):
  Blocked reason exposed to assistive technology (`Role::Status` + `aria_label`, `Button::accessible_name`) and hover
  help lazily on re-render.
- `R-7Q1B1` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Dim with `.busy(!dock_ready)`, keeping buttons
  focusable for keyboard scrolling.
- `R-2TX7X` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): Keep `question.rs` GPUI-free.
- `R-2HHWP`, `R-S3PJN` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-8MRC4` (`crates/gui/INTERNALS.md`),
  `R-6A4K7` (`crates/gui/farhelm-gui/INTERNALS.md`): Shared `prompt::when_shown` + `ticker::after` cancelled on disarm,
  notifying outside prepaint, no private timers/clocks.
- `R-ZXHK1` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Theme tokens only; open-form golden scenes kept true.
- `R-A9CWW` (`crates/gui/farhelm-gui/INTERNALS.md`): Keep `min_w_0` on `DOCK_KEYS_ID`.
- `R-YT23K` (`CONTRACT/helm-connection.md`), `R-48XTJ` (`INTERNALS.md`), `R-KJ5VF` (`CONTRACT/global.md`), `R-HSMRA`,
  `R-PWNQC`, `R-RQX27` (`crates/gui/farhelm-gui/INTERNALS.md`).

### Must change

- **`R-N40W8`** (`CONTRACT/direct-agents.md`, summary + detail + `enforced_by`; **forks confirmed with the maintainer on
  2026-12-26**):
  - **Current (summary last sentence & final detail paragraph):** Specifies dimming, key-hint blanking, and
    `"Answer the approval above first"` in footer/hover/spoken names only for permission requests; the form clause
    covers only the 400 ms guard and double-click refusal.
  - **Planned new summary last sentence:**
    > A permission request comes before any form that waits, and submitting, declining or cancelling a form waits for
    > the same guard, ignores later clicks of a double-click, dims its `Submit` / `Submit answers`, `Decline` and
    > `Cancel question` buttons while they cannot act, and blanks its footer key hint while they cannot act except that
    > a waiting approval card is explained in the footer, hover text and spoken names without displacing validation
    > errors or shifting layout (R-YC4WY; sending and offline limits in detail).
  - **Planned new detail addition (appended to final paragraph):**
    > While those actions cannot run — during the 400 ms guard, while the window is inactive or covered, while an
    > approval card waits, while an answer is sending, or while disconnected — `Submit` / `Submit answers`, `Decline`
    > and `Cancel question` are dimmed, and they brighten automatically once the 400 ms guard ends. `Minimize` stays
    > responsive throughout, and on a live, non-sending form option picking, step navigation and typing stay responsive
    > through the guard, inactive or covered states, and a waiting approval card (sending and disconnect still lock the
    > form's answers, R-YC4WY). While an agent approval card holds those actions back and the form is live and not
    > already sending, the footer's key-hint slot says to answer the approval above first without displacing validation
    > errors or shifting layout, and each of those buttons says the same in its hover text and in its spoken name after
    > its own label. Otherwise while those actions cannot run, the footer key hint is blank, its room kept, matching the
    > ask bar.
  - **History (`spec-lore/HISTORY.md`):** Add a dated entry recording the 2026-12-26 maintainer confirmation for
    `R-N40W8` (`R-SMCM7`).
- **`R-K1HWE`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, summary + detail + `enforced_by`; **follows
  directly from settled behavior and 2026-12-26 answers**):
  - **Current:** Covers dimming, key-hint hiding/overlay, and `ticker::after` redraw deadline only for `ask_bar`;
    `follow_store` sentence names only the bar.
  - **Planned new text:** Update summary to cover drawing form `Submit`/`Decline`/`Cancel` buttons busy and hiding the
    form's key hint while `dock_ready` refuses, with an approval card putting its reason in the key-hint slot, hover
    help, and spoken names on a live, non-sending form (detail); update `follow_store` sentence to say it disarms the
    bar and any open form when the first card arrives and when the last one clears, even with no draw in between, and
    asks for a redraw when a request or form is waiting; update the form paragraph to document shared `AnswerGuard`
    (`ticker::after` redraw deadline, unconditional pre-presentation disarm in `follow_dock`), `act_button_with`
    `.busy(!dock_ready)`, `DOCK_KEYS_ID`/`DOCK_BLOCKED_ID` overlay when
    `approval_card_open(cx) && !dock.sending && self.is_live()`, blanking `DOCK_KEYS_ID` on other `!dock_ready` blocks
    (including sending or disconnected while an approval card waits), button tooltips and `Button::accessible_name`;
    append new tests to `enforced_by`.
  - **History (`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`):** Add a dated entry citing `R-K1HWE`.

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: All No.
- Path-independent concerns: Wire/protocol/format: No (GUI screenshot goldens checked/refreshed); Restart survival: No;
  Installer/updater/release site: No; CLI/terminal: No; Outbound/credentials/trust/destructive: Checked — opened
  `CONTRACT/direct-agents.md` (`R-N40W8`, `R-YC4WY`), `CONTRACT/agent-cli-approvals.md` (`R-WSGMQ`), and
  `direct_agent/INTERNALS.md` (`R-K1HWE`), strengthening guard enforcement by closing the pre-presentation cover race;
  Per-harness/per-provider outside maps: No.

## Release note

No release note needed.
