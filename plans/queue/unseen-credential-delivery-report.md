# Plan: Surface unseen credential delivery reports before closing Settings (`unseen-credential-delivery-report`)

## Goal

Today, Settings only surfaces a missed-host credential delivery report if a closing `SaveLoop` or `PendingClose`
finishes cleanly with that report. Two realistic paths silently hide missed hosts:

1. **Closing Save with a later custom-agent failure:** You edit a credential and a custom agent, click Close, and choose
   **Save**. The credential saves first and misses one or more hosts, then the custom-agent save is refused. Settings
   rightly stops on the custom-agent error, dropping `SaveLoop` (and its `has_delivery_warnings` flag). Once you fix or
   discard the custom agent and close Settings, Settings closes silently without ever showing which hosts missed the
   credential.
2. **Ordinary Save while switching Settings sections or searching:** You click **Save** on a credential replacement and
   switch to another Settings section (or open Settings Search) while the up-to-20-second delivery runs. When the save
   finishes, the unsaved dot disappears, nothing marks **Credentials** as having an unseen warning, and clicking Close
   later closes Settings silently without showing the missed hosts.

Fix both paths with one unified unseen-delivery-report marker on `DeliveryReport` in Settings:

1. **Unified unseen delivery-report state (`crates/gui/farhelm-gui/src/settings/credentials.rs`, `editing.rs`):** Store
   `unseen: bool` directly on `DeliveryReport` (set to `true` when `close_editor` installs a new report; cleared
   automatically when `clear_report` sets `self.undelivered = None` on a clean replacement or deletion, or when
   `configuration_replaced` drops `self.credentials`, `R-YBFYG`). Clear only `unseen` (keeping the report itself under
   existing `R-JTP60` rules) in `page_drawn()` when `self.shown == Section::Credentials`, `visible_editor().is_none()`,
   not in Search, **and no closing `SaveLoop` or `PendingClose` is in flight**
   (`self.save_loop.is_none() && self.close_waiting.is_none()`, so a transient Credentials frame painted between a
   credential reply and a later custom-agent save/refusal never clears `unseen` prematurely, `R-MBG7X`). With
   `DeliveryReport::unseen` and that in-flight guard in place, retire the redundant three-way delivery trackers
   (`Credentials::delivery_generation`, `SaveLoop::has_delivery_warnings`, and `PendingClose::delivery_generation`) so
   one invariant governs all paths.
2. **Sidebar `!` mark and Settings Search pointer (`crates/gui/farhelm-gui/src/settings/frame.rs`, `settings.rs`,
   `editing.rs`):**
   - Reuse the sidebar `!` slot in `section_button` inside `frame.rs` (owned by `settings`, which already declares
     `implements` for `environments-credentials` — do **not** put Credentials delivery-warning wording in
     `custom_agents.rs`, whose manifest does not implement `environments-credentials`) without conflating a saved
     credential's delivery warning with `"save failed"` (`R-R6TZG`, `R-4J7VJ`, `R-01W00`, `R-0GZCQ`, `R-GS2BM`). Model
     the sidebar attention state cleanly (refusal vs. delivery warning vs. both): a refusal keeps its red `!` /
     `"save failed"` wording, while an unseen delivery report alone uses delivery-warning accessible state and hover
     help (e.g., `"delivery warning"` and
     `"A saved credential couldn't be delivered to every host. Open Credentials to see which hosts missed it."`, using
     amber `palette.warn_bright` to match Farhelm's delivery warnings; if both a refusal and a delivery warning stand on
     Credentials, describe both honestly). Handle the delivery-warning and combined tooltips in `frame.rs` before
     falling back to `Section::nav_help` (or move `Section::nav_help` into `frame.rs`).
   - Clicking the marked **Credentials** sidebar row when an unseen delivery report stands (and no refusal on
     Credentials takes precedence) reveals the Credentials overview scrolled to the top, while leaving Search result
     clicks (`R-2KR14`) untouched.
   - During Settings Search, never overwrite or hide a higher-priority `CloseOutcome` (such as `CloseOutcome::Refused`
     for a custom agent). Keep `CloseOutcome::Deliveries` for its existing closing-Save-moved-on job, and in
     `SettingsDialog::render`, when `searching && self.has_unseen_delivery_report(cx)` and
     `!matches!(self.close_outcome, Some(CloseOutcome::Deliveries))`, render a compact one-line delivery-warning pointer
     in `DialogFrame::notices` (below any primary `close_outcome`, using `Role::Alert` and `notices_stop`, `R-R6TZG`,
     `R-73S9R`) without stealing focus or interrupting Search typing (`R-MBG7X`, `R-V4P1S`).
