# Plan: Disable marked Restart/Replace when all eligible sessions are already starting

## Goal

In both the marked-session bar and the combined right-click menu for marked sessions, disable **Restart/Replace** when
every marked session that could start is already restarting, being replaced, or waiting its turn (including when other
marked sessions are unavailable for other reasons such as frozen hosts or retired containers), explain why in hover help
and the menu description, and re-enable the control as soon as any marked session is free to start.

### Acceptance criteria

- When every eligible marked session is already restarting, being replaced, or waiting its turn (whether all marked
  sessions are starting or the remaining marked sessions are unavailable for other reasons), `DrawnStart::unavailable()`
  returns `Some("The marked sessions that can start are already restarting, being replaced, or waiting their turn.")`.
- Both the marked-session bar (`START_ID`) and the combined marked right-click menu (`MENU_START_ID`) disable
  Restart/Replace, show that explanation as hover help / menu description, feed `unavailable.is_some()` into
  `start_frame` (preserving the held-click guard `R-J664B`), and keep an open marked menu alive across live availability
  transitions.
- As soon as any marked session is free to start (for example, an in-flight start fails/is refused or the user marks a
  free session), the control re-enables immediately.
- When a mix of already-starting and free sessions is marked, Restart/Replace stays enabled, starts only the free ones,
  silently skips the already-starting ones (`R-QJK5S`), and excludes already-starting Claude rows from `resumes_claude`
  so they do not add an unnecessary Claude resume warning when a different free row runs.
