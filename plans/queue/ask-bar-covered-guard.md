# Hold Back Direct-Agent Ask-Bar Guard While Covered, Inactive, or Hidden

Prevent RenderedAsk's 400 ms guard and per-option visibility presentation from arming while non-live, inert, behind a
focus-taking layer, in an inactive window, or hidden/parked, and update R-N40W8 and R-K1HWE.

## Goal

Execute the recorded triage outcome `## trailing-ask-bar-guard-arms-while-covered.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/ask-bar-covered-guard/01-ask-bar-covered-guard`, and draft PR on `scode/farhelm`.

`DirectAgentView::ask_bar` currently constructs `RenderedAsk`, starts its 400 ms `ASK_GUARD`, and satisfies per-option
`visible` `ActionFrame<bool>` while covered by `reconnect_card`, `inert_scrim`, a focus-taking modal/menu layer, an
inactive OS window, or another tab/parked session, and never resets on `went_live()`, `set_inert(false)`, or returning
to view. Centralize resets in `RenderedAsk::disarm()`, check `ticker::is_active(window, cx)` (NEVER raw
`window.is_window_active()`, which breaks headless Mutter under `R-ARD2Y`/`R-CFZV1`), add a lazy
`cx.observe_window_activation` observer, preserve `pick` for an unchanged request, and update `R-N40W8` and `R-K1HWE`.

### Acceptance criteria

- Add `RenderedAsk::disarm(&mut self)` replacing `shown_at = Rc::new(Cell::new(None))` (invalidating any pending
  `when_shown` callback without an extra counter) and clearing `visible` `ActionFrame`s and `pressed`, while preserving
  `pick` and `ScrollHandle`s.
- In `DirectAgentView::ask_bar` (`crates/gui/farhelm-gui/src/direct_agent/view.rs`), compute
  `uncovered = self.is_live() && !self.inert && !layers::focus_layer_open(window, cx) && ticker::is_active(window, cx)`
  (using `ticker::is_active(window, cx)` per `R-ARD2Y`/`R-CFZV1`/`R-SF45Q`, never raw `window.is_window_active()`),
  disarm when `!uncovered`, pass `uncovered && Self::whole(&scroll, index, window)` into `record_options`, and reject
  `ask_ready` while `layers::focus_layer_open(window, cx)` or `!ticker::is_active(window, cx)`.
- Call `disarm()` in `tab_hidden`, `set_inert`, and `went_live`, and register a lazy `cx.observe_window_activation`
  observer on `DirectAgentView` (outside prepaint, `R-6A4K7`) that disarms on deactivation and calls `cx.notify()` on
  activation.
- Update `R-N40W8` (`CONTRACT/direct-agents.md`) and `R-K1HWE` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`)
  — summary, detail, and `enforced_by` — plus `spec-lore/HISTORY.md` and
  `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` (`R-SMCM7`).
- Add deterministic in-process GPUI tests in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` covering all five
  transitions (non-live/reconnect card, inert scrim, focus-taking layer, window deactivation/activation via
  `ticker::set_active_override`, and `tab_hidden` / `SessionPane::park`), asserting guard/visibility reset and `pick`
  preservation.
- Remove `review_feedback_queue/trailing-ask-bar-guard-arms-while-covered.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-ask-bar-guard-arms-while-covered.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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

- Triage outcome `trailing-ask-bar-guard-arms-while-covered.md` (Q1, `fix spec+code`).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `crates/gui/farhelm-gui/INTERNALS.md` (`R-ARD2Y`, `R-CFZV1`, `R-6A4K7`, `R-RQX27`, `R-9CBSD`, `R-HSMRA`) and
  `components/INTERNALS.md` (`R-SF45Q`): MUST use `ticker::is_active(window, cx)` (not raw `window.is_window_active()`)
  and never call `cx.notify()` during prepaint.
- `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-X7RG1`, `R-RWZ0K`): `layers::focus_layer_open` covers modals/menus
  without falsely treating the never-focus slash popover as covering the ask bar.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Use one `RenderedAsk::disarm()` helper called from `tab_hidden`, `set_inert`, `went_live`, deactivation, and
  `!uncovered` in `ask_bar`, reusing `Rc<Cell<Option<...>>>` replacement and existing `ActionFrame<bool>` in
  `record_options` with zero new counters or window-activation subsystems.

## Implementation outline

Add `RenderedAsk::disarm()` and a lazy `cx.observe_window_activation` observer on `DirectAgentView`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs`), gate `ask_bar`, `record_options`, and `ask_ready` on
`is_live() && !inert && !layers::focus_layer_open(window, cx) && ticker::is_active(window, cx)`, update `R-N40W8` and
`R-K1HWE` + `HISTORY.md`, and add GPUI tests for all five transitions.

