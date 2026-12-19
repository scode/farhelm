# Unpin the New terminal (`+`) button when tabs fit

## Goal

Move the session tab strip's New terminal (`+`) button back beside the rightmost tab when the open tabs fit in the
strip, while keeping the overflow controls and `+` pinned at the strip's right end once shell tabs overflow and keeping
the tunnel pill right-aligned beside the header actions. To prevent a second pointer click at `+`'s old spot from
accidentally closing the brand-new tab through its left-slot hover close button (`×`), disarm a newly opened tab's
hover-close `×` until the pointer leaves that tab once, while keeping keyboard focus, Tab order, and `Cmd+W` /
`Ctrl+Shift+W` working immediately.

Verbatim TODO entry addressed (remove from `TODO.md` in the final code PR):

> - **Revisit pinning New terminal at the right end of the session's tab area.** On 2026-11-27 the landing monitor,
>   landing `terminal-tab-hover-close` (#5096), blocked it because pressing `+` (New terminal) twice without moving the
>   pointer pressed the new tab's close button the second time (the new tab's left slot lands where `+` was), and
>   answered the block on your behalf: `+` stays at the right end of the space the tabs can use, just left of the tunnel
>   pill, so adding a tab never moves it. With few tabs open it sits away from them, with empty space between. The
>   alternatives were putting `+` left of the shell tabs (beside the first tab's close slot), disarming a new tab's
>   close button until the pointer leaves it, or landing as built. From plan `terminal-tab-hover-close`.

### Acceptance criteria

- When tabs fit without overflowing (`!drawn.shown`), the main tab, shell tabs, divider, and New terminal (`+`) sit
  together on the left side of the strip with no empty gap between the rightmost tab and `+`, and the empty strip space
  to the right of `+` remains draggable macOS title-band background (`R-N25GD`, `R-656ZK`).
- When shell tabs overflow (`drawn.shown`), only the shell tabs scroll between the main tab and the overflow controls,
  and the overflow controls (`<`, `>`, all-tabs button) plus divider and `+` stay pinned at the strip's right edge
  (`R-VH1YW`, `R-K22R4`, `R-HGPC9`, `R-8WE9J`). Widening the pane or closing tabs so tabs fit again hides the overflow
  controls cleanly without oscillating and returns `+` beside the rightmost tab (`R-Q3KK7`, `R-4NQ05`).
- In a narrow strip (for example, 650 px beside a tunnel pill), the narrow-strip fallback (`StripLayout::Scrolling`,
  `R-E6XQE`) continues to scroll the main tab, shell tabs, and `+` together.
- The tunnel pill remains right-aligned beside the right header actions (`R-AJBAY`, `R-81NFE`, `R-57121`, `R-C4V0D`).
- When a pointer click on `+` opens a shell tab, that newly opened tab's left-slot `×` stays hidden and ignores pointer
  hover, hover tooltip, and pointer clicks until the pointer leaves that tab once (preventing a stationary second click
  from opening a close confirmation or killing the tab under `R-CR7XB` Skip session confirmations). Presses over the
  disarmed slot stay claimed so they never start macOS title-band drag/zoom (`R-N25GD`, `R-656ZK`). Moving the pointer
  off that tab and back arms `×` normally. Keyboard focus, Tab order (`R-Z8SP5`), and `Cmd+W` / `Ctrl+Shift+W`
  (`R-453WA`) work immediately on the newly opened tab without waiting for pointer leave.
- `CONTRACT/terminal-tabs.md` (`R-VH1YW` and `R-Z8SP5`) and `spec-lore/HISTORY.md` record the settled behavior, stale
  pinned-right comments in `fit.rs` and `set.rs` are updated, GUI unit/header/desktop tests pass, affected golden scenes
  are updated, and the TODO entry is removed.

## Decisions already made

Settled with the maintainer on 2026-12-19:

1. **Placement and double-click collision (Option A):** Unpin `+` when tabs fit so it hugs the rightmost tab, keep `+`
   and overflow controls pinned at the strip's right edge when shell tabs overflow, and disarm a newly opened tab's
   hover-close `×` until the pointer leaves that tab once.
2. **Tunnel pill alignment:** Keep the tunnel pill right-aligned beside the header actions (preserve full-width
   `strip_box` and `STRIP_ID` so `strip_bounds` and header width sharing remain unchanged).
3. **Product rule wording (`R-VH1YW`, `R-Z8SP5`):** Approved the exact proposed wording for `CONTRACT/terminal-tabs.md`
   recorded under `## Spec compliance` below.
4. **Per-PR review gate:** Fresh-context **Opus 5.5 at high effort** with the general review charter below.
5. **Release note:** Maintainer-authored entry recorded verbatim under `## Release note`.

## Implementation outline and requirement sources

Requirements come from three distinct sources: (a) the maintainer's verbatim TODO entry and 2026-12-19 settled decisions
above, (b) binding repository constraints in `CONTRACT/`, `INTERNALS.md`, and module contracts listed under
`## Spec compliance`, and (c) planner-proposed implementation choices below.

Reuse existing strip mechanisms rather than building parallel state: keep `strip_box` in
`crates/gui/farhelm-gui/src/session_pane/header/fit.rs` and `STRIP_ID` in `crates/gui/farhelm-gui/src/terminal/set.rs`
full-width (`flex_auto()`) so `StripLayout::at`, `OverflowTier::at`, and tunnel pill sharing stay unchanged; keep `lead`
growing (`flex_auto()`) while `drawn.shown` is `true` so `Overflow::settle_overflow`
(`controls.right() - viewport.left()`) continues measuring available room without controls accurately (never dropping
`flex-grow` from `lead` while overflow controls are shown, which would trap overflow controls on screen forever); and
piggyback the disarmed-close tracking on `self.opened` and existing `TabHover` in `TerminalSet` rather than adding a
parallel async-open or hover-tracking subsystem.

### Single PR (`plan/new-terminal-button-placement/01-hug-rightmost-tab`)

Keep layout, disarmed-close guard, spec updates, test updates, golden updates, and TODO removal in one PR so golden and
layout tests stay green on every commit.

Touched paths: `crates/gui/farhelm-gui/src/terminal/set.rs`, `crates/gui/farhelm-gui/src/terminal/set/tests.rs`,
`crates/gui/farhelm-gui/src/session_pane/header/fit.rs` (comments only),
`crates/gui/farhelm-gui/src/session_pane/header_tests.rs`, `crates/gui/farhelm-gui/src/desktop/tests.rs`,
`crates/gui/farhelm-gui/src/goldens/terminal.rs`, `crates/gui/farhelm-gui/tests/goldens.txt`,
`CONTRACT/terminal-tabs.md`, `spec-lore/HISTORY.md`, `TODO.md`, and an optional pointer note in `website/docs-notes.d/`.

- **Strip flex layout (`crates/gui/farhelm-gui/src/terminal/set.rs`):**
  - Keep `STRIP_ID` and `strip_box` (`fit.rs`) full-width (`flex_auto()`, `min_w_0`) so `strip_bounds` and the
    right-aligned tunnel pill stay unchanged (`R-0MFXQ`, `R-SHDSF`, `R-A9CWW`).
  - Change `tabs` — and `lead` only when `!drawn.shown` — from `flex_auto()` (`flex-grow: 1`) to shrinkable non-growing
    flex (`flex-grow: 0; flex-shrink: 1; flex-basis: auto`, keeping `min_w_0`). Keep `lead` as `flex_auto()` whenever
    `drawn.shown` is `true` (or equivalently compute available room in `settle_overflow` from `strip_bounds` while still
    pinning `controls` and `+` at `strip.right()` during overflow) so `Overflow::settle_overflow` hides overflow
    controls immediately once tabs fit without them (`R-8WE9J`, `R-Q3KK7`, `R-4NQ05`).
- **Disarmed hover-close on newly opened tabs (`crates/gui/farhelm-gui/src/terminal/set.rs`):**
  - Piggyback on `self.opened` and `TabHover` to record a tab opened by clicking `+` as hover-close-disarmed until the
    pointer leaves that tab once (also handling the case where the pointer already moved away before the async `POST`
    completed, so a tab that mounts without the pointer over it is not left spuriously disarmed).
  - While disarmed: do **not** use `.disabled(true)` on the close `IconButton` (which would break Tab order and keyboard
    activation under `R-Z8SP5`); keep `revealed` false for pointer hover (keyboard focus, open confirmation, and close
    in flight still reveal and activate it), ignore pointer clicks on the hidden `×` (while still stopping propagation /
    claiming the press so macOS title-band drag/zoom cannot start under `R-N25GD`/`R-656ZK`), and suppress the hidden
    `×`'s `"Close Terminal N..."` tooltip while disarmed so hovering the terminal mark shows truthful help (`R-4J7VJ`).
- **Comments (`fit.rs`, `set.rs`, `goldens/terminal.rs`, `header_tests.rs`):**
  - Update comments in `crates/gui/farhelm-gui/src/session_pane/header/fit.rs` (around lines 88–90, 99–101),
    `crates/gui/farhelm-gui/src/terminal/set.rs` (around lines 69–74, 150–156, 566–568, 1674–1684, 1990–1995, 2046–2048,
    2500–2503), `crates/gui/farhelm-gui/src/goldens/terminal.rs` (around lines 480–481), and
    `crates/gui/farhelm-gui/src/session_pane/header_tests.rs` (around lines 3099–3100) that restate the superseded
    always-pinned-right contract so they describe local layout mechanics and cite `R-VH1YW`.
- **Spec updates (`CONTRACT/terminal-tabs.md`, `spec-lore/HISTORY.md`):**
  - Update `R-VH1YW` and `R-Z8SP5` to the approved wording under `## Spec compliance` and update their `enforced_by`
    test lists. Record the 2026-12-19 maintainer confirmation in `spec-lore/HISTORY.md` (`R-SMCM7`).
- **Tests and goldens:**
  - Update `crates/gui/farhelm-gui/src/terminal/set/tests.rs`: verify `+` hugs the rightmost tab when tabs fit, pins at
    the strip's right end when overflowing, hides overflow controls and returns `+` beside the rightmost tab when
    widening/closing out of overflow, and verify all disarmed-close invariants (hidden `×`, no `"Close Terminal N..."`
    tooltip, second click at `+`'s spot does not ask or close with Skip confirmations off or on, pointer-leave re-arms
    `×`, Tab focus and `Cmd+W`/`Ctrl+Shift+W` work immediately).
  - Update `crates/gui/farhelm-gui/src/session_pane/header_tests.rs` (including
    `a_wide_pane_keeps_the_ordinary_actions_beside_a_pill`, verifying `+` hugs the rightmost tab while the tunnel pill
    stays right-aligned, and keeping `many_tabs_keep_new_terminal_in_view_at_the_strips_end`,
    `overflow_controls_settle_beside_a_pill_at_every_width`, and
    `a_narrowed_strip_keeps_its_tabs_reachable_at_650_pixels` green).
  - Update `crates/gui/farhelm-gui/src/desktop/tests.rs`
    (`the_top_rows_tabs_keep_their_presses_live_or_inert_and_the_strip_around_them_drags`) to probe the draggable empty
    strip area to the right of `+` and confirm pressing/dragging over a disarmed `×` slot does not drag the window.
  - Update affected golden scenes (`session-toolbar`, `stop-and-suspend-outcomes`, `terminal-cut-session-row` in
    `crates/gui/farhelm-gui/src/goldens/terminal.rs` and `crates/gui/farhelm-gui/tests/goldens.txt`).
- **Docs boundary & TODO cleanup:**
  - Never edit `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
    docs pages"). Optionally add a brief pointer note in `website/docs-notes.d/` noting that
    `website/src/content/docs/docs/using/work-in-a-session.mdx` line 39 (`work-in-a-session/tabs` screenshot and alt
    text) now shows `+` beside the rightmost tab when tabs fit.
  - Remove the `pdr-1` entry from `TODO.md`.

## Scope reassessment

Before implementing a substantial departure from the outline, run a fresh-context review at the executing agent's own
model and effort using the following charter verbatim, supplying the original request, settled decisions, outline,
current diff, and proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out):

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

Repeated corrective reviews of the same component also require reassessing its necessity before another repair round.
Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their task. If a
close reuse-versus-duplication call stays within the agreed scope, decide it after reassessment and log it as
`DECISION`.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by the GitHub repository `scode/farhelm`
(never by local path). The checkout is the nearest Git worktree or jj workspace containing the session's working
directory. Confirm first that the nearest checkout has a remote pointing to `scode/farhelm`; if not, stop before the
resume protocol, write nothing, and report the mismatch. Every project path in this goal is relative to that checkout's
root.

## Resume protocol

Right after confirming the checkout and claiming the plan per `plans/.agents/executing.md`, "Executing one plan", step
5, resolve the plan's record directory via `cargo xtask records path plan/new-terminal-button-placement`
(`plans/.agents/outside-files.md`, "Files outside the repository") and invoke the `agent-resumeable` skill with that
record's `log.md`. If `log.md` already exists or open `plan/new-terminal-button-placement/*` PRs exist on GitHub, read
the entire log, open PRs, and any `## Decisions` section and complete step 7's resume check before working; otherwise
start fresh.

## Execution mode

This goal runs in explicit **no-workhorse mode**. No unit of the executing agent's own decomposition may go to a weaker
model or a lower effort than the executing session's own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point (if `scode-galaxy-brain` is already active, stop it immediately).
Same-model, same-effort sub-agents are allowed at the executing agent's judgment when likely to finish sooner without
costing quality; concurrent writers may use separate worktrees or jj workspaces merged back by the executing agent,
which owns the `jjstack` stack and every PR. Launch any model unavailable natively via `scode-harness-shellout`.

The required sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of
Blocked questions and reports, spec-compliance review, and the holistic step-11 user-facing text review when
user-visible in-app wording changes), are explicitly exempt from any delegation restriction and are never routed through
galaxy-brain.

## PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan":

- Build on the step-6 base (`main@origin`, or the plan's own open PRs when resuming — never another plan's PRs), and do
  not rebase onto `main@origin` mid-stack or before delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- Use bookmark `plan/new-terminal-button-placement/01-hug-rightmost-tab` (and numbered bookmarks if split). Keep PRs as
  drafts; never mark a PR ready and never merge.
- Restructure existing plan PRs cleanly instead of stacking fixup PRs on top. Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" (noting any departure from `## Release note` in the
  fragment's context paragraphs per `plans/.agents/executing.md`, step 8), and "Tests and validation" (plus
  `.agents/test-authoring.md` for test changes, `.agents/test-evidence.md`, and `.agents/validation.md`).

## Review gate

Before finishing any PR, run a fresh-context review at **Opus 5.5 at high effort** (explicit model and effort demand,
launched natively if available or via `scode-harness-shellout`; do not hardcode a launch command here) with this
complete general review charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named output file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Supply the full charter, the checkout root (resolved at run time), the commit range or bookmark, the output findings
file path in the executor's scratch directory, and the full verbatim text of `.agents/test-authoring.md` (since the PR
modifies tests and golden fixtures). Address findings before running the PR's spec-compliance review
(`plans/.agents/executing.md`, step 8). At step 11, run the whole-stack spec-compliance review and, if any user-visible
in-app wording changed, one holistic user-facing text review per `.agents/user-facing-text-review.md`.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scripts/watchdog` Deno script bundled next to the
`scode-build-goal` skill's `SKILL.md` (resolve its path with `realpath` at run time; do not write a custom watchdog).
Place its status file at `farhelm-plan-new-terminal-button-placement-watchdog.json` in the parent directory of the
executing checkout (never inside the `plan/new-terminal-button-placement` record directory, per
`plans/.agents/outside-files.md`).

- **Watched paths (`--path`):** the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, the executing session's scratch directory, and any worktree or build directory created on another filesystem.
  Interval: 60 seconds; use the script's default alert thresholds (under 5 GiB or 25% free on <20 GiB filesystems, or
  <10% while <20 GiB; memory <10% available while <4 GiB).
- **Verification and harness mode:** Follow `scode-build-goal`'s "Resource watchdog" verification, Claude Code / Codex /
  Fallback wiring, alert handling (stop launches and free owned caches/worktrees until `watchdog check` passes; log a
  blocker if nothing owned can free enough), and lifecycle rules (`watchdog check` before every workload launch and at
  natural boundaries; stop owned monitors at close).

## Decision logging

Log major design and implementation decisions in the `plan/new-terminal-button-placement` working log with a scannable
`DECISION` label and the alternatives considered.

## Unattended fallback

The executor runs unattended and never asks the maintainer anything in conversation — no questions, no harness question
prompts, no offers of extra work, and no turns waiting for confirmation (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION`.
If a material scope expansion, weakened guarantee, omitted requirement, or unlisted maintainer-gated rule change arises
without an agreed fallback, push consistent work and block per `plans/.agents/executing.md`, "Executing one plan", step
10. Record things the maintainer should know and possible follow-ups in the final report.

## Done criterion

The goal is achieved when every PR in the linear stack exists on GitHub as a draft, has passed its Opus 5.5 high review
gate, required tests/checks, and execution-time spec-compliance (and, if applicable, user-facing text) reviews, and
satisfies the acceptance criteria and any `## Decisions` entries. Delivering the report is the executor's closing step
(step 11–12), not part of the goal.

## Spec compliance

Reviewed at planning against `CONTRACT/terminal-tabs.md` and all routed module specs (unsharded lead review). Follow
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and `.agents/spec-compliance-review.md`, "Repeating
a review" during execution. An unlisted rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer" is a block (step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-YQNFR` (`CONTRACT/terminal-tabs.md`): Keep the main tab without mark or close button at the strip's left end
  outside scrolling shell tabs (except in `R-E6XQE`'s narrow strip).
- `R-E6XQE` (`CONTRACT/terminal-tabs.md`): Keep narrow strips (for example, 650 px beside a tunnel pill) scrolling main
  tab, shell tabs, and New terminal together.
- `R-VTMCW` (`CONTRACT/terminal-tabs.md`): Keep scrolling a newly shown tab into view once without pulling back later
  manual scroll.
- `R-K22R4`, `R-HGHZ2`, `R-HGPC9`, `R-8WE9J` (`CONTRACT/terminal-tabs.md`): Keep overflow fades, back/forward buttons,
  and all-tabs button between shell tabs and New terminal while overflowing, dropping scroll buttons before all-tabs
  before fades-only, and hiding controls as soon as tabs fit without them.
- `R-C1C20`, `R-453WA`, `R-XEHXG`, `R-M0DN7` (`CONTRACT/terminal-tabs.md`): Keep `Cmd+T`/`Ctrl+Shift+T` and
  `Cmd+W`/`Ctrl+Shift+W` working immediately, including on a tab whose pointer hover-close is disarmed.
- `R-0MFXQ`, `R-SHDSF`, `R-Q3KK7`, `R-4NQ05` (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`): Keep `StripLayout`
  and `OverflowTier` layout-independent (`strip_bounds`, `agent_bounds`) and keep overflow show/hide comparing shell
  tabs against available room without controls, settling cleanly without oscillation or getting stuck shown.
- `R-3DZ3C`, `R-YW245`, `R-RKQ2A`, `R-N15NX`, `R-S44Q5`, `R-QX4GS`, `R-CVYYR`
  (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`): Keep strip reveal, focus-safe fades, scroll-button focus
  handoff, and all-tabs menu layer intact.
- `R-81NFE`, `R-57121`, `R-C4V0D` (`CONTRACT/session-view.md`) and `R-AJBAY` (`CONTRACT/open-url-and-tunnels.md`): Keep
  top-row ordering, 650 px reachability, and right-aligned tunnel pill layout intact.
- `R-N25GD`, `R-SJJ3S`, `R-ZF97Y`, `R-M3ANW` (`CONTRACT/desktop-chrome-and-ui.md`) and `R-656ZK`
  (`crates/gui/farhelm-gui/src/desktop/CONTRACT.md`): Keep empty strip space to the right of `+` draggable/zoomable on
  macOS title band, and keep presses on tabs and disarmed close slots claimed so they never drag the window.
- `R-4J7VJ` (`CONTRACT/desktop-chrome-and-ui.md`) and `R-NJES0` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`):
  Keep every clickable control labelled, helped, and roled, and suppress the hidden `×`'s `"Close Terminal N..."`
  tooltip while disarmed.
- `R-G9KB0` (`CONTRACT/helm-connection.md`), `R-CR7XB` (`CONTRACT/destructive-consent.md`), and `R-A9CWW`
  (`crates/gui/farhelm-gui/INTERNALS.md`): Keep pointer actions truthful to the shown control, keep Skip session
  confirmations applying only to deliberate close activations, and keep `min_w_0` on shrinking flex children.

### Must change

1. **`R-VH1YW` (`CONTRACT/terminal-tabs.md`)** — _confirmed with maintainer on 2026-12-19; update in PR 1 and record in
   `spec-lore/HISTORY.md` (`R-SMCM7`)_
   - **Current text:**
     - Summary:
       `New terminal stays at the strip's right end however many tabs are open, and only the shell tabs between scroll, except in R-E6XQE's narrow strip.`
     - Detail:
       `Adding a tab never moves it, so a second press at the same spot opens another tab rather than reaching the new tab's close button.`
   - **Planned new text:**
     - Summary:
       `New terminal sits after the rightmost tab while the tabs fit and stays at the strip's right end while shell tabs scroll, except in R-E6XQE's narrow strip.`
     - Detail:
       `While tabs fit, New terminal follows the last tab so it stays beside the tabs rather than stranded across empty strip space; once shell tabs overflow, only the shell tabs scroll between the main tab and New terminal, keeping New terminal in view at the strip's right end. To prevent a second pointer press at the same spot from closing the tab just opened, a tab opened by clicking New terminal starts with its hover-close button disarmed until the pointer leaves that tab (R-Z8SP5).`
       (Update `enforced_by` test references.)
2. **`R-Z8SP5` (`CONTRACT/terminal-tabs.md`)** — _confirmed with maintainer on 2026-12-19; update in PR 1 and record in
   `spec-lore/HISTORY.md` (`R-SMCM7`)_
   - **Current text:**
     - Summary:
       `A shell tab's close button sits at its left in the mark slot and shows on hover, focus, an open confirmation or a close in flight, without moving anything.`
     - Detail:
       `The slot otherwise shows a terminal mark, so no close button sits beside New terminal. Nothing in the strip moves when the button shows. Tab reaches it right after its tab even while it is not shown.`
   - **Planned new text:**
     - Summary:
       `A shell tab's close button sits at its left in the mark slot and shows on hover (except while disarmed after opening by pointer click on New terminal), focus, an open confirmation or a close in flight, without moving anything.`
     - Detail:
       `The slot otherwise shows a terminal mark, so no close button sits beside New terminal. Nothing in the strip moves when the button shows. Tab reaches it right after its tab even while it is not shown. When a pointer click on New terminal opens a shell tab, that tab's close button stays hidden and ignores pointer hover and clicks until the pointer leaves that tab once; keyboard focus, Tab order, and the close chord still work immediately.`
       (Update `enforced_by` test references.)

### Planning concern answers

- Root `INTERNALS.md` concern triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): All **No**
  (GUI-only flex layout and ephemeral in-memory pointer state).
- Path-independent checks: All **No** (no wire/persisted format, restart survival, installer/release site, agent CLI
  surface, outbound connection/credential/trust, or per-harness/provider branch changes; GUI golden hashes in
  `tests/goldens.txt` are visual regression fixtures, not wire/persisted formats).

## Release note

The New terminal button now sits beside your rightmost tab again. It was moved over to the very right-hand side to make
it much less likely to mistakenly close something you didn't intend on closing. That risk has now been removed, and so
the plus button to create new terminals is now back in a much more natural position where, hopefully, most people expect
it.