- `CONTRACT/session-list.md` updates `R-T6SEX` and `R-QJK5S` (keeping `R-E517W`'s `enforced_by` test valid).
- The last code PR removes the covered entry from `TODO.md` (`## Plan follow-ups`).

## Requirement sources and settled decisions

### User request and later decisions

- Originated from the landed-plan review of `marked-session-clicks` (2026-12-31): the maintainer selected _"Go with the
  council's opinion where they are confident"_, adopting Q1
  (`product-council/decisions/2026-12-31-marked-session-clicks-landed-review.md`, `confident`): disable Restart/Replace
  on both the marked bar and the combined right-click menu when every eligible marked session is already restarting,
  being replaced, or waiting its turn (including when other marked sessions are unavailable for other reasons), with
  hover help explaining why, re-enabling as soon as any marked session is free to start.
- **Unavailable wording (settled from council + spec/scope review):** Use one single `&'static str` constant covering
  both pure-starting and mixed sets:
  `"The marked sessions that can start are already restarting, being replaced, or waiting their turn."` (Naming both
  restarting and being replaced satisfies `R-CH7N8` / `R-E517W` / `R-MCT2Z` and avoids falsely implying retired
  containerized rows excluded from `DrawnStart::targets` are starting.)
- **Per-PR review gate (settled 2026-12-31):** Option 1 — single fresh-context reviewer on `opus` at `high` effort.
- **Execution mode (settled 2026-12-31):** Explicit no-workhorse mode (authorizes stopping `scode-galaxy-brain` if
  active).

### Binding repository constraints

- Module spec tree routed by `scripts/spec-for crates/gui/farhelm-gui/src/session_list/bulk.rs` and
  `--part session-list` (`CONTRACT/session-list.md` `R-T6SEX`, `R-QJK5S`, `R-E517W`, `R-3VDST`, `R-CH7N8`, `R-4B1FS`,
  `R-0CXN2`, `CONTRACT/sessions-lifecycle.md` `R-MCT2Z`, and `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`
  `R-J664B`).
- `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation", "Code rules"),
  `.agents/validation.md`, `.agents/test-authoring.md`, `.agents/test-evidence.md`, `.agents/spec-compliance-review.md`,
  and `.agents/user-facing-text-review.md`.

### Planner-proposed implementation choices

- Keep the change in one focused PR (`plan/disable-starting-marked-restart/01-disable-when-all-starting`), reusing
  `StartTarget::already_starting` (`outcome::in_flight`) and the existing `DrawnStart::unavailable()` consumption in
  both `marking.rs` surfaces with no new state or UI surface.

## Implementation outline

Single PR (`plan/disable-starting-marked-restart/01-disable-when-all-starting`):

1. **`crates/gui/farhelm-gui/src/session_list/bulk.rs`:**
   - In `DrawnStart::unavailable`, treat `(None, Ok(_))` as enabled (`return None`) only when
     `!target.already_starting`.
   - Track whether any eligible target was `already_starting`. When no eligible target is free to start and at least one
     eligible target is `already_starting`, return
     `Some("The marked sessions that can start are already restarting, being replaced, or waiting their turn.")` with
     priority over single-row refusal reasons, `NONE_CAN_START`, and `MIXED_REFUSALS` so mixed already-starting +
     unavailable sets (including 1 already-starting + 1 frozen-host row where `mixed == false`) never fall into a
     misleading message.
   - In `DrawnStart::capture`, gate `resumes_claude` on `!already_starting` (matching `DrawnStart::discards_work`, which
     already filters `!row.excluded(cx)`).
   - Keep `SessionList::bulk_start`'s `if row.excluded(cx) { continue; }` guard (`R-QJK5S`) intact for mixed sets and
     pre-redraw click races.
2. **Spec edits (`CONTRACT/session-list.md`):**
   - Update `R-T6SEX` (both summary and detail, plus `enforced_by`) to state that Restart/Replace is also unavailable
     with a reason on both the marked bar and the combined marked menu while every marked session that could start is
     already restarting, being replaced, or waiting its turn (including alongside other unavailable marked rows),
     re-enabling once any marked session is free to start.
   - Update `R-QJK5S` detail to cross-reference `R-T6SEX` (explaining that the silent-skip guard applies when at least
     one other marked session is free to start or on a pre-redraw click), and keep `R-QJK5S` and `R-E517W` `enforced_by`
     references synchronized on `a_second_press_leaves_the_rows_already_starting_alone`.
3. **Tests (`crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs`):**
   - Update `a_second_press_leaves_the_rows_already_starting_alone` (keeping its name and `"Waiting to restart"`
     assertion for `R-E517W` and `R-QJK5S`) to also mark a third free session `c` so `R-QJK5S`'s silent-skip path stays
     directly exercised alongside the new disabled-state behavior.
   - Add tests for: all marked sessions already restarting/queued; all marked sessions already replacing/queued; mixed
     already-starting + unavailable (frozen host / retired container) rows; re-enabling after failure/refusal or after
     marking a free session; `resumes_claude` not firing for an already-starting Claude row when a free row runs; and
     both the marked bar and an open combined right-click menu updating live.
4. **Bookkeeping & step-11 wording review:** Add the PR's changelog fragment under `releasing/changelog.d/`, remove the
   covered entry from `TODO.md`, and run the mandatory step-11 user-facing text review
   (`.agents/user-facing-text-review.md`) for the new unavailability reason string.

## Scope reassessment

Before implementing any substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with this charter:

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

Supply the original request, decisions, outline, current diff, and proposed departure. Repeated corrective reviews of
the same component also require reassessing its necessity before another repair round.

## Checkout, resume, execution mode, and watchdog

- **Checkout:** This goal runs in the checkout the executing session runs in, identified by the GitHub repository
  `scode/farhelm` (the nearest Git worktree or jj workspace containing the session's working directory). Confirm that
  the nearest checkout belongs to `scode/farhelm` first; if not, stop before the resume protocol, write nothing, and
  report the mismatch. All project paths in this file are relative to that checkout root.
- **Resume protocol:** Immediately after confirming the checkout, invoke the `agent-resumeable` skill using `log.md` in
  the plan's record `plan/disable-starting-marked-restart`, resolved via
  `cargo xtask records path plan/disable-starting-marked-restart` (`plans/.agents/outside-files.md`, "Files outside the
  repository"). If `log.md` already exists, read all of it and cross-check against GitHub PRs and VCS state before
  continuing (`plans/.agents/executing.md`, step 7); otherwise start fresh.
- **Execution mode:** Explicit **no-workhorse mode**. Do not send any unit of decomposition to a weaker model or lower
  effort than the executing session's own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing`
  at any point (if `scode-galaxy-brain` is already active, this explicit no-workhorse choice instructs you to stop it).
  Same-model sub-agents at your own effort are allowed at your judgment. The sub-agents required by `plans/AGENTS.md`,
  "Sub-agents this file requires" (resume check, cold reads of Blocked questions and reports, whole-stack
  spec-compliance review, and step-11 user-facing text review hard-coded to `gemini-4-neon` at `high` effort via
  Antigravity) are exempt and never routed through galaxy-brain. Launch any sub-agent whose demanded model is
  unavailable natively through `scode-harness-shellout`.
- **Resource watchdog:** Start the `scripts/watchdog` script bundled next to the `scode-build-goal` skill's `SKILL.md`
  (resolved with symlinks expanded at run time) right after the resume protocol and before any delegation. Put its
  status file at `farhelm-plan-disable-starting-marked-restart-watchdog.json` in the parent directory of the executing
  checkout (never inside the plan record directory). Watch the executing checkout root, `$HOME`, `/tmp`, the status
  file's directory, the session's scratch directory, and any worktree/build directory on another filesystem at a 60s
  interval, verifying the delivery mechanism on throwaway status files first and acting on `ALERT`/`WORSE`/`STALE` per
  `scode-build-goal`, "Resource watchdog" (stopping the watchdog when the plan closes).

## Stack, PR discipline, and review gate

- Set up the base on `main@origin` (or the plan's own open PRs on resume, never another plan's PRs) per
  `plans/.agents/executing.md`, step 6. Stay on that base for the rest of the run; do not rebase onto `main@origin`
  mid-stack or before delivery.
- Use `jjstack` with bookmark `plan/disable-starting-marked-restart/01-disable-when-all-starting`. Keep PRs as drafts;
  never mark a PR ready and never merge. Restructure a PR in place rather than stacking fixups. Never edit `plans/`,
  `website/src/content/docs/`, or `scripts/docs-shots/`.
- **Per-PR review gate (explicit demand):** Before finishing each PR, run a single fresh-context reviewer on **`opus`**
  at **`high`** effort (natively or via `scode-harness-shellout`, never pasting a launch command) with this charter:
  review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
  goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
  smaller or clearer shape would), and idiomatic Rust; write findings to the named private scratch file, most severe
  first, with file, quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state. Address all
  valid findings before moving on.
