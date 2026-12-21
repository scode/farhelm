# Plan: Microphone icon for Voice settings

## Goal

Add a Farhelm-authored microphone icon (`Icon::Microphone`) to the desktop app's bundled icon set, replace the
placeholder `Icon::Metered` gauge icon on **Settings → General → Voice**, and display the microphone icon beside the
**Mic** button label in the session details bar and beside the microphone name in the voice recording pill chip.

Verbatim TODO entry addressed (remove in the PR):

> **Vendor a microphone icon for the desktop app and use it on Settings → General → Voice.** Add a microphone glyph to
> the desktop app's vendored icon set (updating `THIRD_PARTY_NOTICES.md` if required by the icon source's license) and
> replace the placeholder `Icon::Metered` gauge icon on `Section::Voice` (`crates/gui/farhelm-gui/src/settings.rs`) and
> any matching voice UI chrome. From plan `voice-dictated-prompts`.

### Acceptance criteria

1. `crates/gui/farhelm-gui/assets/icons/microphone.svg` exists with the maintainer-approved classic studio microphone
   geometry (Farhelm's own original 14×14 stroke SVG, `currentColor`, `stroke-width="1.2"`, round caps and joins).
2. `Icon::Microphone` is registered in `crates/gui/farhelm-gui/src/assets.rs` (`Icon`, `Icon::ALL`, `Icon::path`,
   `Assets::bytes`, and module documentation). `Icon::Metered` stays bundled and untouched for the host rail's
   metered-hosts indicator.
3. `Section::Voice` in `crates/gui/farhelm-gui/src/settings.rs` uses `Icon::Microphone`, updating both the 20 px
   Settings navigation tile and the 32 px Voice page heading tile in dark and light appearances.
4. `voice::overlay::Picker` in `crates/gui/farhelm-gui/src/voice/overlay.rs` renders `Icon::Microphone` beside the
   `"Mic"` label in the session details bar (`Picker(None)`) and beside the truncated device name in the recording pill
   chip (`Picker(Some(label))`), while preserving accessibility labels, tooltips, compact bar height, and the 720×560
   direct-agent permission-request layout budget.
5. `THIRD_PARTY_NOTICES.md` and `farhelm_gui::PORTED_CODE_NOTICES` are unchanged (because the SVG is original
   Farhelm-authored artwork).
6. All affected desktop GUI screenshot goldens in `crates/gui/farhelm-gui/tests/goldens.txt` are updated and published
   after visual inspection, `crates/gui/farhelm-gui` tests and `cargo clippy` pass, and the covered TODO entry is
   removed from `TODO.md`.

## Decisions already made

1. **Icon geometry (maintainer choice, 2026-12-21):** Candidate A — classic outlined studio microphone, Farhelm's own
   original 14×14 stroke SVG matching Settings → General neighbors (`sessions.svg`, `terminal.svg`, `lock.svg`, etc.),
   with this exact SVG content:

   ```xml
   <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="1.6" width="4" height="6.4" rx="2"/><path d="M3.1 6.3a3.9 3.9 0 0 0 7.8 0M7 10.2v2.2M4.8 12.4h4.4"/></svg>
   ```

   Because this is Farhelm's own artwork (like `Icon::Farhelm`, `Icon::Clipboard`, and `Icon::Metered`), no third-party
   license notice is added.
2. **Voice chrome placement (maintainer choice, 2026-12-21):** Use `Icon::Microphone` on **Settings → General → Voice**
   AND beside `"Mic"` in the session details bar button (`voice::overlay::Picker(None)`) AND beside the microphone
   device name in the recording pill chip (`voice::overlay::Picker(Some(label))`).
3. **Delegation mode:** No-workhorse mode (the executing session works at its own model and effort; same-model
   sub-agents allowed).
4. **Per-PR review gate (maintainer choice, 2026-12-21):** Single fresh-context **Opus 5.5** agent at **high** effort
   with the general review charter below.
5. **Release note (maintainer choice, 2026-12-21):** `No release note needed.` (recorded verbatim in `## Release note`).

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer request and settled decisions:** Original TODO entry above plus the 2026-12-21 planning answers:
  Candidate A SVG geometry, Settings + `"Mic"` button + recording-pill chip placement, Opus 5.5 high review gate, and
  `No release note needed.`.
- **Binding repository constraints:**
  - Bundled SVG asset ownership and compile-time inclusion (`crates/gui/farhelm-gui/src/assets.rs`, `R-5HAG9`,
    `R-F8C4B`, `R-ZXHK1`).
  - Settings section tile tinting and dark/light theming (`R-N04HD`, `R-AP3N5`, `R-4YYYY`).
  - Session details bar compact height, macOS-only gating, full-width pinning, and Tab order (`R-F7DP1`, `R-2RQ74`,
    `R-HD5JQ`, `R-VZAZZ`, `R-4J7VJ`, `R-NJES0`).
  - Direct-agent 720×560 permission-request layout budget (`R-F20D9`, `R-N40W8`) and voice pill layout (`R-EF4P7`,
    `R-PPJJJ`).
  - Host rail metered indicator must keep `Icon::Metered` (`R-K8ZS0`).
  - Code-PR golden updates (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report"; `.agents/validation.md`).
- **Planner-proposed implementation choices:**
  - Single PR (`plan/voice-microphone-icon/01-microphone-icon`) because adding one 245-byte SVG, wiring two existing
    call sites, and updating goldens is one cohesive visual change.
  - Reuse `components::Button::icon(Icon::Microphone)` on `voice::overlay::Picker` rather than building custom button
    markup; verify that `Picker(Some(label))` with the leading icon still fits inside `overlay::composer_room` and the
    720×560 direct-agent asking+recording tests (if adding the icon causes extra wrapping in the 320 px pane floor, trim
    `max_w(px(134.))` in `overlay.rs` by the icon + gap width so the pill stays within its existing height budget).

### Single PR breakdown

**PR 1 (`plan/voice-microphone-icon/01-microphone-icon`):**

1. Create `crates/gui/farhelm-gui/assets/icons/microphone.svg` with the exact Candidate A SVG above.
2. Register `Icon::Microphone` in `crates/gui/farhelm-gui/src/assets.rs` (`Icon` enum, `Icon::ALL`, `Icon::path`,
   `Assets::bytes`, and module docs explaining it is Farhelm's own 14×14 / 1.2-stroke drawing needing no third-party
   notice).
3. Update `Section::Voice => Icon::Microphone` in `crates/gui/farhelm-gui/src/settings.rs`.
4. Add `.icon(Icon::Microphone)` to `voice::overlay::Picker` in `crates/gui/farhelm-gui/src/voice/overlay.rs` (verifying
   how `Button` renders `.icon(...)` together with `.content(...)` on `Picker(Some(label))` and adjusting `max_w` only
   if needed to preserve `composer_room` and 720×560 direct-agent tests).
5. Run narrow GUI tests (`assets`, `settings`, `voice`, `session_pane`, `direct_agent` voice/asking tests) and
   `cargo clippy --all-targets -- -D warnings` (never `--workspace`, per `R-WKWRY`).
6. Regenerate and visually inspect affected GUI goldens (`scripts/check-gui-goldens.py --update`, inspect rendered
   `settings-voice`, `settings-voice-rebinding`, `voice-input`, and representative Settings/session-pane diffs, then
   `scripts/gui-goldens.py publish` to update `crates/gui/farhelm-gui/tests/goldens.txt`).
7. Remove the covered TODO entry from `TODO.md`. Follow `AGENTS.md`, "Changelog fragments" for amending unreleased work:
   voice dictation has not shipped yet (`releasing/changelog.d/voice-dictation.md`), so edit that unreleased fragment if
   appropriate or add a `kind: none` fragment noting it replaces the unreleased placeholder icon before Voice first
   ships, and validate with `python3 releasing/check-changelog.py format`.

## Scope reassessment

Before implementing a substantial departure from the outline, use a fresh-context review (at the executing agent's own
model and effort) with this exact planning charter:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure. Repeated corrective
reviews of the same component also require reassessing its necessity before another repair round. Same-model sub-agents
receive bounded units within the outline; unapproved new mechanisms are outside their task.

## The checkout

This goal runs inside a checkout of the `scode/farhelm` GitHub repository (any remote pointing at `scode/farhelm`,
whether SSH or HTTPS, with or without `.git`). The checkout is the nearest Git worktree or jj workspace containing the
executing session's working directory (a `.git` file counts as well as a `.git` directory). Confirm this before the
resume protocol; if the nearest checkout is not `scode/farhelm`, stop, write nothing, and report the mismatch. Every
project file path in this plan is relative to the checkout root the executing session runs in.

## Resume protocol

Right after confirming the checkout and claiming the plan per `plans/.agents/executing.md`, resolve the plan's record
directory with `cargo xtask records path plan/voice-microphone-icon` (`plans/.agents/outside-files.md`, "Files outside
the repository"). Invoke the `agent-resumeable` skill with that directory's `log.md`. If `log.md` already exists, read
it in full and cross-check it against GitHub (`plan/voice-microphone-icon/*` PRs) and local VCS state per
`plans/.agents/executing.md`, steps 5–7, rather than starting over. If it does not exist, this is a fresh start.

## Execution mode

No-workhorse mode applies for the entire run. Do not send any unit of the executing agent's own decomposition to a
weaker model or a lower effort than the executing session's own. Do not invoke, load, or follow `scode-galaxy-brain` or
`scode-model-routing` at any point (if `scode-galaxy-brain` is already active when the run starts, this explicit
no-workhorse choice is the maintainer's instruction to stop it).

Same-model, same-effort sub-agents are allowed when useful for speed without costing quality; launch them natively or
via `scode-harness-shellout`. The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (the resume
check, cold reads of Blocked questions and reports, the spec-compliance review, and the user-facing text review if
applicable) are exempt from any delegation restriction and are never routed through `scode-galaxy-brain`.

## PR discipline

- Follow the `jjstack` skill and `plans/.agents/executing.md` (steps 6, 8, 9, and 11).
- Build on `main@origin` from step 6 (or this plan's own open PRs on resume, never another plan's PRs); do not rebase
  onto `main@origin` mid-run or before delivery.
- Use bookmark `plan/voice-microphone-icon/01-microphone-icon`. Keep PRs as drafts; never mark a PR ready and never
  merge. Restructure existing PRs of this plan instead of stacking fixups on top.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (including
  `python3 scripts/record-test-run.py` for runtime tests and `.agents/test-authoring.md` for test changes).
- Never edit `plans/`. Never edit user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md`
  when relevant) or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").
- Remove the covered TODO entry from `TODO.md` in the final code PR.

## Review gate

Before finishing the PR, run an independent review by a single fresh-context **Opus 5.5** agent at **high** effort
(explicit pinned-model demand, launched natively when available or via `scode-harness-shellout` without hardcoding a
launch command here). Give the reviewer no conversation context — only the checkout root, commit range/bookmark, private
findings output path in scratch space, and this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every valid finding before moving on.

## Resource watchdog

Right after the resume protocol and before any build, test, or delegation, start the `scode-build-goal` skill's
`scripts/watchdog` script (resolved with `realpath` at run time) to monitor memory and disk for the rest of the run:

- **Status file:** `farhelm-plan-voice-microphone-icon-watchdog.json` in the parent directory of the executing checkout
  (derived per `scode-build-goal`, "Placing the files" — never inside the `plan/voice-microphone-icon` record
  directory).
- **Watched paths:** `--path` for the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, the executing session's scratch directory under `/tmp/farhelm-tmp/<id>/`, and any worktree/build directory on
  another filesystem. Interval: 60 seconds; default alert thresholds.
- **Harness mechanics & verification:** Follow the `scode-build-goal` skill's "Resource watchdog" section for the
  executing harness (Claude Code Monitor, Codex `skillette-codex-wake-on-exit`, or plain background fallback), verifying
  on throwaway scratch files with `--interval 5` before starting the real monitors. Run `watchdog check --status <file>`
  before every workload launch and at natural boundaries. Act immediately on `ALERT`, `WORSE`, `STALE`, or `ERROR` per
  the skill, and stop the owned monitors at plan close (`plans/.agents/executing.md`, step 12).

## Decision logging

Log any consequential implementation decision in `plan/voice-microphone-icon`'s `log.md` with a scannable `DECISION`
label and the alternatives considered.

## Unattended fallback

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"). Never ask the maintainer anything in
conversation — no direct questions, no harness question-tool prompts, no optional follow-up offers, and no waiting for
confirmation. Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION`.
If a required decision exceeds the agreed scope, weakens a guarantee, or requires a maintainer-gated spec change not
listed in `## Spec compliance`, push consistent work and block per `plans/.agents/executing.md`, step 10. Record things
the maintainer should know and non-blocking follow-ups as statements in the delivery report.

## Done criterion

The goal is done when the single draft PR (`plan/voice-microphone-icon/01-microphone-icon`) exists on GitHub, satisfies
all acceptance criteria and the latest `## Decisions` entry (if any), and has passed its Opus 5.5 high review gate,
required validation, and spec-compliance / user-facing text checks (`plans/.agents/executing.md`, steps 8 and 11).
Delivering the report is the executor's closing step, not part of this goal.

## Spec compliance

Reviewed at planning against
`scripts/spec-for crates/gui/farhelm-gui/src/assets.rs crates/gui/farhelm-gui/src/settings.rs crates/gui/farhelm-gui/src/voice/overlay.rs crates/gui/farhelm-gui/src/session_pane/details.rs`
and `scripts/spec-for --part voice-dictation`.

During execution, follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review" (for this one-PR plan, one spec review commissioned for both
step 8 and step 11 scopes satisfies both steps). Any unlisted rule change that meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified local text and
spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-WT484`, `R-8YPZK`, `R-973H7` (`INTERNALS.md`), `R-WTHDF` (`crates/gui/CONTRACT.md`), `R-NHE74` / `R-6SWP4`
  (`CONTRACT/desktop-chrome-and-ui.md`), `R-TJG0J` (`SHARED/test-automation-bridge.md`): Ship only the original
  Farhelm-authored Candidate A SVG; add no third-party source or notice.
- `R-N04HD`, `R-AP3N5`, `R-4YYYY` (`CONTRACT/settings-and-preferences.md`): Keep `microphone.svg` using `currentColor`
  so `Section::tile` tints it in dark and light appearances (selected and unselected), keeping Voice under General.
- `R-ZXHK1` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): No hard-coded SVG colors; update and publish all
  affected GUI screenshot goldens in `crates/gui/farhelm-gui/tests/goldens.txt`.
- `R-F7DP1`, `R-2RQ74`, `R-HD5JQ`, `R-VZAZZ` (`CONTRACT/session-view.md`, `CONTRACT/desktop-chrome-and-ui.md`): Keep the
  session details bar microphone button compact, macOS-only, pinned at full width (`flex_none()`), and in Tab order
  after the copy fields.
- `R-F20D9`, `R-N40W8` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, `CONTRACT/direct-agents.md`): Keep the
  recording pill with the leading microphone icon within `overlay::composer_room` and the 720×560 permission-request
  layout tests.
- `R-PPJJJ`, `R-EF4P7`, `R-WJQ5D`, `R-07RYQ`, `R-GP73S`, `R-KJ5VF` (`CONTRACT/voice-dictation.md`,
  `crates/gui/farhelm-gui/src/voice/CONTRACT.md`, `CONTRACT/security.md`, `CONTRACT/settings-and-preferences.md`,
  `CONTRACT/global.md`): Preserve shared microphone selection, escaped device names, compact pill layout (no PTY
  resize), and failure notices.
- `R-4J7VJ`, `R-NJES0` (`CONTRACT/desktop-chrome-and-ui.md`, `crates/gui/farhelm-gui/src/components/CONTRACT.md`): Keep
  accessible names (`"Choose microphone"` / `"Microphone: <label>"`), hover help, and `Role::Button` intact.
- `R-K8ZS0` (`CONTRACT/hosts-ui.md`): Keep `Icon::Metered` registered and bundled for the host rail.
- `R-5HAG9`, `R-QDBET`, `R-WKWRY`, `R-F8C4B` (`INTERNALS.md`, `crates/INTERNALS.md`,
  `crates/gui/farhelm-gui/INTERNALS.md`): Keep the SVG bundled via `include_bytes!` in `assets.rs` with clippy clean.

### Must change

None.

### Planning checklist of concerns

- `R-3BX7G` (helm–supervisor wire protocol): no — GUI asset and rendering only.
- `R-6D400` (terminal/agent host wire): no.
- `R-RDJKN` (release site / feedback fetches): no — compiled via `include_bytes!`.
- `R-ZM4W8` (restart persistence / schema / defaults): no.
- `R-QMPWJ` (older session / resumed conversation compatibility): no.
- `R-C5698` (installer / updater / Mac bundle / release site): no.
- Wire/storage/snapshot cross-version formats: no (`tests/goldens.txt` pins GUI visual baselines only).
- Restart survival / update handoff: no.
- Installer/updater/Mac bundle/release site: no.
- CLI surface / agent terminal: no.
- Outbound connections / credentials / trust / destructive actions: no.
- Per-harness or per-provider branches outside `AGENTS.md`, "Code rules": no.

## Release note

No release note needed.
