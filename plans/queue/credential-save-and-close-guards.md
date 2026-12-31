# Plan: Blank credential saves, persistent named delivery warnings, and editor Save guards during Settings saves

## Goal

Fix two related Settings usability and correctness follow-ups under `efforts/user-experience-tweaks.md`:

1. **Blank credential replacement guard & persistent named delivery warnings (Settings → Credentials):**
   - Disable **Save** in the credential editor while a replacement token is empty or whitespace-only, update the
     replacement input tooltip so it no longer invites leaving the field empty to keep the saved value, and refuse
     whitespace-only replacement text on closing Save (`"a credential value is required"`) rather than sending a blank
     `PUT` (keeping the helm API's empty-replacement rule untouched).
   - Preserve an existing credential delivery warning when leaving the credential editor via **Back** or **Cancel**,
     adding a new credential, or cleanly replacing or deleting a _different_ credential; clear it only when the reported
     credential itself is replaced cleanly or deleted (and replace it when _any_ credential replacement finishes with
     new missed hosts).
   - Name the credential in both the pinned top warning banner and each per-host line
     (`Saved <credential>, but couldn't deliver to <host>: <reason>`), and tell the user in the overview help that they
     can either replace that credential again or choose **Retry** from the affected host's menu in the main window's
     **Hosts** panel.
2. **Prevent overlapping editor saves while a Settings save loop is running:**
   - While any Settings save loop (`self.save_loop.is_some()`, covering both closing saves and ordinary page saves such
     as a 20-second Tensorlake key check) is active, mark the footer **Save** button `.busy(...)` (preserving existing
     `.disabled(...)` states such as an empty replacement token, clean custom agent, or deleting recipe so ineligible
     buttons do not become busy tab-stops) with a runtime click guard in all three Settings editors (Credentials,
     Recipes when in Settings, and Custom agents), and disable **Save** in the recipe editor's _"Save these changes
     before leaving?"_ modal via `prompt::Answer::disabled_while(...)` plus a runtime guard.
   - Remove the now-unreachable `already_saving` join path in `settings/editing.rs` per
     `.agents/spec-compliance-review.md`, "Short UI operations". Keep Settings navigation and Search available, and
     preserve `PendingClose` for saves started _before_ Close.

### Acceptance criteria

- In Settings → Credentials, a blank or whitespace-only replacement disables **Save**, refuses on closing Save with
  `"a credential value is required"`, and never sends a blank `PUT` that would falsely clear an earlier delivery
  warning. The helm credential REST API keeps its `R-4G1V6` empty-replacement behavior unchanged.
- Leaving the credential editor via Back or Cancel, creating a new credential, or cleanly replacing/deleting credential
  B preserves credential A's delivery warning. Replacing credential A cleanly or deleting credential A clears it; any
  replacement with new delivery failures replaces the report with the new credential's failures.
- Both the pinned warning banner and each per-host line (`Saved <credential>, but couldn't deliver to <host>: <reason>`)
  name the credential, and the overview help mentions both replacing the credential again and choosing **Retry** from
  that host's menu in the main window's **Hosts** panel.
- While `SettingsDialog.save_loop.is_some()`, editor footer **Save** buttons (when not already disabled for an
  editor-local reason) are `.busy(...)` (`R-7P3DR`) and ignore clicks/Enter even before redraw, and the recipe leave
  modal's **Save** button is disabled (`Answer::disabled_while`) and guarded at runtime. `PendingClose` still waits for
  an editor save started before Close, and `already_saving` join machinery is removed.
- Three resolved review feedback items are removed (`review_feedback_queue/blank-credential-save-looks-like-retry.md`,
  `review_feedback_queue/trailing-closing-settings-hide-missed-credential.md`, and
  `review_feedback_queue/trailing-closing-save-resend-editor-save.md`, plus their `review_feedback_queue/INDEX.md`
  rows).
- The last code PR removes the covered entry from `TODO.md` (`## Plan follow-ups`).
- **Effort handling (`efforts/user-experience-tweaks.md`):** This is an ordinary code plan — leave
  `efforts/user-experience-tweaks.md` (`Status:`, direction, existing decisions, `## Review of <plan-slug>`, and new
  TODOs) to plan review. Reassess the effort in the delivery report, explaining what you learned and recommending how
  much to take on next (or stopping).

## Requirement sources and settled decisions

### User request and later decisions

- Originated from the landed-plan review of `settings-save-and-warning-feedback` (2026-12-31): the maintainer selected
  _"Go with the council's opinion where they are confident"_, adopting Q2 and Q3
  (`product-council/decisions/2026-12-31-settings-save-and-warning-feedback-landed-review.md`, both `confident`),
  grouped under `efforts/user-experience-tweaks.md`.
- **Delivery-warning clearing rule (maintainer-confirmed 2026-12-31, updates `R-JTP60`):** Keep credential A's delivery
  warning across Back/Cancel, adding a new credential, or cleanly replacing/deleting a different credential B; clear it
  only when credential A itself is replaced cleanly or deleted, or replace it when a later replacement finishes with new
  missed hosts.
- **Credential naming and retry guidance (maintainer-confirmed 2026-12-31, updates `R-GS2BM` and `R-JTP60`):** Name the
  credential in the pinned warning banner AND inside each per-host line
  (`Saved <credential>, but couldn't deliver to <host>: <reason>`), and mention both replacing the credential again and
  choosing **Retry** from that host's menu in the main window's **Hosts** panel.
- **Editor Save guard scope & visual state (settled by `R-7P3DR` and Short UI operations):** Gate on
  `self.save_loop.is_some()` (matching ordinary Settings pages in `settings/editing.rs`), use `.busy(...)` on editor
  footer Save buttons (preserving existing `.disabled(...)` conditions so ineligible Save buttons stay disabled rather
  than becoming busy tab-stops), disable `"Save"` in the recipe leave modal with `prompt::Answer::disabled_while(...)`
  plus a runtime guard, and remove the now-unreachable `already_saving` join path.
- **Per-PR review gate (settled 2026-12-31):** Option 1 — single fresh-context reviewer on `opus` at `high` effort.
- **Execution mode (settled 2026-12-31):** Explicit no-workhorse mode (authorizes stopping `scode-galaxy-brain` if
  active).

### Binding repository constraints

- Module spec tree routed by `scripts/spec-for` on `crates/gui/farhelm-gui/src/settings.rs`,
  `crates/gui/farhelm-gui/src/settings/` (`credentials.rs`, `credentials/editor.rs`, `frame.rs`, `editing.rs`,
  `recipes/editor.rs`, `recipes/editor/leaving.rs`, `custom_agents.rs`) and separate `--part` checks
  (`--part environments-credentials`, `--part environments-recipes`, `--part settings-and-preferences`)
  (`CONTRACT/environments-credentials.md` `R-4G1V6`, `R-JTP60`, `CONTRACT/environments-recipes.md` `R-GS2BM`, `R-H6N07`,
  `CONTRACT/settings-and-preferences.md` `R-2743Q`, `R-MBG7X`, `CONTRACT/helm-connection.md` `R-G9KB0`,
  `CONTRACT/keyboard-focus.md` `R-YNKQ8`, `R-R6TZG`, `CONTRACT/desktop-chrome-and-ui.md` `R-4J7VJ`,
  `crates/gui/farhelm-gui/src/settings/INTERNALS.md` `R-4ZHP5`, `crates/gui/farhelm-gui/src/store/CONTRACT.md`
  `R-7P3DR`).
- `efforts/user-experience-tweaks.md` constraints: keep scope focused on wording, guidance, focus, and Settings polish;
  leave running-work / permission / data-policy changes out of scope.
- `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation", "Code rules"),
  `.agents/validation.md`, `.agents/test-authoring.md`, `.agents/test-evidence.md`, `.agents/spec-compliance-review.md`,
  and `.agents/user-facing-text-review.md`.

### Planner-proposed implementation choices

- Split into two clean reviewable PRs across nearly disjoint files:
  - PR 1: Credential blank-save guard, persistent named delivery report, and `R-4G1V6`/`R-JTP60`/`R-GS2BM` spec updates.
  - PR 2: Editor Save guards during `save_loop`, `already_saving` removal, `R-H6N07`/`R-4ZHP5`/`R-MBG7X` spec updates,
    and `R-G9KB0` manifest pin.
- Reuse `WeakEntity<SettingsDialog>` passed into `Recipes::new` (matching `Checkouts` and `Transfer`) so
  `recipes::Editor` queries `dialog.save_loop.is_some()` through `Host::Recipes` in both `footer()` (leaving `AddHost`
  untouched) and `ask_leave()`.

## Implementation outline

### PR 1: `plan/credential-save-and-close-guards/01-blank-save-and-report-name`

1. **`crates/gui/farhelm-gui/src/settings/credentials/editor.rs`:**
   - Disable **Save** whenever `this.secret_value().trim().is_empty()` for both adding and replacing (removing the
     `!replacing` carve-out).
   - Update the replacement input tooltip from `"or leave empty to keep the current one"` to match disabled Save (e.g.
     `"Paste a new token to replace the saved one"`).
2. **`crates/gui/farhelm-gui/src/settings/credentials.rs` and `frame.rs`:**
   - Remove the `replacing && secret.trim().is_empty()` early return in `malformed()` so whitespace-only replacement
     text refuses with `"a credential value is required"` on closing Save instead of sending a blank `PUT`. Keep the
     helm API (`crates/farhelm-helm/src/credentials.rs`) unchanged (`R-4G1V6`).
   - Replace `Credentials::undelivered: Vec<DeliveryFailure>` with `Option<DeliveryReport>` carrying both the credential
     name and its delivery failures, and replace `close_editor`'s `(deleted, undelivered)` pair with a small local
     close-reason enum (removing `#[allow(clippy::too_many_arguments)]`).
   - Preserve the existing `DeliveryReport` on Back/Cancel, on creating a new credential, and on cleanly replacing or
     deleting a different credential. Clear it when the reported credential is replaced cleanly (0 failures) or deleted;
     replace it when any replacement finishes with new failures.
   - Show the credential name in the pinned warning banner (`frame.rs`) and in each per-host overview line
     (`Saved <credential>, but couldn't deliver to <host>: <reason>`), and include guidance in the overview that the
     user can either replace the credential again or choose **Retry** from that host's menu in the main window's
     **Hosts** panel.
3. **Specs, tests, queue cleanup, changelog:**
   - Update `CONTRACT/environments-credentials.md` (`R-4G1V6` GUI clarification and `R-JTP60`) and
     `CONTRACT/environments-recipes.md` (`R-GS2BM`), reconciling `enforced_by`.
   - Update existing tests in `crates/gui/farhelm-gui/src/settings/credential_tests.rs` (including the old blank-replace
     and Back-clearing expectations at lines ~401, ~681, and ~1545
     `a_replacement_sends_only_the_secret_and_shows_the_hosts_it_did_not_reach`, plus delivery-warning assertions) and
     add tests covering disabled blank/whitespace replacement, closing Save whitespace refusal, Back/Cancel
     preservation, cross-credential add/replace/delete preservation, same-credential clean replace/delete clearing, and
     credential-named banner/lines + Retry-in-Hosts help.
   - Update module/doc comments in `crates/gui/farhelm-gui/src/settings/credentials.rs` (`:19–35`) to reflect the new
     blank-replacement and warning-persistence behavior (citing rule IDs).
   - Remove `review_feedback_queue/blank-credential-save-looks-like-retry.md` and its `review_feedback_queue/INDEX.md`
     entry. Add a changelog fragment under `releasing/changelog.d/`.

### PR 2: `plan/credential-save-and-close-guards/02-disable-editor-saves-during-save-loop`

1. **Gate all Settings editor Save controls on `SettingsDialog.save_loop.is_some()`:**
   - Pass `dialog: WeakEntity<SettingsDialog>` (for live click/save-handler checks) alongside render-time
     `save_loop_active` from `SettingsDialog` (`crates/gui/farhelm-gui/src/settings.rs`) into the footers of:
     - Credential editor (`settings/credentials/editor.rs`),
     - Recipe editor (`settings/recipes/editor.rs`, only when in Settings via `Host::Recipes`), and
     - Custom-agent editor (`settings/custom_agents.rs`, also including the save-loop busy state in its
       `ActionFrame::capture` guard per `R-2JC9M`). Each click/Enter save handler MUST query **live**
       `dialog.save_loop.is_some()` via `WeakEntity<SettingsDialog>` (never a frame-captured `bool` snapshot) so
       pre-redraw presses cannot slip through (`R-G9KB0`).
   - Apply `.disabled(already_disabled)` and `.busy(own_busy || (!already_disabled && save_loop_active))` so ineligible
     Save buttons (empty token, clean custom agent, deleting recipe) stay disabled instead of becoming busy tab-stops,
     while eligible Save buttons stay busy per `R-7P3DR`.
   - Pass `dialog: WeakEntity<SettingsDialog>` into `Recipes::new` (at its single call site in
     `crates/gui/farhelm-gui/src/settings.rs`, matching `Checkouts` and `Transfer`) so
     `settings/recipes/editor/leaving.rs` (`ask_leave`) disables the modal's **Save** button via
     `prompt::Answer::disabled_while(...)` with a clear user-facing reason (exposed to hover help and assistive
     technology per `R-4J7VJ` and `R-R6TZG`) while `save_loop.is_some()`, starts focus on **Keep editing** when opened
     with **Save** disabled (`R-YNKQ8`, since `Question::starts_focus_on_cancel` checks only `confirm_enabled`), ensures
     the open modal re-enables **Save** once `save_loop` ends, and guards its callback against live
     `save_loop.is_some()` at runtime.
   - Remove the now-unreachable `already_saving` join path in `settings/editing.rs` (and update its comments around
     `:1136` plus any tests that only existed to exercise that eliminated overlap) per Short UI operations, while
     keeping `PendingClose` intact for saves started before Close and keeping Settings navigation and Search available.
2. **Specs, manifest, tests, queue cleanup, TODO, changelog:**
   - Pin `"R-G9KB0"` in `crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md`'s `implements_rules`.
   - Update `CONTRACT/environments-recipes.md` (`R-H6N07`), `CONTRACT/settings-and-preferences.md` (`R-2743Q`,
     `R-MBG7X`), and `crates/gui/farhelm-gui/src/settings/INTERNALS.md` (`R-4ZHP5`) to reflect editor Save buttons and
     the recipe leave prompt's Save waiting while a Settings save loop is running.
   - Add regression tests covering: a slow `save_loop` (such as a 20-second Tensorlake key check during Close or
     ordinary page Save) with open credential, recipe (footer and leave modal, verifying initial focus on **Keep
     editing** when opened with **Save** disabled, disabled reason text, and **Save** re-enabling once `save_loop`
     ends), and custom-agent editors; pre-redraw click-handler invocations after `save_loop` starts; and `PendingClose`
     still waiting for an editor save started before Close.
   - Remove `review_feedback_queue/trailing-closing-settings-hide-missed-credential.md` and
     `review_feedback_queue/trailing-closing-save-resend-editor-save.md` (plus their `review_feedback_queue/INDEX.md`
     entries; leave `trailing-later-custom-agent-refusal-hides.md` and `undelivered-credentials-no-way-back.md` in the
     queue).
   - Remove the covered entry from `TODO.md` (`## Plan follow-ups`) and add/update the changelog fragment.
   - If rendered GUI golden scenes change (e.g. credential editor tooltip or warning banner scenes), update and publish
     `crates/gui/farhelm-gui/tests/goldens.txt` per `.agents/validation.md` after visually inspecting every changed
     scene.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, adding a live host-warning push
subscription to auto-clear credential warnings after Hosts retries, or building a new cross-dialog save scheduler), run
a fresh-context review at the executing session's own model and effort with this charter:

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
  the plan's record `plan/credential-save-and-close-guards`, resolved via
  `cargo xtask records path plan/credential-save-and-close-guards` (`plans/.agents/outside-files.md`, "Files outside the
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
  status file at `farhelm-plan-credential-save-and-close-guards-watchdog.json` in the parent directory of the executing
  checkout (never inside the plan record directory). Watch the executing checkout root, `$HOME`, `/tmp`, the status
  file's directory, the session's scratch directory, and any worktree/build directory on another filesystem at a 60s
  interval, verifying the delivery mechanism on throwaway status files first and acting on `ALERT`/`WORSE`/`STALE` per
  `scode-build-goal`, "Resource watchdog" (stopping the watchdog when the plan closes).

## Stack, PR discipline, and review gate

- Set up the base on `main@origin` (or the plan's own open PRs on resume, never another plan's PRs) per
  `plans/.agents/executing.md`, step 6. Stay on that base for the rest of the run; do not rebase onto `main@origin`
  mid-stack or before delivery.
- Use `jjstack` with bookmarks `plan/credential-save-and-close-guards/01-blank-save-and-report-name` and
  `plan/credential-save-and-close-guards/02-disable-editor-saves-during-save-loop`. Keep PRs as drafts; never mark a PR
  ready and never merge. Restructure a PR in place rather than stacking fixups. Never edit `plans/`,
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
  `scripts/spec-for check`, `scripts/todo-picker.py check`, focused `farhelm-gui` Settings/credential/recipe tests via
  `scripts/record-test-run.py`, and GUI goldens if rendered scenes change). Log major choices with `DECISION` in the
  plan's working log.