- **Validation & decision logging:** Follow `AGENTS.md`, "Tests and validation", `.agents/validation.md`,
  `.agents/test-authoring.md`, and `.agents/test-evidence.md` (including `scripts/check-test-sleeps.py`,
  `scripts/spec-for check`, and focused `farhelm-gui` `session_list::bulk_start_tests` via
  `scripts/record-test-run.py`). Log major choices with `DECISION` in the plan's working log.

## Unattended fallback and done criterion

- Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation, not even
  an optional question or offer. Resolve routine implementation forks within the agreed scope and log them as
  `DECISION`. Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule change that
  needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block per
  `plans/.agents/executing.md`, step 10 (`queue block` after cold read). Put things to know and possible follow-ups in
  the delivery report.
- **Done criterion:** Every PR in the stack exists as a draft on GitHub, passes validation and its `opus` `high` review
  gate, satisfies the latest `## Decisions` entry (if any), and completes step 11 of `plans/.agents/executing.md`
  (whole-stack spec-compliance review and user-facing text review). Delivering the report is the closing step.

## Spec compliance

### Must honor

- `R-3V5KZ` (`CONTRACT/session-list.md`): Keep Restart/Replace offered (disabled, not hidden) whenever some displayed
  non-retired mark exists and every such mark has ended or lost its terminal.