3. **Close precedence, Discard cleanup, and focus/scroll protection
   (`crates/gui/farhelm-gui/src/settings/editing.rs`):**
   - In `ask_to_close`: keep `unseen_clean_refusal` first (`R-6EQWQ`), keep dirty edits ahead of
     `has_unseen_delivery_report` (so the close question still asks and a refused custom-agent draft stays primary while
     fixing it), and when `edits.is_empty()` and `has_unseen_delivery_report(cx)` is true, stay open once and reveal the
     Credentials overview via `show_delivery_reports`.
   - In `ask_to_close`'s **Discard** callback: call `dialog.discard_all_edits(window, cx)` whenever
     `dialog.unseen_clean_refusal(cx).is_some() || dialog.has_unseen_delivery_report(cx)` before `finish_close` so
     discarding a refused custom agent drops its draft before staying open on Credentials (`R-NS0X3`, `R-7HPJ6`).
   - In `finish_close` and `finish_loop`: once higher-priority stops (`R-56SP9` newer dialogs/work, refusals, key
     conflicts/questions, changed drafts) are clear, check `has_unseen_delivery_report` ahead of `unseen_clean_refusal`
     so missed hosts stay ahead of an unseen clean refusal (preserving
     `missed_hosts_take_precedence_over_an_unseen_checkout_refusal`). If the user waited (`may_reveal`), call
     `show_delivery_reports`; if the user moved on (`R-8E0C9`), set
     `self.close_outcome = Some(CloseOutcome::Deliveries)` and leave page, search, focus, and text alone.
   - In `show_delivery_reports`: when revealing for a waited-for Close (including Escape or Close from another section's
     focused control), call `focus::recover_in_layer_to(&self.close_focus, &press, window, cx)` and hold top scroll
     (`PageEnd::Top`) after layout/focus recovery so focus never jumps into Credentials and scrolls missed-host lines
     out of view in a short 560px window (`R-FCTN5`, `R-4XB1H`, `R-KR9GC`).
4. **Specs, tests, and bookkeeping:** Update `CONTRACT/environments-credentials.md` (`R-JTP60`),
   `CONTRACT/settings-and-preferences.md` (`R-NS0X3`, `R-MBG7X`), and `crates/gui/farhelm-gui/src/settings/INTERNALS.md`
   (`R-FCTN5`, `R-6EQWQ`) as specified in `## Spec compliance` (leaving
   `crates/gui/farhelm-gui/src/settings/CONTRACT.md` untouched), record brief entries in `spec-lore/HISTORY.md` and
   `spec-lore/crates/gui/farhelm-gui/src/settings/HISTORY.md`, add focused GPUI tests in
   `crates/gui/farhelm-gui/src/settings/credential_tests.rs` (cited in `enforced_by`), add a changelog fragment under
   `releasing/changelog.d/`, and remove this plan's TODO entry from `TODO.md` in the final code PR.

## Acceptance criteria

- A credential replacement that misses hosts while the Credentials overview is hidden — because a later custom-agent
  save fails during closing Save (including when starting on `Section::Credentials` with a rendered frame while the
  custom-agent save is in flight), because the user switched sections during an ordinary Save, or because Settings
  Search is open — marks **Credentials** in the sidebar with accurate delivery-warning wording (never `"save failed"`),
  surfaces a compact pointer during Search without overwriting a primary `CloseOutcome::Refused` or stealing focus, and
  holds Close once to reveal the Credentials overview scrolled to the top with focus kept out of the page (`R-FCTN5`).
- While a custom-agent save refusal is active, that error remains primary until fixed or discarded; choosing **Discard**
  discards the listed edits before staying open once on Credentials (`R-NS0X3`, `R-7HPJ6`), and fixing and saving the
  custom agent also reveals Credentials once before closing.
- Visiting Credentials (clicking the marked sidebar row or navigating there with no editor covering the overview outside
  Search and outside an active closing `SaveLoop`/`PendingClose`) clears only the unseen marker and sidebar mark while
  preserving the delivery report itself under `R-JTP60`, and a subsequent Close closes Settings normally.
- Deleting or cleanly replacing the reported credential (or importing configuration per `R-YBFYG`) clears the unseen
  marker, sidebar mark, and Search pointer.
- All existing and new `farhelm-gui` settings/credential tests pass (including
  `a_delivery_report_already_seen_does_not_hold_a_later_close`,
  `cancelling_another_edit_preserves_the_delivery_report_during_a_closing_save`, `missed_hosts_do_not_interrupt_search`,
  and `missed_hosts_take_precedence_over_an_unseen_checkout_refusal`), along with `cargo fmt --check`, `cargo clippy`,
  `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`, and
  `python3 releasing/check-changelog.py format`.

## Decisions already made