### Planned paths

- `crates/gui/farhelm-gui/src/direct_agent/view.rs`
- `crates/gui/farhelm-gui/src/direct_agent/tests.rs`
- `CONTRACT/direct-agents.md`
- `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`
- `spec-lore/HISTORY.md`
- `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`

### Planned PR

1. **`plan/ask-bar-covered-guard/01-ask-bar-covered-guard`** — implements
   `## trailing-ask-bar-guard-arms-while-covered.md` (`fix spec+code`), including any listed spec/manifest/history
   updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and
   changelog fragment (if required).

### Validation

- Run targeted GPUI tests in `direct_agent::tests` via `python3 scripts/record-test-run.py`.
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
`cargo xtask records path plan/ask-bar-covered-guard` (`plans/.agents/outside-files.md`, "Files outside the repository")
and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/ask-bar-covered-guard/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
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
`farhelm-plan-ask-bar-covered-guard-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the `plan/ask-bar-covered-guard` record directory). Watch the
executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the executing
session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second interval
with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor pair, Codex's
`skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run `watchdog check` before
launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal` requires; and stop owned
monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/ask-bar-covered-guard/01-ask-bar-covered-guard`. Keep the PR a draft —
never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on top. Before
every push of a bookmark, confirm `queue status` still shows your claim id and push `plan/ask-bar-covered-guard` and
`executor` records first (`plans/.agents/outside-files.md`, "When records are pushed").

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

Record consequential implementation choices in `plan/ask-bar-covered-guard`'s `log.md` with a scannable `DECISION` label
and the alternatives considered.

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