- `R-CH7N8`, `R-4B1FS`, `R-HEN3Y` (`CONTRACT/session-list.md`): Preserve Restart-when-possible / Replace-when-not
  semantics, replacement confirmations and Skip exceptions, and running-agent Replace exclusions.
- `R-QJK5S` (`CONTRACT/session-list.md`): When Restart/Replace runs on a mixed free + already-starting set or on a
  pre-redraw click, silently leave out rows already restarting, being replaced, or waiting their turn (and retired
  containerized rows) without starting duplicates or adding false refusal lines.
- `R-E517W` (`CONTRACT/session-list.md`): Preserve queued `"Waiting to restart"` / `"Waiting to replace"` status, focus
  handoff to `"N marked"` on unasked keyboard press, and keep `a_second_press_leaves_the_rows_already_starting_alone`
  under its existing name asserting `"Waiting to restart"`.
- `R-3VDST`, `R-XDAA9`, `R-JB2D0` (`CONTRACT/session-list.md`): Keep marked bar and combined marked menu behavior
  aligned (keeping an open combined menu alive across live availability changes), preserve Shift+drag inert header
  behavior, and ensure pending bulk rows do not block opening sessions, marking other rows, Clear, or acting on other
  rows.
- `R-0CXN2` (`CONTRACT/session-list.md`), `R-MCT2Z` (`CONTRACT/sessions-lifecycle.md`), `R-6BR2C`
  (`CONTRACT/environments-containers.md`): Keep retired containerized sessions Delete-only and excluded from
  `DrawnStart::targets`.
- `R-NJQ00`, `R-DEXZZ` (`CONTRACT/sessions-lifecycle.md`): Keep pending requests non-blocking for other sessions while
  preserving per-session exclusion holds.
- `R-ZHVGQ` (`CONTRACT/sessions-restart.md`): Show the Claude (Farhelm) resume warning in enabled Restart/Replace hover
  help only when at least one free (not already-starting) Claude row would be resumed.
- `R-849X5`, `R-BTHWQ`, `R-G7ACS` (`CONTRACT/destructive-consent.md`): Pending actions on other sessions never lock bulk
  buttons; bulk confirmation triggers and rewording stay intact.
- `R-KJ5VF` (`CONTRACT/global.md`): Marked bar and combined marked menu share identical availability state and
  explanation.
- `R-6PA0Z` (`CONTRACT/session-creation.md`): Keep unavailability wording program-neutral (no "agent" or "conversation"
  in wording covering shells/commands).
- `R-R6TZG` (`CONTRACT/keyboard-focus.md`), `R-7WYCK` (`CONTRACT/desktop-chrome-and-ui.md`), `R-EN0DJ`
  (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), `R-665XY`, `R-95RYK`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Expose disabled state and explanation to assistive technology,
  show hover help on hover/focus/disabled press, keep menu description and hover help aligned without spoken
  duplication, and end held presses when the control draws disabled.
- `R-J664B` (`crates/gui/farhelm-gui/src/session_list/INTERNALS.md`): Feed `unavailable.is_some()` and `DrawnStart` into
  `start_frame` on both surfaces so held clicks cannot fire across availability or target transitions.

### Must change

