# Plan: Show failed environment delete reason in sidebar attention

## Goal

Surface the actual provider failure reason directly in the sidebar's Hosts attention list whenever deleting a disposable
environment fails (`HostStateView::Deleting { failure: Some(reason) }`), rather than showing only **Delete failed** and
leaving the reason inside the Hosts panel.

### Acceptance criteria

- On any failed-deletion `Kind::Problem` attention row (for both Tensorlake sandboxes and Podman containers, handled
  neutrally with no provider branching), display the actual provider failure reason directly in the row on a dedicated
  wrapping line beneath `"Delete failed"`, with no redaction or hiding of why deletion failed (`R-4S0RT`, `R-ADKGZ`,
  `R-HH78C`).
- Escape the failure reason through `HostText::from_host` immediately when building `Row` and draw it via
  `host_text::element` / `HostSentence::host` so invisible and direction-changing characters stay escaped and isolated
  everywhere, including painted text, hover help, and the accessible name (`R-07RYQ`, `R-7KPFS`, `R-N9C6S`).
- Populate `delete_failure` strictly on `classify()`'s `Kind::Problem` branch (never unconditionally from `host.state`)
  so higher-precedence `Kind::SignIn` and `Kind::Working` rows cannot inherit a delete-failure line (`R-2CZJV`).
- Keep **Details** (and click-anywhere-on-row) revealing the host in Hosts for Retry, with no inline Retry button on the
  attention row (`R-4S0RT`, `R-EQYJ5`).
- Associate `delete_failure` directly with `"Delete failed"` in `row_element`'s hover help and accessible name
  `HostSentence` even when compound warnings (`Credentials not delivered`, `Setup or update needs attention`) share the
  row.
- Degrade cleanly to `"Delete failed"` with no extra blank line when `failure` is `Some(reason)` where
  `reason.trim().is_empty()`.
- Include `delete_failure` in `LayoutKey` so open row/marked menus below the attention list close whenever the failure
  reason appears, disappears, or changes (`R-M37S7`, `R-J1X1F`).
- Keep the attention list bounded and scrollable (`R-DKCFE`), verify narrow-sidebar wrapping with a real-text-system
  `HeadlessAppContext` test (`R-VE9DD`), update `R-EQYJ5` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`) and
  `R-4S0RT`'s `enforced_by` (`CONTRACT/environments-sandbox-sessions.md`), add a `fix:` changelog fragment, and remove
  the covered `TODO.md` entry in the same PR.
- **Effort reporting (`efforts/disposable-environments-and-tensorlake-v1.md`):** In the delivery report, summarize what
  was learned and recommend how much of the effort to take on next (or whether Wave 1 is ready for its checkpoint /
  reassessment), leaving `efforts/disposable-environments-and-tensorlake-v1.md` and any new `TODO.md` entries to the
  maintainer's review.

## Decisions already made

- **Layout:** Dedicated wrapping line directly beneath `"Delete failed"` (Option A from the planning mockup, reusing the
  existing second-line slot that `Update required` uses inside the bounded scrollable attention box; settled on the
  planning questions page).
- **Execution mode:** No-workhorse mode (settled by planning policy; executor works at its own model, with same-model
  sub-agents allowed).
- **Review gate:** Single fresh-context **Opus 5.5** agent at **high** effort with the general review charter below
  (settled on the planning questions page).
- **Release note:** `No release note needed.` (folded full list only; settled on the planning questions page).

## Implementation outline and requirement sources

### Requirement sources

1. **User request (verbatim `TODO.md`, `## Plan follow-ups`):**
   > Show the actual provider error reason on failed environment deletes in sidebar attention. When deleting a
   > disposable environment fails (`HostStateView::Deleting { failure: Some(_) }`), the sidebar attention row currently
   > shows only **Delete failed** and leaves the provider's error reason in Hosts, even though `R-4S0RT` requires the
   > sidebar attention area to show the reason. Surface the actual failure reason directly in sidebar attention (no
   > redaction or hiding of why deletion failed) while keeping the link to Hosts (**Details**) for retry and preserving
   > `HostText` escaping (`R-07RYQ`). From plan `disposable-visibility-and-vocab`. Effort:
   > `efforts/disposable-environments-and-tensorlake-v1.md`.
2. **Effort brief (`efforts/disposable-environments-and-tensorlake-v1.md`):**
   - Part of finishing Wave 1 alongside `disposable-auto-suspend` (Steps 1a, 1b, and 1d have landed).
   - Keep provider handling neutral (`R-48XTJ`, `R-H9ZJQ`): no provider comparisons or hardcoded provider nouns in
     `attention.rs`.
   - Leave Wave 2 and any brief updates or new TODOs to review.