- **Adopted product direction (2027-01-01 landed-plan review of `credential-save-and-close-guards`, Q2 and Q4 confident,
  `product-council/decisions/2026-12-31-credential-save-and-close-guards-landed-review.md`):** Combine both the
  custom-agent Close case and the ordinary section-switch/Search Save case into one follow-up tracking whether a new
  credential delivery report has been seen on the Credentials overview, marking Credentials (or showing a compact
  pointer during Settings Search), and revealing the overview once before closing while keeping a custom-agent refusal
  primary until fixed or discarded.
- **Keep report retention unchanged (`R-JTP60`):** Seeing the overview clears only the unseen marker, not the report
  itself.
- **Review gate (settled on planning questions page):** Option 1 — a single fresh-context agent on `opus` at `high`
  effort with the general review charter below.
- **Release note (settled on planning questions page):** `No release note needed.` (no highlight; normal PR changelog
  fragment still goes in `releasing/changelog.d/` for the folded full list).
- **Effort link:** Linked to `efforts/user-experience-tweaks.md`. Leave the effort brief (`Status:`, direction, existing
  decisions, `## Review of unseen-credential-delivery-report`, and any new TODOs) to plan review; reassess the effort in
  the delivery report.

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer request and decisions (verbatim from 2027-01-01 review in `efforts/user-experience-tweaks.md`):** "Track
  whether a new credential delivery report has been seen on the Credentials overview, mark Credentials (or show a
  compact pointer during Settings Search), and show the overview once before closing — covering both a later
  custom-agent refusal during Close and switching to another Settings section while a 20-second credential delivery
  runs." Review gate: Opus high single fresh-context agent. Release note: `No release note needed.`