## Unattended fallback and done criterion

- Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation, not even
  an optional question or offer. Resolve routine implementation forks within the agreed scope and log them as
  `DECISION`. Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule change that
  needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block per
  `plans/.agents/executing.md`, step 10 (`queue block` after cold read). Put things to know, effort reassessment, and
  possible follow-ups in the delivery report.
- **Done criterion:** Both PRs exist as drafts on GitHub, pass validation and their `opus` `high` review gates, satisfy
  the latest `## Decisions` entry (if any), and complete step 11 of `plans/.agents/executing.md` (whole-stack
  spec-compliance review and user-facing text review). Delivering the report is the closing step.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `R-4G1V6`, `R-52Y2H` (`CONTRACT/environments-credentials.md`): Keep secrets write-only and keep the helm credential
  REST API's empty-replacement behavior unchanged.
- `R-87W6Z`, `R-RW2E7`, `R-CQFT2` (`CONTRACT/environments-credentials.md`): Failed credential saves (including
  whitespace-only closing Save) keep the draft and show the reason; closing Settings counts the credential draft as
  unsaved; Delete confirmation and in-use guards stay intact.
- `R-JP9V3`, `R-XT92Q` (`CONTRACT/environments-recipes.md`) and `R-42X20` (`CONTRACT/environments-credentials.md`):
  Preserve credential delivery push semantics, host amber warning tracking, and reconnect retry behavior.