3. **Binding repository constraints:**
   - `R-4S0RT` (`CONTRACT/environments-sandbox-sessions.md`), `R-ADKGZ` / `R-HH78C`
     (`CONTRACT/environments-containers.md`), `R-07RYQ` (`CONTRACT/security.md`), `R-2CZJV` / `R-M37S7` / `R-J1X1F`
     (`CONTRACT/hosts-ui.md`), `R-7KPFS` / `R-N9C6S` / `R-ZXHK1` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`),
     `R-DKCFE` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), `R-VE9DD` / `R-A9CWW` / `R-44AXK`
     (`crates/gui/farhelm-gui/INTERNALS.md`), `R-WKWRY` (`crates/INTERNALS.md`).
   - `AGENTS.md`, "Changelog fragments" (`fix:` PR adds a `kind: fixed` fragment in `releasing/changelog.d/`), "Tests
     and validation", and `.agents/test-authoring.md`.
4. **Planner-proposed implementation choices:**
   - Add `pub(super) delete_failure: Option<HostText>` to `Row` in
     `crates/gui/farhelm-gui/src/session_list/attention.rs`, populated strictly inside `classify()`'s `Kind::Problem`
     branch via `HostText::from_host(reason)` when `host.state` is `HostStateView::Deleting { failure: Some(reason) }`
     and `!reason.trim().is_empty()`.
   - Keep `Row::words` as `String` (do not generalize `words` to `HostSentence`), and keep `attention.rs` separate from
     `hosts/identity/phase.rs::host_evidence` (which carries Hosts-specific `"Click Retry to try again"` prose that
     conflicts with the sidebar's **Details** action).
   - In `identity_line`, render `delete_failure` directly beneath `state` using
     `host_text::element(reason).min_w_0().text_color(theme::color(palette.fg_1))` (or `palette.warn_bright` if cleaner
     with the existing row hierarchy — using theme tokens only per `R-ZXHK1`), with no `.truncate()` so the full escaped
     reason wraps inside the bounded scrollable list (`R-DKCFE`).
   - In `row_element`, attach `delete_failure` directly to `"Delete failed"` inside the row's `HostSentence` (for
     example, `"Delete failed: <reason>"` before any `"; Credentials not delivered"` /
     `"; Setup or update needs attention"` suffix) rather than appending after an unrelated trailing warning; keep
     `HoverHelp::sentence(sentence)` (or switch to `HoverHelp::paragraphs` if needed for unclamped hover, noting the
     full escaped text is already drawn on the row and carried in the accessible name).
   - Include `row.delete_failure.clone()` in `LayoutKey`.
   - Update the stale module doc comment in `crates/gui/farhelm-gui/src/session_list/attention.rs` (lines 68–70).

### Stack shape (1 PR)

1. **`plan/sidebar-delete-error-reason/01-sidebar-delete-error-reason`** (`fix:` PR with `kind: fixed` changelog
   fragment):
   - Update `crates/gui/farhelm-gui/src/session_list/attention.rs` (`Row`, `classify`, `LayoutKey`, `row_element`,
     `identity_line`, and module doc comments).
   - Update and add tests in `crates/gui/farhelm-gui/src/session_list/attention/tests.rs`:
     - Failed-delete sidebar attention test for both Tensorlake sandboxes and Podman containers verifying the actual
       provider failure reason is painted directly in the row, preserved in accessible name and hover help, and keeps
       **Details** revealing Hosts.
     - `SPOOFING_CORPUS` escaping test (`R-07RYQ`) in both painted text and accessible name.
     - `classify()` precedence test (`R-2CZJV`) verifying `delete_failure == None` when `status.live` or
       `status.sign_in` outranks `Deleting { failure: Some(_) }`.
     - Compound-problem test (`Deleting { failure: Some(_) }` alongside `credential_warning` or `status.warned`)
       verifying `"Delete failed"` associates the reason cleanly before trailing warnings.
     - Empty/whitespace-only failure reason degrading cleanly to `"Delete failed"` with no extra line.
     - Extend `the_layout_key_follows_copy_and_buttons_but_not_progress` to verify `LayoutKey` changes when
       `delete_failure` changes.
     - Real-text-system `HeadlessAppContext` test (`R-VE9DD`, bundled fonts) verifying a long failure reason wraps
       across lines in the narrow sidebar without clipping while staying inside the bounded scroll region (`R-DKCFE`).
   - Update `R-EQYJ5` in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (summary, detail, and `enforced_by`) and
     add the new sidebar attention test to `R-4S0RT`'s `enforced_by` in `CONTRACT/environments-sandbox-sessions.md`.
   - Add a `releasing/changelog.d/<mnemonic>.md` fragment (`kind: fixed`) and remove the covered `TODO.md` entry.
   - Validate with `python3 scripts/record-test-run.py` running
     `cargo nextest run -p farhelm-gui session_list::attention`, `cargo clippy --all-targets -- -D warnings`,
     `python -B scripts/check-test-sleeps.py` (with its isolated interpreter per `docs/test-sleep-check.md`),
     `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`, and `dprint check`.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, changing `hosts/identity/phase.rs`,
adding inline Retry controls, or generalizing `Row::words`), run a fresh-context review at the executing session's own
model and effort using this exact charter, supplying the original request, decisions, outline, current diff, and
proposed departure:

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
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Checkout and resume protocol

- **The checkout:** This goal runs inside the checkout the executing session runs in, identified by the GitHub
  repository `scode/farhelm` (confirmed by checking that any remote of the nearest Git worktree or jj workspace
  containing the working directory points to `scode/farhelm`, compared by host, owner, and name). Confirm that first; if
  the nearest checkout does not match `scode/farhelm`, stop before the resume protocol, write nothing, and report the
  mismatch. All repository paths in this goal file are relative to that checkout root.
- **Resume protocol:** After claiming the plan per `plans/.agents/executing.md`, resolve the plan's record directory
  with `cargo xtask records path plan/sidebar-delete-error-reason` and invoke the `agent-resumeable` skill with that
  directory's `log.md`. If `log.md` already exists, read it in full and resume where the previous session left off,
  cross-checking against GitHub and VCS state rather than starting over; if it does not exist, start fresh.

## Execution mode

- **No-workhorse mode (explicitly chosen):** Do not send any unit of the executing agent's own decomposition to a weaker
  model or lower effort than its own. Never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` (if
  galaxy-brain is active when this run starts, stop it).