- **Binding repository constraints:** `CONTRACT/environments-credentials.md` (`R-JTP60`, `R-87W6Z`),
  `CONTRACT/environments-recipes.md` (`R-GS2BM`), `CONTRACT/settings-and-preferences.md` (`R-NR1D5`, `R-NS0X3`,
  `R-MBG7X`, `R-7HPJ6`, `R-56SP9`, `R-T2QB1`, `R-EV4ZQ`, `R-2743Q`, `R-JTDBW`, `R-2KR14`, `R-X1F3D`, `R-5YFKT`,
  `R-818J3`), `CONTRACT/keyboard-focus.md` (`R-8E0C9`, `R-V4P1S`, `R-DK175`, `R-R6TZG`, `R-KR9GC`),
  `CONTRACT/desktop-chrome-and-ui.md` (`R-4J7VJ`, `R-01W00`), `CONTRACT/global.md` (`R-0GZCQ`),
  `crates/gui/farhelm-gui/src/settings/INTERNALS.md` (`R-FCTN5`, `R-6EQWQ`, `R-4ZHP5`, `R-YBFYG`),
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-73S9R`), `crates/gui/farhelm-gui/src/focus/CONTRACT.md`
  (`R-4XB1H`, `R-895Y0`), `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-51X61`, `R-J76YW`), `AGENTS.md` ("Code
  rules", "Conventional Commits", "Changelog fragments", "Tests and validation"), `website/AGENTS.md` ("Regular changes
  do not edit docs pages").
- **Planner-proposed implementation choices:**
  - Single bite-sized PR (`plan/unseen-credential-delivery-report/01-unseen-delivery-marker`) confined to
    `crates/gui/farhelm-gui/src/settings/` plus its spec edits, history notes, and changelog fragment.
  - Replace `Credentials::delivery_generation`, `SaveLoop::has_delivery_warnings`, and
    `PendingClose::delivery_generation` with `DeliveryReport::unseen: bool` (matching `Editor::unseen_delete` in
    `settings/credentials/editor.rs`), guarded in `page_drawn()` by
    `self.save_loop.is_none() && self.close_waiting.is_none()`.
  - Keep `DeliveryReport::unseen` separate from `unseen_refusals` because they have different clearing rules (overview
    without editor vs. any section draw), different close precedence (after dirty drafts vs. before close question), and
    different wording (delivery warning vs. save failed).
  - Render the Search delivery-warning pointer directly in `SettingsDialog::render`'s `DialogFrame::notices` column
    (below any primary `close_outcome`) instead of storing it in `self.close_outcome`.

### Outline

1. **PR 1 (`plan/unseen-credential-delivery-report/01-unseen-delivery-marker`):**
   - `crates/gui/farhelm-gui/src/settings/credentials.rs`: Add `unseen: bool` to `DeliveryReport` (initialized `true` in
     `close_editor`), expose `has_unseen_delivery_report(&self) -> bool` and `mark_delivery_report_seen(&mut self)`
     (clearing `unseen` only when `self.visible_editor().is_none()`), and remove `delivery_generation`.
   - `crates/gui/farhelm-gui/src/settings/editing.rs`:
     - Remove `SaveLoop::has_delivery_warnings` and `PendingClose::delivery_generation`, routing all delivery-warning
       checks through `self.has_unseen_delivery_report(cx)` while guarding `page_drawn()`'s
       `mark_delivery_report_seen()` on `self.save_loop.is_none() && self.close_waiting.is_none()` (and `!searching`).
     - Update `show_delivery_reports` to accept the close press mark when revealing for a waited-for Close, call
       `focus::recover_in_layer_to(&self.close_focus, &press, window, cx)`, and hold top scroll (`PageEnd::Top`) after
       layout/focus recovery (`R-FCTN5`).
     - Update `ask_to_close` (reveal unseen delivery report when `edits.is_empty()`), `ask_to_close`'s **Discard**
       callback (`discard_all_edits` whenever `unseen_clean_refusal().is_some() || has_unseen_delivery_report()`),
       `finish_close` (check `has_unseen_delivery_report` ahead of `unseen_clean_refusal`), `finish_loop`, and
       `close_settled` so every close path shares consistent precedence while keeping dirty drafts and custom-agent
       refusals primary.
   - `crates/gui/farhelm-gui/src/settings/frame.rs`: Extend the sidebar `!` mark and tooltip handling in `frame.rs`
     (keeping Credentials delivery-warning wording out of `custom_agents.rs` so `settings/custom_agents`'s manifest
     stays honest) to distinguish `"save failed"`, `"delivery warning"`, and both (amber `palette.warn_bright` for
     delivery warning alone, accurate tooltip and accessible label per `R-R6TZG`/`R-4J7VJ`/`R-01W00`). Clicking the
     marked Credentials row when an unseen delivery report stands (and no Credentials refusal takes precedence) reveals
     the overview scrolled to top (calling `show_credential_key` and scheduling `PageEnd::Top` even when `self.shown`
     was already `Section::Credentials`, such as from Search or over an open credential editor) while preserving
     `R-2KR14` for Search result clicks.
   - `crates/gui/farhelm-gui/src/settings.rs`: In `SettingsDialog::render`, when
     `searching && self.has_unseen_delivery_report(cx)` and
     `!matches!(self.close_outcome, Some(CloseOutcome::Deliveries))`, render a compact delivery-warning pointer inside
     `DialogFrame::notices` below any primary `close_outcome` (preserving `Role::Alert` and `notices_stop`).
   - Update `CONTRACT/environments-credentials.md` (`R-JTP60`), `CONTRACT/settings-and-preferences.md` (`R-NS0X3`,
     `R-MBG7X`), `crates/gui/farhelm-gui/src/settings/INTERNALS.md` (`R-FCTN5`, `R-6EQWQ`), `spec-lore/HISTORY.md`, and
     `spec-lore/crates/gui/farhelm-gui/src/settings/HISTORY.md`.
   - Add focused tests in `crates/gui/farhelm-gui/src/settings/credential_tests.rs` covering:
     - closing Save with credential missed hosts + later custom-agent refusal starting from `Section::Credentials` with
       a rendered frame while the custom-agent save is in flight (verifying custom-agent error stays primary, Search
       keeps `CloseOutcome::Refused` primary alongside the delivery pointer, sidebar `!` uses delivery-warning copy, and
       fixing/saving custom agent reveals Credentials once before closing, then next Close closes);
     - same scenario choosing **Discard** (verifying custom-agent draft is discarded and Settings stays open once on
       Credentials, then next Close closes);
     - ordinary credential Save followed by switching to another section or opening Search while delivery runs (no focus
       steal or Search interruption, sidebar `!` and Search pointer appear, clicking marked Credentials row scrolls to
       top and clears `!`, pressing Close or Escape from another section's focused control in a 560px short window
       reveals Credentials scrolled to top with focus on footer Close per `R-FCTN5`, and next Close closes);
     - clearing the unseen marker by deleting or cleanly replacing the credential or importing configuration
       (`R-YBFYG`), verifying that revisiting Credentials clears only the unseen marker while keeping the report intact
       under `R-JTP60`, verifying that clicking the marked Credentials sidebar row while in Search when `self.shown` was
       already `Section::Credentials` reveals the overview at top and clears `!`, and verifying that an ordinary page
       Save on another section neither sets `CloseOutcome::Deliveries` nor clears `DeliveryReport::unseen`.
   - Add a changelog fragment under `releasing/changelog.d/` and remove this plan's TODO entry from `TODO.md`.

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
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

Supply the maintainer request, decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that stays within the
agreed scope is a routine fork: decide it after reassessment and log it as `DECISION`. Repeated corrective reviews of
the same component also require reassessing its necessity before another repair round. Give any sub-agent bounded units
within the outline; if a dependency outside the outline is discovered mid-unit, leave that part unimplemented and report
it back honestly.

## The checkout

This goal runs inside the checkout the executing session runs in, verified as `scode/farhelm` (the nearest Git worktree
or jj workspace containing the working directory has a remote matching host, owner, and repo `scode/farhelm`). Confirm
that first before the resume protocol; if it does not match, stop immediately without writing anything (including the
working log). All project paths in this file are relative to that checkout's root.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log as `log.md` in the directory printed by
`cargo xtask records path plan/unseen-credential-delivery-report` (`plans/.agents/outside-files.md`, "Files outside the
repository"), and invoke the `agent-resumeable` skill on that path. If the log already exists, read it in full and
resume from where the previous session left off — cross-checking against VCS state and open
`plan/unseen-credential-delivery-report/*` PRs per `plans/.agents/executing.md` step 7 — rather than starting over. If
it does not exist, start fresh.

## Execution mode

No-workhorse mode (explicitly selected by the planning system override; if `scode-galaxy-brain` is already active, this
goal is the instruction to stop it). Do not send any unit of your own decomposition to a weaker model or lower effort
than your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point.

Same-model sub-agents at your own model and effort are allowed when they help finish sooner without costing quality.
Sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from any delegation limit and
never routed through galaxy-brain: the resume check, the step 11 whole-stack spec-compliance review, the step 11
user-facing text review (hard-coded to `gemini-4-neon` at `high` effort via Antigravity per
`.agents/user-facing-text-review.md`), and cold reads of any Blocked question or delivery report. When a needed model
(such as the `opus` review gate or `gemini-4-neon` text review) is not available natively, launch it via
`scode-harness-shellout`.

## PR discipline

- Follow `jjstack` and `plans/.agents/executing.md` steps 6–9: base the linear stack on step 6's `main@origin` (or the
  plan's own open PRs on resume, never another plan's PRs), do not rebase mid-stack or before delivery, name bookmarks
  `plan/unseen-credential-delivery-report/<nn>-<short-name>`, open draft PRs only, and never mark a PR ready or merge.
- Restructure a PR in place rather than stacking a correction PR on top (including open PRs from an earlier run).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" (plus `releasing/.agents/changelog-fragments.md` and
  `releasing/EDITORIAL_GUIDANCE.md`), and "Tests and validation" (plus `.agents/test-evidence.md`,
  `.agents/test-authoring.md`, and `.agents/validation.md`).
- Never edit `plans/`. Never edit user-facing docs under `website/src/content/docs/` or `scripts/docs-shots/`
  (`website/AGENTS.md`, "Regular changes do not edit docs pages"); an optional brief factual pointer note in
  `website/docs-notes.d/` is fine if helpful for the next docs refresh.
- Remove this plan's TODO entry from `TODO.md` in the last code PR.
- **Effort handling:** This is an ordinary code plan linked to `efforts/user-experience-tweaks.md`. Leave the effort
  brief alone (`Status:`, direction, existing decisions, `## Review of unseen-credential-delivery-report`, and any new
  TODOs belong to plan review). In the delivery report, reassess the effort against what landed and recommend how much
  to take on next (or stopping).

## Review gate

Before finishing each PR, run a single fresh-context code review agent explicitly demanded on **`opus`** at **`high`**
effort (launched natively or through `scode-harness-shellout`, never writing a shell command into the plan). Pass the
repo root, the commit range or bookmark to review, the private scratch file where findings go, and this complete
charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address all findings before moving on. Do not run per-PR spec-compliance or user-facing text reviews at step 8; both run
once for the whole stack at step 11 (`plans/.agents/executing.md`, steps 8 and 11).

## Resource watchdog

Right after the resume protocol and before the first delegation or heavy build, start the `scode-build-goal` skill's
Deno `scripts/watchdog` script (resolved with `realpath` at run time from the installed `scode-build-goal` skill
directory) following `scode-build-goal`, "Resource watchdog":

- **Status file:** `farhelm-plan-unseen-credential-delivery-report-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files", never inside the
  `plan/unseen-credential-delivery-report` record directory).
- **Watched paths and settings:** Watch the executing checkout root, `$HOME`, `/tmp`, the status file's parent
  directory, the session's scratch directory, and any extra worktree/build filesystem created during the run; 60 s
  interval; default alert thresholds.
- **Verification, delivery, acting, and lifecycle:** Verify on throwaway status files in scratch first, run under the
  harness's observer/sampler mechanism (or background fallback with `watchdog check` before launches and at natural
  boundaries), act immediately on `ALERT`/`WORSE`/`STALE`/`ERROR`, record handles in the working log, reconcile any
  prior sampler on resume, and stop owned monitors when done.

## Decision logging

Log consequential design choices in the `plan/unseen-credential-delivery-report` working log with a scannable `DECISION`
label and the alternatives considered.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no harness question prompt, no approval
prompt, no closing offer, and no turn waiting for confirmation (`plans/AGENTS.md`, "Unattended means no questions").
Resolve routine implementation forks within the agreed scope and specs and log consequential choices as `DECISION`. If a
material scope expansion, weakened guarantee, omitted required behavior, or unlisted maintainer-gated rule change
arises, push consistent work and block per `plans/.agents/executing.md` step 10 (with a fresh-context cold read of the
question). Put things the maintainer should know, optional ideas, and genuine follow-ups in the delivery report, not as
questions or blocks.

## Done criterion

The goal is achieved when every PR in the linear stack exists as a draft on GitHub, has passed its `opus` `high` review
gate and required validation checks, and satisfies the latest `## Decisions` entry if any. Delivering the report is the
executor's closing step (`plans/.agents/executing.md` step 11), not part of the goal.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

Run the whole-stack spec-compliance review once at step 11 (`plans/.agents/executing.md`, "Executing one plan", step
11), and follow `.agents/spec-compliance-review.md`, "Repeating a review", for any follow-up fixes. Any rule change not
listed below that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block
(step 10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or
unaffected runtime checks.

### Must honor

- `R-0GZCQ` (`CONTRACT/global.md`): Never close Settings silently over an unseen missed-host delivery warning, and never
  misreport a saved credential's delivery warning as a failed save.
- `R-NR1D5` (`CONTRACT/settings-and-preferences.md`): Closing Settings waits for outstanding saves, tests, clears, or
  deletes; input meanwhile cancels that waiting close (leaving any unseen delivery report marked for the next Close).
- `R-7HPJ6` (`CONTRACT/settings-and-preferences.md`): Close answers apply only to the drafts listed when the question
  opened; Discard drops only the listed drafts (and must drop them before staying open on an unseen delivery report).
- `R-56SP9`, `R-T2QB1` (`CONTRACT/settings-and-preferences.md`): Newer dialogs, Tensorlake key questions, leftover
  delete confirmations/deletes, and active Clear cache keep Settings open ahead of an earlier unseen delivery report; a
  form's own footer Delete confirmation does not hold Settings open.
- `R-EV4ZQ`, `R-2743Q`, `R-4ZHP5` (`CONTRACT/settings-and-preferences.md`, `settings/INTERNALS.md`): Section switches
  keep drafts, outcomes, and pending saves; eligible editor Save buttons stay busy during a page or closing `SaveLoop`;
  `page_drawn()` does not clear `DeliveryReport::unseen` while a closing `SaveLoop` or `PendingClose` is in flight.
- `R-JTDBW`, `R-2KR14`, `R-X1F3D` (`CONTRACT/settings-and-preferences.md`): Search matches, result reveal (opening a
  picked control rather than forcing top-of-page), and Escape clearing Search before closing stay intact.
- `R-5YFKT`, `R-818J3`, `R-YBFYG` (`CONTRACT/settings-and-preferences.md`, `settings/INTERNALS.md`): Configuration
  replacement drops `Credentials` (clearing the delivery report and unseen marker).
- `R-V4FJX`, `R-32JTB` (`CONTRACT/settings-and-preferences.md`): Keep the existing Settings round-trip model without
  dialog-outliving notices.
- `R-8E0C9`, `R-V4P1S`, `R-DJG9G`, `R-1AA63`, `R-DK175`, `R-JAXZF`, `R-51X61`, `R-895Y0` (`CONTRACT/keyboard-focus.md`,
  `CONTRACT/settings-and-preferences.md`, `store/CONTRACT.md`, `focus/CONTRACT.md`): Ordinary Save completing while away
  from Credentials or during Search never switches pages, clears Search, or steals focus; closing Save respects
  `has_moved_on` / `may_reveal`.
- `R-R6TZG`, `R-4J7VJ`, `R-01W00`, `R-73S9R` (`CONTRACT/keyboard-focus.md`, `CONTRACT/desktop-chrome-and-ui.md`,
  `components/CONTRACT.md`): Sidebar mark hover help and accessible name accurately describe a delivery warning (not
  `"save failed"`), and the Search pointer stays accessible and keyboard-scrollable via `Role::Alert` + `notices_stop`
  without overwriting a primary `CloseOutcome::Refused`.
- `R-87W6Z`, `R-4G1V6`, `R-RW2E7`, `R-CQFT2`, `R-52Y2H`, `R-GS2BM`, `R-JP9V3`, `R-XT92Q`, `R-PEX44`
  (`CONTRACT/environments-credentials.md`, `CONTRACT/environments-recipes.md`, `settings/credentials/INTERNALS.md`):
  Credential storage, write-only rules, editor wait behavior, and delivery semantics remain unchanged; seeing the
  Credentials overview clears only `DeliveryReport::unseen` and keeps the report itself under `R-JTP60` clearing rules.
- `R-KD04V`, `R-J76YW`, `R-G9KB0` (`CONTRACT/helm-connection.md`, `store/CONTRACT.md`): Unseen delivery state is
  in-memory for one Settings opening and does not survive a UI session reset.
- `R-4K6V3`, `R-8MRC4`, `R-G645K`, `R-6A4K7`, `R-RQX27` (`crates/gui/INTERNALS.md`,
  `crates/gui/farhelm-gui/INTERNALS.md`): Follow all GUI crate bans and GPUI cookbook rules.

### Must change

1. **`R-JTP60` (`CONTRACT/environments-credentials.md`) — follows directly from settled behavior (no maintainer
   confirmation needed; Category 1 wording alignment for already-approved UX behavior with no security boundary or
   guarantee change)**
   - **Current summary:** A successful credential save that missed hosts closes and clears the editor. Name the
     credential in the compact warning pinned above the scrolling Credentials overview and in each host's line. Make
     every host and reason reachable by keyboard and pointer. Explain both ways to retry. Within one Settings opening
     and configuration (R-YBFYG), keep the report until that credential is replaced without failures or deleted, or
     another save reports missed hosts. After ordinary Save, return focus to the previous control or edited row if the
     user waited. A close that sent or awaits the save follows R-MBG7X.
   - **Planned summary:** A successful credential save that missed hosts closes and clears the editor. Name the
     credential in the compact warning pinned above the scrolling Credentials overview and in each host's line. Make
     every host and reason reachable by keyboard and pointer. Explain both ways to retry. Within one Settings opening
     and configuration (R-YBFYG), keep the report until that credential is replaced without failures or deleted, or
     another save reports missed hosts. While a delivery report has not yet been shown on the Credentials overview
     (outside Search and any active closing save or waiting close) and has not been cleared, mark Credentials in the
     sidebar, show a compact pointer during Settings Search without stealing focus, and reveal the overview once before
     closing Settings (R-NS0X3, R-MBG7X). After ordinary Save, return focus to the previous control or edited row if the
     user waited.
   - **Planned detail addition:** State that drawing the Credentials overview (with no editor covering it, outside
     Search, and outside an active closing Save sequence or waiting close) clears only the unseen marker while keeping
     the report itself under the existing clearing rules, and that deleting or cleanly replacing that credential (or
     replacing the configuration per `R-YBFYG`) clears the unseen marker along with the report. Update `enforced_by`
     with the new tests and add a brief entry in `spec-lore/HISTORY.md`.

2. **`R-NS0X3` (`CONTRACT/settings-and-preferences.md`) — follows directly from settled behavior (no maintainer
   confirmation needed)**
   - **Current summary:** Closing Settings with unsaved changes asks once (again only if Discard had to wait for work,
     in detail), naming the affected forms, with **Keep editing**, **Discard** and **Save** (page shown in detail). A
     refused Save nobody has seen can take precedence and can keep Settings open after Discard (detail, including a
     recipe being deleted).
   - **Planned summary:** Closing Settings with unsaved changes asks once (again only if Discard had to wait for work,
     in detail), naming the affected forms, with **Keep editing**, **Discard** and **Save** (page shown in detail). A
     refused Save nobody has seen can take precedence, and either it or an unseen credential delivery report (R-JTP60)
     can keep Settings open on clean Close or after Discard (detail, including a recipe being deleted).
   - **Planned detail update:** State that an unseen credential delivery report yields to unsaved edits (so the close
     question still asks and a refused draft such as a custom agent stays primary while fixing it), keeps Settings open
     once on clean Close (showing Credentials scrolled to the top), and on Discard (with no work out and no new or
     changed draft) discards the listed edits and stays open on the Credentials overview (ahead of any unseen clean
     refusal, which remains marked for the next Close). Update `enforced_by`.

3. **`R-MBG7X` (`CONTRACT/settings-and-preferences.md`) — follows directly from settled behavior (no maintainer
   confirmation needed)**
   - **Current summary:** A saving close sends saves one at a time; the first failure, a credential replacement that
     missed hosts while closing, two different unsaved Tensorlake keys, a Tensorlake key whose save has to ask first
     (R-QAZZH), or an earlier refused Save nobody has seen (R-NS0X3) keep Settings open. Whenever a saving close stops,
     show the affected page directly if the user waited. After the user moved on, preserve page, search, focus and text
     and show what failed even during search (precedence and other stops in detail). Editor saves cannot run ahead of
     the close (R-2743Q, R-H6N07).
   - **Planned summary:** A saving close sends saves one at a time; the first failure, an unseen credential delivery
     report (from this or an earlier save, R-JTP60), two different unsaved Tensorlake keys, a Tensorlake key whose save
     has to ask first (R-QAZZH), or an earlier refused Save nobody has seen (R-NS0X3) keep Settings open. Whenever a
     saving close stops, show the affected page directly if the user waited. After the user moved on, preserve page,
     search, focus and text and show what failed even during search (precedence and other stops in detail). Editor saves
     cannot run ahead of the close (R-2743Q, R-H6N07).
   - **Planned detail update:** Clarify that if a credential replacement misses hosts and a later save in the same
     closing sequence fails, that later failure stops the sequence and stays primary while the delivery report remains
     marked unseen for a later close; and once a closing Save finishes without a higher-priority stop (failure, key
     conflict, key question, changed draft, or `R-56SP9` dialog/work), an unseen delivery report keeps Settings open
     once on Credentials (ahead of any unseen clean refusal) if the user waited, or leaves page, search, focus and text
     alone and identifies the report in place if the user moved on. Update `enforced_by`.

4. **`R-FCTN5` (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`) — follows directly from settled behavior (no
   maintainer confirmation needed)**
   - **Current summary:** A refusal met while waiting to close, a Tensorlake key question, or a credential replacement
     that missed hosts, keeps Settings open. Only if the user waited, show the page with the refusal, question or
     missed-host lines in view and reveal any recipe tunnel field that failed validation (R-NR1D5, R-MBG7X, R-Q5RRJ). A
     closing credential save that missed hosts moves no focus into the page.
   - **Planned summary:** A refusal met while waiting to close, a Tensorlake key question, or an unseen credential
     delivery report, keeps Settings open. Only if the user waited, show the page with the refusal, question or
     missed-host lines in view and reveal any recipe tunnel field that failed validation (R-NR1D5, R-MBG7X, R-Q5RRJ).
     Revealing missed hosts on close moves no focus into the page.
   - **Planned detail update:** Generalize the missed-host focus rule to any close revealing an unseen delivery report:
     focus stays where it was, or recovers to the footer's Close when it was in the closing editor or on a departing
     page, unless the user moved on since the close's latest press (`R-8E0C9`), keeping the missed-host lines at the top
     of Credentials in view. Update `enforced_by`.

5. **`R-6EQWQ` (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`) — follows directly from settled behavior (no
   maintainer confirmation needed)**
   - **Current summary:** A page Save refused while the user stayed shows its page with the refusal in view and moves no
     focus. After the user moved on it leaves page, search and focus alone unless a close shows it. A clean form's
     refusal marks its page until seen, and choosing the marked section brings it into view. A close shows it first
     (Discard and Save in detail).
   - **Planned summary:** A page Save refused while the user stayed shows its page with the refusal in view and moves no
     focus. After the user moved on it leaves page, search and focus alone unless a close shows it. A clean form's
     refusal or an unseen credential delivery report marks its sidebar section until seen (and an unseen delivery report
     shows a compact pointer during Settings Search), and choosing the marked section brings it into view. A close shows
     clean refusals first, and an unseen delivery report once drafts are settled (Discard and Save in detail).
   - **Planned detail update:** Document the Credentials unseen delivery-report sidebar mark (with accurate
     delivery-warning hover/accessible wording distinct from `"save failed"` and scrolling to top on sidebar click), the
     Search pointer (rendered below any primary `CloseOutcome` without overwriting it), clearing in `page_drawn()` only
     when `Section::Credentials` is drawn with `visible_editor().is_none()`, not in Search, and
     `save_loop.is_none() && close_waiting.is_none()` (or when the report is cleared / configuration replaced per
     `R-YBFYG`), and yielding to unsaved edits before holding Close once. Record in
     `spec-lore/crates/gui/farhelm-gui/src/settings/HISTORY.md` and update `enforced_by`.

### Concern answers

- **Root `INTERNALS.md` concern triggers:** `R-3BX7G` No; `R-6D400` No; `R-RDJKN` No; `R-ZM4W8` No; `R-QMPWJ` No;
  `R-C5698` No (in-memory Settings dialog UI state within one opening only).
- **Path-independent concerns:**
  - Wire/protocol/schema/stored format or snapshot fixtures: No.
  - Restart survival or running sessions after update: No.
  - Installer/updater/Mac bundle/release site: No.
  - Agent CLI surface or terminal output: No.
  - Outbound connection, credential flow, trust decision, or destructive action: No — reuses existing helm
    delivery-failure responses (`R-GS2BM`) and only improves in-dialog visibility (`R-JTP60`); no change to credential
    storage, redaction, delivery, or deletion.
  - Per-harness or per-provider branch outside `AGENTS.md` maps (`R-48XTJ`): No.
- **Short UI operations:** Credential replacement pushes the secret to every connected host using it and waits up to 20
  seconds (`R-GS2BM`), which is genuinely long-running in ordinary use; existing rules (`R-EV4ZQ`, `R-NR1D5`, `R-PEX44`,
  `R-2743Q`, `R-4ZHP5`) already govern section switching during pending saves while keeping editor Save buttons busy
  during `SaveLoop`. This plan adds no new concurrent overlap or modal exception; it only tracks whether the resulting
  delivery report has been rendered on the Credentials overview so Settings cannot close silently past it.

## Release note

No release note needed.