- `R-7P3DR` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`): While a save is in flight, eligible Save buttons are busy
  (not disabled) so they keep focus and Tab order while ignoring presses; already-disabled Save buttons stay disabled.
- `R-G9KB0` (`CONTRACT/helm-connection.md`): Presses act on the frame shown; runtime click guards check live
  `dialog.save_loop.is_some()` so pre-redraw presses cannot slip through.
- `R-9VCZC`, `R-NR1D5`, `R-NS0X3`, `R-7HPJ6`, `R-56SP9`, `R-T2QB1`, `R-EV4ZQ`, `R-QAZZH`
  (`CONTRACT/settings-and-preferences.md`): Never auto-replay a refused save; keep Settings navigation, Search, and
  draft discarding/editing usable during `save_loop`; preserve `PendingClose` for saves started before Close.
- `R-V4P1S`, `R-DK175`, `R-8E0C9`, `R-R6TZG`, `R-YNKQ8`, `R-2805S` (`CONTRACT/keyboard-focus.md`) and `R-4J7VJ`
  (`CONTRACT/desktop-chrome-and-ui.md`): Return focus only when the user waited; expose busy/disabled state and disabled
  reason to hover help and assistive technology; start the recipe leave prompt on **Keep editing** when **Save** is
  disabled.
- `R-TTVXZ` (`crates/gui/farhelm-gui/src/settings/recipes/CONTRACT.md`): Leave Add host's embedded recipe editor
  (`Host::AddHost`) unaffected by Settings' `save_loop`.
- `R-2JC9M`, `R-FCTN5`, `R-4EZSC` (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`) and `R-PEX44`
  (`crates/gui/farhelm-gui/src/settings/credentials/INTERNALS.md`): Preserve custom-agent footer `ActionFrame`/per-page
  IDs, closing missed-hosts focus recovery, and credential editor Back/Cancel wait while its own Save/Delete is in
  flight.