- Same-model sub-agents at the executing agent's own model and effort are permitted at the executing agent's judgment
  (using separate worktrees or jj workspaces if concurrent writers would conflict; the executing session owns the
  `jjstack` stack and every PR).
- **Exempt required sub-agents (`plans/AGENTS.md`, "Sub-agents this file requires"):** The resume check, cold reads of
  Blocked questions and reports, spec-compliance review (at the executing session's own model), the per-PR review gate
  below, and the single final holistic user-facing text review (step 11, pinned to `gemini-4-neon` at `high` effort via
  Antigravity if any user-visible wording changes) are mandatory and exempt from any delegation restriction.

## PR discipline and validation

- Follow `jjstack` and `plans/.agents/executing.md` ("Executing one plan"): base on `main@origin` (or the plan's own
  open PRs on resume, never another plan's PRs), stay on the step-6 base without rebasing onto `main@origin` mid-run or
  before delivery, name bookmarks `plan/sidebar-delete-error-reason/<nn>-<short-name>`, keep PRs as drafts (never mark
  ready, never merge), and restructure rather than stacking fixups on top.
- Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation", "TODO.md and FLAKES.md"),
  `.agents/test-evidence.md`, `.agents/validation.md`, and `.agents/test-authoring.md`.
- Never edit `plans/`, `efforts/`, or user-facing docs under `website/src/content/docs/` during execution.

## Review gate

Before finishing any PR in the stack, delegate an independent review to a **single fresh-context Opus 5.5 agent at high
effort** (explicit demand for model and effort; launch natively or via `scode-harness-shellout`, never pasting a raw
shell command here). Supply the checkout root, commit range/bookmark, output findings file in the executor's scratch
directory, `.agents/test-authoring.md` verbatim (since this PR edits tests), and this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all valid findings before pushing or delivering.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved with `realpath`):

- **Status file:** `farhelm-plan-sidebar-delete-error-reason-watchdog.json` in the parent directory of the executing
  checkout (never inside the `plan/sidebar-delete-error-reason` record directory).
- **Watched paths (`--path`):** checkout root, `$HOME`, `/tmp`, the parent directory holding the status file, the
  executing session's scratch directory, and any extra worktree/build filesystem created later.
- **Settings:** 60-second interval and default alert levels (filesystem under 5 GiB free or under 25% for <20 GiB or
  under 10% while <20 GiB; memory under 10% available while <4 GiB).
- **Verification, harness wiring, acting on alerts, and lifecycle:** Follow `scode-build-goal`'s "Resource watchdog"
  section (verify on throwaway status files with `--interval 5` first; run observer + sampler via the harness's monitor
  mechanism or plain background fallback if unavailable; check before launches and at natural boundaries; act on
  `ALERT`/`WORSE`/`STALE`/`ERROR` immediately; stop owned monitors at close).

## Decision logging and unattended fallback

- Log consequential design or implementation decisions in `plan/sidebar-delete-error-reason`'s `log.md` with a scannable
  `DECISION` label and the alternatives considered.
- **Unattended means no questions (`plans/AGENTS.md`):** Never ask the maintainer anything in conversation — no harness
  question tool, no approval prompt, no optional closing questions or offers of follow-up work. Resolve routine
  implementation forks within the agreed scope and log them as `DECISION`. If remaining work hits a decision only the
  maintainer can make (a material scope change, a weakened guarantee, or an unlisted rule change that needs the
  maintainer), push consistent work and block per `plans/.agents/executing.md`, step 10. Put things the maintainer
  should know and possible follow-ups in the delivery report.

## Done criterion

The goal is achieved when the single draft PR exists on GitHub, has passed its Opus 5.5 high review gate, required
validation checks, spec-compliance review (for a one-PR plan, one spec review commissioned for both step-8 and step-11
scopes satisfies both), and step-11 user-facing text review (if any user-visible copy changed), and satisfies the latest
`## Decisions` entry (if any). Delivering the report (including the effort reassessment summary) is the executor's
closing step (`plans/.agents/executing.md`, step 11), not part of the goal.

## Effort

`efforts/disposable-environments-and-tensorlake-v1.md`

## Spec compliance

### Must honor

- **`R-4S0RT`** (`CONTRACT/environments-sandbox-sessions.md`): Show the failed deletion's actual provider reason
  directly in the sidebar attention area and open Hosts (**Details**) for retry (no inline Retry button).
- **`R-ADKGZ`, `R-HH78C`** (`CONTRACT/environments-containers.md`): Apply the same failed-delete visibility neutrally to
  Podman containers as well as Tensorlake sandboxes.
- **`R-48XTJ`** (`INTERNALS.md`), **`R-H9ZJQ`**, **`R-0GR9Q`**, **`R-C2J4H`**
  (`crates/farhelm-helm/src/environment/CONTRACT.md`): Handle all disposable-environment providers neutrally from
  `HostStateView::Deleting { failure }` with no provider comparisons or hardcoded provider nouns in `attention.rs`.
- **`R-07RYQ`** (`CONTRACT/security.md`), **`R-7KPFS`**, **`R-BHA03`**, **`R-V21EK`**, **`R-3K9DF`**, **`R-N9C6S`**,
  **`R-95RYK`** (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Wrap the provider failure reason in
  `HostText::from_host` immediately when building `Row`, render it only via `host_text::element` / `HostSentence`
  (escaped and direction-isolated), and never concatenate it with app wording outside `HostSentence`.
- **`R-BN9KY`**, **`R-0GZCQ`**, **`R-KJ5VF`** (`CONTRACT/global.md`): Surface the concrete operational failure reason
  without redaction or hiding while keeping Hosts (**Details**) as the single Retry path.
- **`R-2CZJV`**, **`R-8VXDR`**, **`R-JPHQX`**, **`R-QSNZS`**, **`R-6KH77`**, **`R-3YMM2`**, **`R-Y6P3D`**,
  **`R-XJVWX`**, **`R-GE1TY`** (`CONTRACT/hosts-ui.md`): Populate `delete_failure` only on `classify()`'s
  `Kind::Problem` branch (never under `Kind::SignIn` or `Kind::Working`), preserve problem ordering, compound warnings,
  host naming, **Details** reveal, non-dismissibility, and amber-edge/cue rules.
- **`R-M37S7`**, **`R-J1X1F`** (`CONTRACT/hosts-ui.md`): Include `delete_failure` in `LayoutKey` so any change to the
  failure reason closes open session/marked menus below the attention list while keeping working-row step names out of
  `LayoutKey`.
- **`R-DKCFE`**, **`R-VBSGD`**, **`R-1WSEW`**, **`R-936S3`** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`):
  Keep the attention list bounded at 280 px or 45% of column height with scrollable rows and reachable header actions.
- **`R-R6TZG`** (`CONTRACT/keyboard-focus.md`), **`R-4J7VJ`**, **`R-01W00`**, **`R-WN3S5`**
  (`CONTRACT/desktop-chrome-and-ui.md`), **`R-AVV1M`**, **`R-VVCRW`**, **`R-WEG51`**
  (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): Expose the escaped failure reason to assistive technology and hover
  help beside the full sidebar edge, clearly associated with `"Delete failed"` even alongside compound warnings.
- **`R-ZXHK1`**, **`R-NJES0`** (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Use theme tokens only for text ink
  and keep label, help, and role on the row control.
- **`R-VE9DD`**, **`R-A9CWW`**, **`R-44AXK`** (`crates/gui/farhelm-gui/INTERNALS.md`): Set `min_w_0` on shrinking flex
  children, avoid `flex_1` on repeated text items, and verify wrapping layout using `HeadlessAppContext` with the real
  text system.
- **`R-WKWRY`** (`crates/INTERNALS.md`), **`R-G645K`**, **`R-4K6V3`**, **`R-8MRC4`** (`crates/gui/INTERNALS.md`): Keep
  `cargo clippy --all-targets -- -D warnings` green with no `unwrap`/`expect`, threads, sleeps, clocks, or detached
  tasks in GUI production code.

### Must change

1. **`R-EQYJ5`** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`) — _follows directly from settled behavior /
   already-confirmed `R-4S0RT` (PR 1)_:
   - **Current summary:**
     `A failed resume and a stopped or failed-to-delete sandbox or container are problem rows. Destruction in progress is a working "Deleting" row. Failed tunnels (while connected) and undelivered credentials are problem rows on a sandbox, container or ordinary SSH host, with a required protocol-skew Update taking precedence over undelivered credentials (R-2CZJV, R-JPHQX).`
   - **Planned summary:**
     `A failed resume and a stopped or failed-to-delete sandbox or container are problem rows; a failed deletion shows its non-blank provider failure reason escaped as host text alongside Details. Destruction in progress is a working "Deleting" row. Failed tunnels (while connected) and undelivered credentials are problem rows on a sandbox, container or ordinary SSH host, with a required protocol-skew Update taking precedence over undelivered credentials (R-2CZJV, R-JPHQX).`
   - **Current detail (paragraph 1):**
     `Beyond R-JPHQX and R-4S0RT: classify and problem in attention.rs classify a sandbox or container host's own trouble. "Resume failed", "Stopped" and "Delete failed" are problem rows; an environment being destroyed is a working "Deleting" row with an empty bar and no button. A sandbox's deletion that R-4S0RT has the sidebar show is therefore a "Deleting" row, and its failure a "Delete failed" row.`
   - **Planned detail (paragraph 1):**
     `Beyond R-JPHQX, R-4S0RT and R-ADKGZ: classify and problem in attention.rs classify a sandbox or container host's own trouble. "Resume failed", "Stopped" and "Delete failed" are problem rows; an environment being destroyed is a working "Deleting" row with an empty bar and no button. A sandbox or container deletion that R-4S0RT and R-ADKGZ have the sidebar show is therefore a "Deleting" row, and its failure is a "Delete failed" row that surfaces the non-blank provider failure reason escaped as HostText (R-07RYQ) in the row, hover help and accessible name alongside Details for retry in Hosts (degrading to "Delete failed" when the reason is empty or whitespace-only).`
   - **`enforced_by`:** Add the new sidebar attention test(s).
2. **`R-4S0RT`** (`CONTRACT/environments-sandbox-sessions.md`) — _follows directly from settled behavior (metadata-only
   `enforced_by` update in PR 1)_:
   - **Current text:** Unchanged.
   - **Planned change:** Add the new sidebar attention test(s) in
     `crates/gui/farhelm-gui/src/session_list/attention/tests.rs` to `enforced_by`.

### Concern checklist answers

- Root `INTERNALS.md` triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): **No** for all six
  (in-memory GUI rendering of existing `HostStateView::Deleting { failure: Option<String> }`).
- Path-independent concerns (wire/schema/fixtures, restart durability, installer/updater, agent CLI/terminal,
  outbound/credential/trust/destructive, per-harness/provider branches): **No** for all six (escapes untrusted provider
  text via `HostText` per `R-07RYQ`, neutral across providers).

### Execution-time compliance review

Run the execution-time spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change discovered during
execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step
10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected
runtime checks.

## Release note

No release note needed.