The goal is achieved when draft PR `plan/ask-bar-covered-guard/01-ask-bar-covered-guard` exists on GitHub, satisfies all
acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate, passes its
combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text changed), and
passes targeted validation. Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step
11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/view.rs CONTRACT/direct-agents.md crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md
```

### Must honor

- `R-ARD2Y`, `R-CFZV1`, `R-6A4K7`, `R-RQX27`, `R-9CBSD`, `R-HSMRA` (`farhelm-gui/INTERNALS.md`) & `R-SF45Q`
  (`components/INTERNALS.md`): Use `ticker::is_active(window, cx)`, never `window.is_window_active()`, and no
  `cx.notify()` in prepaint.
- `R-7Q1B1`, `R-40VYY` (`direct_agent/INTERNALS.md`), `R-CZFGC`, `R-P8XKC`, `R-F20D9` (`direct_agent/CONTRACT.md`):
  Preserve scroll-stop layout, ticks leaving guard/`pick` alone, and parked silence.
- `R-G9KB0`, `R-YT23K`, `R-P2EH0` (`CONTRACT/helm-connection.md`), `R-TS3VJ`, `R-DT3YT` (`prompt/CONTRACT.md`): Action
  presentation gates hold.
- `R-1Q5TH`, `R-9K1CK`, `R-REG31`, `R-RPNXY`, `R-Y35VV` (`CONTRACT/keyboard-focus.md`), `R-X7RG1`, `R-RWZ0K`
  (`layers/CONTRACT.md`), `R-6VHWT` (`CONTRACT/voice-dictation.md`): Never-focus slash popover does not block ask bar;
  dictation precedence holds.

### Must change

**`R-N40W8`** (`CONTRACT/direct-agents.md`) — _covered by maintainer Q1 decision in `TRIAGE_OUTCOMES.md`_:

- **Current summary:**
  ``A pending permission request pins above the editor showing the exact untruncated action and options; keys and clicks act only on the shown request and option on the current connection after a 400 ms guard, requiring fresh keypresses (`Alt+1/2/3` with a draft; guard reset and empty-editor rules in detail). An answer key consumed by dictation (R-6VHWT) neither answers nor selects an option.``
- **Proposed summary:**
  ``A pending permission request pins above the editor showing the exact untruncated action and options; keys and clicks act only on the shown request and option on the current connection after a 400 ms guard measured from an uncovered, visible presentation in an active window, requiring fresh keypresses (`Alt+1/2/3` with a draft; guard reset, visibility and empty-editor rules in detail). An answer key consumed by dictation (R-6VHWT) neither answers nor selects an option.``
- **Current detail (para 2):**
  `Keys and clicks apply only to the displayed request and option on the same connection. An ambiguous or stale choice does nothing. The 400 ms guard applies to both keys and clicks. It starts again when the request is presented on a new connection or a new request, changed action, changed details or changed or reordered answers appear. An unchanged redraw leaves the guard alone.`
- **Proposed detail (para 2):**
  `Keys and clicks apply only to the displayed request and option on the same connection. An ambiguous or stale choice does nothing. The 400 ms guard applies to both keys and clicks, and neither the guard nor per-option visibility presentation arms while the ask bar is covered (by a reconnect card, an inert dimmed surface, or a focus-taking dialog, menu or popover), while the window is inactive, or while the surface is hidden behind another tab or parked out of view. Returning to an uncovered, active view restarts the guard and requires fresh per-option presentation while keeping the highlighted option for an unchanged request. The guard also starts again when the request is presented on a new connection or a new request, changed action, changed details or changed or reordered answers appear. An unchanged uncovered redraw in an active window leaves the guard alone.`

**`R-K1HWE`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _covered by maintainer Q1 decision in
`TRIAGE_OUTCOMES.md`_:

- **Current summary:**
  ``Beyond R-N40W8, read answer keys in root `capture_key_down` and editor arrow/Enter hooks against the executor clock's 400 ms guard; ignore repeats, IME composition, and plain keys without native key identity (mapping resets in detail). Keys and clicks require a wholly visible, presented option. A key scrolls to a hidden answer without taking it.``
- **Proposed summary:**
  ``Beyond R-N40W8, read answer keys in root `capture_key_down` and editor arrow/Enter hooks against the executor clock's 400 ms guard; ignore repeats, IME composition, and plain keys without native key identity (mapping, cover, inactivity and hide resets in detail). Keys and clicks require a wholly visible, presented option in an uncovered active window. A key scrolls to a hidden answer without taking it.``
- **Current detail (para 1, sentences 4–9):**
  ``Every one checks the guard against `cx.background_executor().now()`, the clock the tests advance, from presentation of the current request and checks composition. Keys and clicks act only on that same connection, request, action details and ordered choices. Rebuild the option mapping and restart the 400 ms guard on any change to them. Identical redraws keep the guard. Refuse ambiguous or stale answers. A new connection that shows the identical request restarts the guard but keeps the highlighted answer. A change to the request puts the highlight back on its first answer.``
- **Proposed detail (para 1, sentences 4–10):**
  ``Every one checks the guard against `cx.background_executor().now()`, the clock the tests advance, from uncovered presentation of the current request in an active window (`ticker::is_active`, honoring R-ARD2Y rather than raw `window.is_window_active()`), and checks composition. Keys and clicks act only on that same connection, request, action details and ordered choices while live, not inert, not behind a focus-taking layer (`layers::focus_layer_open`), and in an active window. Rebuild the option mapping and restart the 400 ms guard on any change to them. Covering, deactivating, or hiding the surface (`!is_live()`, `inert`, `layers::focus_layer_open`, `!ticker::is_active`, `tab_hidden`, and window deactivation) disarms `shown_at`, per-option `visible` presentation, and pending `pressed` clicks while preserving `pick`, so returning to an uncovered active view (`went_live`, `set_inert(false)`, layer close, window activation, or returning from a hidden tab/parked session) restarts the 400 ms guard and requires fresh per-option presentation. Identical uncovered redraws in an active window keep the guard. Refuse ambiguous or stale answers. A new connection that shows the identical request restarts the guard but keeps the highlighted answer. A change to the request puts the highlight back on its first answer.``
- **Current detail (para 3, sentences 1–2):**
  `Require the target button wholly visible and presented in the options viewport for all shortcuts above, editor Enter, a focused button's Enter or Space, and clicks. Check again after scrolling, resize or reconnect.`
- **Proposed detail (para 3, sentences 1–2):**
  `Require the target button wholly visible and presented in the options viewport of an uncovered, active view for all shortcuts above, editor Enter, a focused button's Enter or Space, and clicks. Check again after scrolling, resize, reconnect, cover/inert transitions, window activation, or tab/session return.`
- Also update `enforced_by` on `R-N40W8` and `R-K1HWE` with the new GPUI transition tests and record the maintainer Q1
  decision (`R-SMCM7`) in `spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (tightens direct-agent permission approval guard; opened
  `CONTRACT/direct-agents.md`, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`,
  `crates/gui/farhelm-gui/INTERNALS.md`); all others **No**.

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