- `R-0GZCQ` (`CONTRACT/global.md`): Every failed operation surfaces a concrete error and never closes as though it
  succeeded.

### Must change

- **`R-JTP60` (`CONTRACT/environments-credentials.md`) — maintainer-confirmed (2026-12-31):**
  - _Current summary:_ "A successful credential save that missed hosts closes and clears the editor. Keep a compact
    warning visible above the scrolling Credentials overview and make each affected host and reason reachable by
    keyboard and pointer. After ordinary Save, return focus to the previous control or edited row if the user waited. A
    close that sent or awaits the save follows R-MBG7X."
  - _Planned new summary & detail (PR 1):_ Keep the existing rules, and add that both the compact pinned warning banner
    and each per-host line name the credential, the overview help explains retrying by replacing the credential again or
    choosing **Retry** from that host's menu in the main window's **Hosts** panel, and leaving an editor via Back or
    Cancel, adding a new credential, or cleanly replacing or deleting a different credential preserves the report until
    the reported credential itself is replaced cleanly or deleted (or a later replacement reports new missed hosts).
    Record the 2026-12-31 maintainer confirmations for `R-JTP60`, `R-GS2BM`, and `R-4G1V6` in `spec-lore/HISTORY.md`
    (`R-SMCM7`) and update `enforced_by`.