- **`R-T6SEX` (`CONTRACT/session-list.md`) — routine alignment following directly from settled behavior:**
  - _Current summary:_ "Restart/Replace is unavailable with a reason while no marked session could start, and waits
    during a host change. A row reached while the host change is in flight is not sent, and a row that by then shows
    another run or would get a different action is skipped with a line saying why. If the row of a failed session isn't
    listed by then, its Restart goes ahead without that check (accepted, R-4B1FS)."
  - _Planned new summary:_ "Restart/Replace is unavailable with a reason on both the marked bar and the combined marked
    menu while no marked session is free to start — including when every eligible marked session is already restarting,
    being replaced, or waiting its turn — and waits during a host change. A row reached while the host change is in
    flight is not sent, and a row that by then shows another run or would get a different action is skipped with a line
    saying why. If the row of a failed session isn't listed by then, its Restart goes ahead without that check
    (accepted, R-4B1FS)."
  - _Current detail:_ "While no marked session could start, the button is unavailable and says why. While a host change
    is in flight the button waits, with that reason as its help, and a row reached in that state is not sent; nor is a
    row whose state changed while it waited so that it now shows another run or would get something else, which says so
    instead. R-4B1FS says what happens to a session whose row isn't listed at its turn."
  - _Planned new detail:_ "While no marked session is free to start — including when every eligible marked session is
    already restarting, being replaced, or waiting its turn (even alongside other marked sessions that are unavailable
    for other reasons) — Restart/Replace is unavailable on both the marked bar and the combined marked menu and says
    why, re-enabling as soon as any marked session is free to start. While a host change is in flight the control waits,
    with that reason as its help, and a row reached in that state is not sent; nor is a row whose state changed while it
    waited so that it now shows another run or would get something else, which says so instead. R-4B1FS says what
    happens to a session whose row isn't listed at its turn." (Add the new regression test names to `enforced_by`.)
- **`R-QJK5S` (`CONTRACT/session-list.md`) — routine alignment following directly from settled behavior:**
  - _Current detail:_ "Retired containerized sessions are left out without a line and keep their marks, and so are
    sessions already restarting or being replaced. A session whose environment is being deleted, suspended, stopped or
    changing is left out with a line saying so."
  - _Planned new detail:_ "Retired containerized sessions are left out without a line and keep their marks, and so are
    sessions already restarting, being replaced, or waiting their turn when at least one other marked session is free to
    start or a press arrives before redraw (when every eligible marked session is already starting, Restart/Replace is
    disabled with a reason instead, R-T6SEX). A session whose environment is being deleted, suspended, stopped or
    changing is left out with a line saying so."

### Planning concern answers

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: No. Pure desktop GUI availability calculation on
  existing client-side `outcome::in_flight` state; changes no wire message, protocol version, persisted schema/file/
  default, restart survival, upgrade handoff, installer/updater/Mac bundle layout, or release-site request.
- CLI surface agents are taught / what an agent sees in its terminal: No.
- Outbound connection / credential / trust / destructive action: Yes (destructive-action UI availability for bulk
  Restart/Replace) — opened `CONTRACT/session-list.md`, `CONTRACT/destructive-consent.md`,
  `CONTRACT/sessions-restart.md`, and `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`. Tightens availability
  feedback on both surfaces; weakens no confirmation, Skip exception, or guard.
- Per-harness / per-provider branches outside maps: No (`resumes_claude` already uses `restart::uses_claude_sdk`).
- Short UI operations: Bulk Restart/Replace is intentionally non-modal because the spec explicitly requires pending bulk
  operations not to block opening sessions, marking other rows, Clear, or acting on other sessions (`R-JB2D0`,
  `R-NJQ00`, `R-849X5`), and queued per-host starts can take up to the 20-second host reply bound per session
  (`R-YRP81`, `R-FYHV7`). Overlap on the same already-starting sessions is prevented by per-session operation-store
  holds (`R-DEXZZ`), `DrawnStart::unavailable()` disabling the control on both surfaces while every eligible marked
  session is already starting (`R-T6SEX`), `ActionFrame` / `Button::disabled` held-click guards (`R-J664B`, `R-665XY`),
  and `bulk_start`'s `row.excluded(cx)` live silent-skip guard (`R-QJK5S`).

At execution, run the whole-stack spec-compliance review once at step 11 (`plans/.agents/executing.md`, "Executing one
plan", step 11) and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change that
needs the maintainer is a block. Verified local text and spec corrections do not restart ordinary code review, scope
reassessment, or unaffected runtime checks.

## Release note

No release note needed.