- **`R-GS2BM` (`CONTRACT/environments-recipes.md`) — maintainer-confirmed (2026-12-31):**
  - _Current summary:_ "Saving a replacement commits first, waits at most 20 seconds for delivery, and reports
    `Saved, but couldn't deliver to <host>: <reason>` for failed or late hosts."
  - _Planned new summary & detail (PR 1):_ Update the reported per-host line format to
    `Saved <credential>, but couldn't deliver to <host>: <reason>` (with confirmation recorded in `spec-lore/HISTORY.md`
    and `enforced_by` updated).
- **`R-4G1V6` (`CONTRACT/environments-credentials.md`) — routine GUI wording alignment (no security boundary change):**
  - _Current summary:_ "An empty credential replacement keeps the saved value, and Settings never returns a saved secret
    except in an explicit opt-in configuration export with credentials included."
  - _Planned new summary & detail (PR 1):_ "In the helm API an empty credential replacement keeps the saved value, while
    the Settings credential editor disables Save for empty or whitespace-only replacements (and refuses whitespace-only
    replacement text on closing Save) so blank saves cannot masquerade as delivery retries; Settings never returns a
    saved secret except in an explicit opt-in configuration export with credentials included." (Update `enforced_by`
    with the GUI blank-replacement test.)
- **`R-H6N07` (`CONTRACT/environments-recipes.md`) — routine alignment (PR 2):**
  - _Current summary:_ "The recipe editor replaces the list in place; leaving it by its own Back or Cancel with unsaved
    changes asks whether to save, discard or keep editing, and closing Settings includes the draft in the dialog's
    unsaved-changes question, except while the recipe's Delete is out (R-NS0X3; a save in flight: R-DBKX9)."
  - _Planned new summary & detail (PR 2):_ Add that in Settings, while a Settings save is running (`R-2743Q`), the
    editor's footer Save stays busy and the leave question's **Save** answer is disabled (starting focus on **Keep
    editing** when opened then, `R-YNKQ8`), leaving Add host's embedded editor (`R-TTVXZ`) unaffected.
- **`R-2743Q` (`CONTRACT/settings-and-preferences.md`) — routine alignment (PR 2):**
  - _Current summary:_ "... Forms have one footer Save and Discard on pages with unsaved changes (the recipe and
    credential editors' actions too). ..."
  - _Planned new summary & detail (PR 2):_ Add that while a Settings save (a page Save or a closing Save) is running,
    eligible Save buttons in open Settings editors (Credentials, Recipes, Custom agents) stay busy so editor saves
    cannot overlap the running save.
- **`R-MBG7X` (`CONTRACT/settings-and-preferences.md`) — routine alignment (PR 2):**
  - _Current summary:_ "A saving close sends saves one at a time; the first failure, a credential replacement that
    missed hosts while closing, two different unsaved Tensorlake keys, a Tensorlake key whose save has to ask first
    (R-QAZZH), or an earlier refused Save nobody has seen (R-NS0X3) keep Settings open. ..."
  - _Planned new summary & detail (PR 2):_ Note in detail (and align with `R-2743Q`) that while a saving close runs,
    open Settings editors hold eligible Save buttons busy (and the recipe leave prompt disables Save) so an editor save
    cannot finish ahead of earlier saves or race the loop.
- **`R-4ZHP5` (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`) — routine alignment (PR 2):**
  - _Current summary:_ "Closing Settings checks every loaded draft and runs each form's Save in sequence, waiting for
    each; a refusal stops the sequence and keeps Settings open. Reveal the affected form only if the user waited,
    otherwise report the problem in place even during search (R-MBG7X)."
  - _Planned new summary & detail (PR 2):_ Add that while `SaveLoop` runs (for either a page Save or a closing Save),
    open Settings editors mark eligible Save buttons busy, the recipe leave prompt disables **Save**, and click/save
    handlers guard against live `save_loop.is_some()`, making the old `already_saving` join path unnecessary (while
    `PendingClose` continues to wait for saves started before Close, `R-4EZSC`).
- **`crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md` manifest — routine manifest honesty fix (PR 2):**
  - Pin `"R-G9KB0"` in `implements_rules` (`["R-MSEN9", "R-G9KB0"]`).

### Planning concern answers

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: No. Helm credential REST API, database schema, wire
  messages, restart survival, and installer/updater layout are unchanged; `DeliveryReport` is in-memory Settings dialog
  state only.
- CLI surface agents are taught / what an agent sees in its terminal: No.
- Outbound connection / credential / trust / destructive action: Yes — credential UI flow in Settings → Credentials.
  Opened `CONTRACT/environments-credentials.md`, `CONTRACT/environments-recipes.md`,
  `CONTRACT/settings-and-preferences.md`, `CONTRACT/helm-connection.md`, and `crates/SHARED/agent-credentials.md`.
  Prevents false-retry clearing and hidden delivery warnings; weakens no security or write-only guarantee.
- Per-harness / per-provider branches outside maps: No.
- Short UI operations: Closes an unapproved overlap (`SettingsDialog.save_loop` vs. open editor Save buttons and the
  recipe leave modal's Save) by gating all editor Save controls on live `save_loop.is_some()` and removing the
  now-unreachable `already_saving` join machinery. Leaving Settings navigation, Search, and draft discard/edit available
  during `save_loop` preserves explicit spec guarantees (`R-MBG7X`, `R-7HPJ6`, `R-EV4ZQ`) reaffirmed by the maintainer
  in Q3; `PendingClose` preserves `R-NR1D5`/`R-4EZSC`.

At execution, run the whole-stack spec-compliance review once at step 11 (`plans/.agents/executing.md`, "Executing one
plan", step 11) and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change that
needs the maintainer is a block. Verified local text and spec corrections do not restart ordinary code review, scope
reassessment, or unaffected runtime checks.

## Release note

No release note needed.
