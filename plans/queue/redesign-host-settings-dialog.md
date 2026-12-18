# Redesign the host settings dialog

## Goal

Replace the narrow, single-column scrolling host settings dialog (`480px` wide) in the GPUI desktop app with a
structured two-pane split dialog modeled on the normal Settings dialog (`crates/gui/farhelm-gui/src/settings/`), reusing
its shared layout primitives, pinned footer `Discard` / `Save` controls for `Checkouts` and `Credentials`, sidebar
unsaved dots, and visual tokens.

### Acceptance criteria

- `HostSettingsDialog` renders as a `720px` wide by `600px` fixed-height dialog (capped to the viewport by
  `DialogFrame`) using `DialogFrame::split_body()`, keeping the existing fixed header (host mark tile when
  `supports_appearance`, truncated display name, inline status dot + phase label + optional `"Farhelm <build>"`,
  top-right close button) and pinned footer (`Close` button wired through the dismissal hook and explicit-Save /
  dirty-page note).
- A fixed `178px` left sidebar lists the 5 existing sections in their exact existing order (no search box, no group
  headers, no redundant `"This host"` scope label in the page heading):
  1. **Connection** (all host kinds: SSH shows `Destination`, `Alias`, and `Tailscale host`; non-SSH shows `Alias`)
  2. **Appearance** (when `HostKind::supports_appearance`: 16-icon 8x2 pressed-button grid, 8-color swatch row, live
     `"In the session list"` preview)
  3. **Checkouts** (all host kinds: `CheckoutField::folder`)
  4. **Permissions** (all host kinds: grouped into two cards — **Sessions & commands** keeping **Manage sessions on this
     host without asking** strictly between **Start YOLO sessions without asking** and **Run farhelm commands without
     asking**, and **Links** for the two link switches — using `card::switch_copy` full-row switches)
  5. **Credentials** (only when `HostKind::offers_credentials`, i.e., ordinary SSH hosts: intro + catalog status,
     **GitHub token**, **Claude Code**, **Codex**, and outcome lines)
- Each sidebar button is a `Tier::Nav` button with a tinted `20x20` icon tile (from the shared `frame::tile` helper),
  accessible label, hover help, `Role::Button`, `.pressed(selected)`, and (on **Checkouts** and **Credentials**) a `6x6`
  unsaved dot (`editing::dot`) with accessible indication whenever that section holds unsaved or saving edits.
- Both independently scrolling panes inside `DialogFrame::split_body()` (the right-pane body and the sidebar list when
  overflowed) are wrapped in `focus::scroll_region(scroll_from_controls(..., &scroll), &scroll)` with `min_w_0()` /
  `min_h_0()` on shrinking flex children.
- **Checkouts** and **Credentials** use Settings-style pinned footer `Discard` and `Save` buttons (separated from
  `Close` by `separate_close()`), with per-page element IDs, shown-page-only `ActionFrame` presentation, and
  draft-version / `ActionFrame` binding (preserving `Credentials`' `ActionFrame<HostCredentialsView, bool>`, mirroring
  `R-2JC9M` and `R-G9KB0`) so a pointer press held across a page switch cannot trigger the next page's action. On
  **Checkouts**, **Use default** is relocated to the card heading or a row action so it stays visible while
  `CheckoutField::with_pinned_save` is enabled (preserving `read_generation` / `R-ZHDR3`).
- Closing the dialog with an unsaved **Checkouts** or **Credentials** draft prompts with **Keep editing** / **Discard**
  (no **Save** button on the close prompt, preserving the deliberate design in
  `crates/gui/farhelm-gui/src/hosts/settings.rs` so credential delivery results remain readable), naming whichever
  section(s) are unsaved (**Checkouts**, **Credentials**, or both, per `R-CYFE7` / `R-DBKX9`). **Connection**'s
  `Destination` and `Alias` stay inline click-to-edit (`Edit` -> `Save` / `Cancel`); switching away from **Connection**
  while an idle `Destination` or `Alias` editor is open cancels that editor cleanly so pressing `Escape` on another page
  never cancels a hidden field (an in-flight save whose attempt fails remains handled without swallowing `Escape` on
  another page).
- `CheckoutField` and `HostCredentialsSection` are created eagerly once at open and kept alive across section switches
  so `expected_identity`, catalog reads, drafts, pending saves, and outcome lines persist for the dialog opening.
- All controls preserve existing HTTP routes, `OpKey::host(&id)` single-flight saving, no-optimistic-UI rendering, push
  reconciliation, launch-wait checks, untouched-alias no-op close, and theme-token-only styling.
- All tests in `crates/gui/farhelm-gui/src/hosts/settings/tests.rs` pass (plus new tests for section switching, pinned
  footer Save/Discard, held-press guard, Checkouts discard prompt, unsaved dots, and idle Connection editor cancellation
  on switch).
- The 6 host-settings golden PNGs (`crates/gui/farhelm-gui/src/goldens/hosts.rs`) are updated to match the new layout,
  and the source `TODO.md` entry is removed in the last PR.

## Original request and decisions already made

### Source TODO entry (verbatim)

- **Redesign the host settings dialog.** Redesign the host settings dialog, which is now a very long scrollable thing
  that's annoying. It needs to be much more structured. Details are TBD during planning.

### Maintainer instruction (verbatim)

> Let's take inspiration from the normal settings dialog and be consistent with that style. Please make a realistic
> mockup for the planning page.

### Settled decisions (from planning questions page)

1. **Dialog size:** `720 x 600 px`, capped to the viewport by `DialogFrame`.
2. **Sidebar pages:** 5 separate pages (`Connection`, `Appearance`, `Checkouts`, `Permissions`, `Credentials`), keeping
   existing section names and order.
3. **Save button placement & close prompt:** Pinned footer `Discard` / `Save` for `Checkouts` and `Credentials`
   (matching the normal Settings dialog), keeping `Keep editing` / `Discard` on the close prompt (no `Save` on the close
   prompt), and keeping `Connection`'s `Destination` and `Alias` as inline `Edit` -> `Save` / `Cancel`. (Closes the
   `R-VJ0D4` checkout-folder silent-drop gap.)
4. **Sidebar unsaved dots:** Show the `6x6` unsaved dot on `Checkouts` and `Credentials` (matching the normal Settings
   dialog).
5. **Review gate:** Single fresh-context `gpt-6.3-astra` agent at `medium` effort with the general review charter.
6. **Release note:** `No release note needed.`

## Implementation outline and requirement sources

### Requirement sources

- **User request & settled decisions:** Split-pane layout matching the normal Settings dialog, `720x600`, 5 pages,
  pinned footer `Discard`/`Save` for `Checkouts` and `Credentials`, `Keep editing`/`Discard` close prompt, sidebar
  unsaved dots on `Checkouts` and `Credentials`, `gpt-6.3-astra` `medium` review gate.
- **Binding repository constraints:** `CONTRACT/hosts-connection.md` (`R-G8CKR`, `R-FDMZZ`, `R-MQYRV`, `R-2W26P`,
  `R-DF4WV`, `R-KAS2T`), `CONTRACT/agent-cli-approvals.md` (`R-4WE27`, `R-532BN`),
  `CONTRACT/environments-credentials.md` (`R-WTKZZ`), `CONTRACT/keyboard-focus.md` (`R-W4PPP`, `R-K8WN2`),
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-4QMTF`, `R-GN61V`, `R-ZXHK1`),
  `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-4XB1H`), `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`
  (`R-G6A1Q`, `R-Z5FGQ`, `R-G3W5K`, `R-W7RS3`, `R-G409B`, `R-VJ0D4`), `crates/gui/farhelm-gui/src/settings/INTERNALS.md`
  (`R-2JC9M`, `R-ZHDR3`, `R-8YPQ2`), `website/AGENTS.md` (do not edit `website/src/content/docs/` or
  `scripts/docs-shots/`).
- **Planner-proposed implementation choices:** Reuse `settings/card.rs`, `settings/frame.rs`, `settings/editing.rs`, and
  `settings/checkout_field.rs` via `pub(crate)` promotions instead of duplicating styling or editing helpers; keep
  `page_heading`, flat sidebar list, and `failure_line` local to `hosts/settings.rs` (Settings' sidebar has search,
  groups, match counts, and custom-agent labels that host settings lacks); omit the search input and omit the redundant
  `"This host"` scope badge; cancel an idle open `Destination`/`Alias` editor on page switch; keep `CheckoutField` and
  `HostCredentialsSection` eagerly constructed (do not copy Settings' lazy loading); keep the changelog fragment in PR 2
  (the commit that introduces the user-visible change).

### Existing mechanisms reused

- `DialogFrame` (`components/dialog.rs`): `width`, `fixed_height`, `split_body`, `footer_lead`, `separate_close`,
  `notices`, header band, and footer layout (already used; keep `hosts/settings.rs::heading` intact).
- `Button` (`Tier::Nav`, `Tier::IconChoice`, `Tier::ColorChoice`), `Checkbox::switch().content(...)`, `Refused`,
  `named_credentials`.
- `settings/card.rs`: promote `heading`, `rows` (already wraps `surface`, so omit `card::surface`), `help`,
  `switch_copy` (widen `description` from `&'static str` to `impl Into<SharedString>` so `Permission::help` passes
  directly), and `caption` (for `appearance.rs` / `credentials.rs` 12px card labels). Omit `card::agent_mark`.
- `settings/frame.rs`: promote `heading_band`, `SIDEBAR_WIDTH`, a newly extracted `tile(...)` (from `Section::tile`),
  and `page_pane(...)` (sets `bg(settings_page)`, `min_h_0`/`min_w_0`, padding, `focus::scroll_region`, and
  `scroll_from_controls`).
- `settings/editing.rs`: promote `dot`, `EditState`, and `SaveReceipt` (or the minimal subset needed for
  `HostSettingsDialog`'s footer and sidebar dots).
- `settings/checkout_field.rs`: promote `with_pinned_save`, `save_from_settings`, `discard`, `edit_state`,
  `edit_revision`.

### Out of scope

- Changing helm/supervisor HTTP routes, persisted schema, or wire protocol.
- Moving Add, Remove, Uninstall, Update, Setup, or Suspend/Resume dialogs into Host settings.
- Adding a search input or persisting the selected tab across dialog openings.
- Editing `website/src/content/docs/` or `scripts/docs-shots/` (an optional brief pointer note in
  `website/docs-notes.d/` noting that `manage-hosts.mdx` and `start-a-session.mdx` screenshots/wording reflect the old
  single-column layout is allowed).

### PR stack

1. **`plan/redesign-host-settings-dialog/01-share-settings-layout-helpers`**
   - Promote the shared helpers listed above from `pub(super)` to `pub(crate)` in `crates/gui/farhelm-gui/src/settings/`
     (`card.rs`, `frame.rs`, `editing.rs`, `checkout_field.rs`), matching `settings.rs`'s existing `pub(crate)` export
     convention.
   - Widen `card::switch_copy`'s `description` parameter to `impl Into<SharedString>`.
   - Extract `frame::tile` (called by `Section::tile`) and `frame::page_pane`.
   - Ensure no behavior changes in the normal Settings dialog or launcher.

2. **`plan/redesign-host-settings-dialog/02-split-pane-host-settings`**
   - Migrate `crates/gui/farhelm-gui/src/hosts/settings.rs` (plus minimal card-row wrapping in `appearance.rs` and
     `credentials.rs`) to the `720x600` two-pane `DialogFrame::split_body()` layout using `frame::page_pane`,
     `frame::heading_band`, `frame::tile`, and `card::rows` / `card::heading` / `card::switch_copy` / `card::caption`.
   - Add `page: Page` (5 variants in existing order) and `page_scroll: ScrollHandle` (reset to `Point::default()` on
     page switch). Keep the sidebar scrollable and wrapped in `focus::scroll_region(scroll_from_controls(...))` when it
     overflows. Use ordinary tooltips on nav buttons (or register with `R-8EQFY` if using `.beside_list(...)`).
   - Add `discard()` and `edit_state` / `edit_revision` snapshot helpers to `HostCredentialsSection`. Wire pinned footer
     `Discard` / `Save` for `Checkouts` and `Credentials` via `DialogFrame::footer_lead` and `separate_close()` (using
     `footer_lead` cleanly alongside `answers` and `note`), with per-page element IDs, shown-page-only `ActionFrame`
     presentation, and draft-version / `ActionFrame<HostCredentialsView, bool>` binding (mirroring `R-2JC9M` and
     `R-G9KB0`) so a pointer press held across a page switch cannot hit the next page's button.
   - Enable `CheckoutField::with_pinned_save` and render **Use default** in the Checkouts card heading or row action
     when `has_override` is true (preserving `read_generation`, `R-ZHDR3`, and `R-8YPQ2`).
   - Update `dismissed()` / `ask_discard()` so unsaved **Checkouts** drafts also prompt with **Keep editing** /
     **Discard** (no **Save** on the prompt) alongside **Credentials**, naming whichever section(s) are unsaved
     (**Checkouts**, **Credentials**, or both, per `R-CYFE7` / `R-DBKX9`), and an in-flight **Checkouts** save holds
     close just like **Credentials**.
   - Keep `CheckoutField` and `HostCredentialsSection` eagerly created at open. Cancel an idle open `Destination` or
     `Alias` editor when switching away from **Connection** (do not allow `Escape` on another page to silently cancel a
     hidden field).
   - Add `editing::dot` (with accessible indication) to the **Checkouts** and **Credentials** sidebar buttons when they
     have unsaved or saving changes.
   - Update the module doc comment in `crates/gui/farhelm-gui/src/hosts/settings.rs` so it reflects the split-pane
     layout.
   - Apply the spec edits listed in `## Spec compliance` (`CONTRACT/hosts-connection.md`,
     `CONTRACT/environments-credentials.md`, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`, and record the 2026-12-18
     confirmation for `R-FDMZZ` / `R-WTKZZ` in `spec-lore/HISTORY.md` and `R-VJ0D4` in its module history).
   - Update `crates/gui/farhelm-gui/src/hosts/settings/tests.rs` (41 existing tests) and add tests covering page
     switching, eager persistence across switches, pinned footer `Discard`/`Save`, per-page held-press guard, **Use
     default** placement, Checkouts close-discard prompt, sidebar unsaved dots, and cancelling an idle open `Connection`
     field on switch.
   - Add the changelog fragment (`kind: changed`) under `releasing/changelog.d/` per `AGENTS.md`, "Changelog fragments".

3. **`plan/redesign-host-settings-dialog/03-host-settings-goldens-and-todo`**
   - Update `crates/gui/farhelm-gui/src/goldens/hosts.rs` and regenerate the host-settings golden PNGs (ensuring
     `crates/gui/farhelm-gui/tests/goldens.txt` stays consistent).
   - Optionally add a brief factual pointer note in `website/docs-notes.d/` noting `manage-hosts.mdx` and
     `start-a-session.mdx` still show the previous single-column host settings layout.
   - Remove the source `TODO.md` entry (`Redesign the host settings dialog.`).

## Scope reassessment

Before implementing a substantial departure from the outline, use a fresh-context review at the executing agent's own
model and effort with the charter below. Supply the request, decisions, outline, current diff, and proposed departure:
what changed, why it is necessary, and which simpler alternative was ruled out. A close reuse-versus-duplication call
that planning did not foresee is a routine fork when every option stays within the agreed scope: decide it after the
reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its
necessity before another repair round.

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

## The checkout

This goal runs inside a checkout of `scode/farhelm` — the nearest Git worktree or jj workspace containing the executing
session's working directory (never an enclosing checkout). Before writing anything (including the working log), confirm
that the nearest checkout has a remote pointing at `scode/farhelm` (comparing host, owner, and name). If not, stop
immediately and tell the caller. Every repository path in this goal file is relative to the root of the checkout the
executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log directory using
`cargo xtask records path plan/redesign-host-settings-dialog` (per `plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill with that directory's `log.md`. If `log.md` already exists, read it
in full and cross-check it against GitHub PRs and jj state before resuming rather than starting over; if it does not
exist, this is a fresh start.

## Execution mode

**Explicit no-workhorse mode.** Do not send any unit of the executing agent's own decomposition to a weaker model or
lower effort than the executing session's own. Do not invoke, load, or follow `scode-galaxy-brain` or
`scode-model-routing` at any point (if either is already active, stop it as the user's express instruction). Same-model,
same-effort sub-agents are allowed when likely to finish sooner without costing quality; concurrent writers may use
separate worktrees or jj workspaces, with the executing agent owning the `jjstack` stack and every PR.

The mandatory sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of
Blocked questions and reports, the spec-compliance review, and the final holistic user-facing text review) are exempt
from any delegation restriction and run as specified there. The per-PR review gate keeps the exact model and effort
demanded under `## Review gate`.

## PR discipline

- Follow `jjstack` and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, and 9): build a linear stack of
  draft PRs on `main@origin` (or the plan's own open PRs when resuming), never another plan's PRs. Do not rebase onto
  `main@origin` mid-stack or before delivery; the landing monitor owns the serialized careful rebase at landing.
- Keep all PRs as drafts; never mark a PR ready and never merge. Restructure an existing PR rather than stacking a
  correction on top.
- Never edit anything under `plans/`.
- Follow `AGENTS.md` for Conventional Commits, changelog fragments, code rules, test authoring
  (`.agents/test-authoring.md` and `scripts/check-test-sleeps.py`), and validation (`.agents/test-evidence.md` and
  `.agents/validation.md`).

## Review gate

Before finishing any PR in this stack, run a fresh-context review of its changes as an **explicit demand** for:

- **Model:** `gpt-6.3-astra`
- **Effort:** `medium`
- **Launch:** native sub-agent if available in the executing harness, otherwise via `scode-harness-shellout` (do not
  hard-code a CLI command here).

Supply the reviewer with only: the repo root of the executing checkout, the commit range or bookmark to review, the path
to the scratch findings file, and the full charter below (plus `.agents/test-authoring.md` verbatim when the PR changes
tests or fixtures):

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all findings before moving on (and finish the ordinary code-review gate before launching the step-8
spec-compliance review on qualifying PRs).

## Resource watchdog

Follow `scode-build-goal`, "Resource watchdog", resolving the `scripts/watchdog` path inside the `scode-build-goal`
skill directory with `realpath`. Place the status file at `farhelm-plan-redesign-host-settings-dialog-watchdog.json` in
the parent directory of the executing checkout — **never** inside the `plan/redesign-host-settings-dialog` record
directory. Watch the executing checkout root, the user's home directory, `/tmp`, the status file's parent directory, and
the executing session's scratch directory at the 60-second default interval.

## Decision logging

Log major design decisions in the working log as they happen with a scannable `DECISION` label and the alternatives
considered.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — not even an optional question, a harness
question-tool prompt, or a menu of next steps (`plans/AGENTS.md`, "Unattended means no questions"). Resolve routine
implementation forks within the agreed scope and log them as `DECISION`. If a decision requires the maintainer (a
material scope change, an unlisted maintainer-gated rule change, or an irreconcilable conflict), block per
`plans/.agents/executing.md`, "Executing one plan" (step 10), writing a cold-read-verified Blocked question. Put things
the maintainer should know and optional follow-ups into the final report as statements.

## Done criterion

Every PR in the stack exists as a draft on GitHub, has passed its `gpt-6.3-astra` `medium` review gate (and required
spec-compliance / user-facing text reviews per `plans/.agents/executing.md` steps 8 and 11), passes applicable
validation, and satisfies the latest `## Decisions` entry, if any. Delivering the report is the executor's closing step,
not part of this goal.

## Spec compliance

Execution-time spec-compliance reviews run per `plans/.agents/executing.md`, "Executing one plan" (steps 8 and 11), and
follow-up passes follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed below that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified
local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-G8CKR` (`CONTRACT/hosts-connection.md`): Keep every required host setting (destination on SSH, alias, icon/color,
  checkout folder, 5 permissions, and Credentials after Permissions on ordinary SSH hosts only).
- `R-MQYRV` (`CONTRACT/hosts-connection.md`): Keep Checkouts between Appearance and Permissions on every host kind,
  explicitly saved, with **Use default** and shape-only validation.
- `R-G6A1Q` (`crates/gui/farhelm-gui/src/hosts/INTERNALS.md`): Offer Appearance on every recognized `HostKind`
  (`supports_appearance`), omitted on `HostKind::Unrecognized`, between Connection and Checkouts.
- `R-KAS2T` (`CONTRACT/hosts-connection.md`): Keep **Tailscale host** under `Host settings -> Connection`.
- `R-2W26P` (`CONTRACT/hosts-connection.md`), `R-Z5FGQ`, `R-G3W5K`, `R-W7RS3`
  (`crates/gui/farhelm-gui/src/hosts/INTERNALS.md`): Keep 16 icons and 8 swatches as pressed buttons (not radios),
  saving icon and color together immediately under `OpKey::host`, with the session-list preview.
- `R-PY5XD`, `R-2RRB3`, `R-D7QG0`, `R-XBDN6` (`crates/gui/farhelm-gui/src/hosts/CONTRACT.md`): Draw the header host mark
  via `host_mark`; apply the host tint only to the mark.
- `R-4WE27`, `R-532BN` (`CONTRACT/agent-cli-approvals.md`), `R-DF4WV` (`CONTRACT/hosts-connection.md`), `R-X8BGV`
  (`CONTRACT/open-url-and-tunnels.md`): Keep **Manage sessions on this host without asking** strictly between YOLO and
  `farhelm` commands, with each of the 5 switches independent.
- `R-4GJDX`, `R-R7KJH` (`CONTRACT/environments-credentials.md`), `R-C5M7F`
  (`crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md`): Offer Credentials only on ordinary SSH hosts
  (`HostKind::offers_credentials`), keeping catalog reads independent of whether `Settings -> Credentials` is mounted
  and preserving endpoint drafts across mode switches.
- `R-G409B` (`crates/gui/farhelm-gui/src/hosts/INTERNALS.md`), `R-9XYC5`
  (`crates/gui/farhelm-gui/src/hosts/CONTRACT.md`): Keep untouched-alias save as a no-op close and keep destination save
  refusing while a launch is in flight.
- `R-CNYS2`, `R-GG4C8`, `R-8AK1X` (`CONTRACT/checkouts.md`), `R-XVKZ7` (`crates/farhelm-helm/src/launches/CONTRACT.md`),
  `R-C4076` (`CONTRACT/settings-and-preferences.md`), `R-ZHDR3`, `R-8YPQ2`
  (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`): Keep `CheckoutField::folder` showing only the root override,
  sending the raw base with Save and Use default, and dropping edits with reason visible on refusal.
- `R-4QMTF` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-4XB1H`
  (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`), `R-W4PPP` (`CONTRACT/keyboard-focus.md`), `R-A9CWW`
  (`crates/gui/farhelm-gui/INTERNALS.md`): Wrap each independently scrolling pane in
  `focus::scroll_region(scroll_from_controls(..., &scroll), &scroll)` and set `min_w_0`/`min_h_0` on shrinking flex
  children.
- `R-GN61V` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-A373P` (`CONTRACT/desktop-chrome-and-ui.md`): Keep
  the frame capped to the window and let `DialogFrame` scroll the whole card if too short.
- `R-07RYQ` (`CONTRACT/security.md`), `R-TRNS6` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Keep dialog title
  and visible host display name/build escaped via `HostSentence` / `host_text`.
- `R-NJES0` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-4J7VJ`, `R-01W00`, `R-DQXPF`
  (`CONTRACT/desktop-chrome-and-ui.md`), `R-R6TZG` (`CONTRACT/keyboard-focus.md`): Give every `Tier::Nav` button label,
  hover help, `Role::Button`, `.pressed(selected)`, and accessible indication of any unsaved dot; preserve
  `Role::Status` and `Role::Alert` nodes.
- `R-ZXHK1` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Use theme tokens only and update the 6 host-settings
  golden PNGs.
- `R-KB711`, `R-DBKX9`, `R-X7RG1`, `R-PCB77`, `R-9VHNH` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), `R-K8WN2`,
  `R-JM7S7`, `R-DK175`, `R-2805S` (`CONTRACT/keyboard-focus.md`), `R-G9KB0`: Route both close controls through
  `Dialog::on_dismiss`, keep focus on empty-space clicks, keep dialog centered with no `main_action`, return focus on
  close, close when the host leaves the registry.
- `R-0GZCQ` (`CONTRACT/global.md`), `R-7P3DR`, `R-67WK1`, `R-68T9A` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`):
  Keep saving buttons busy (not disabled), no optimistic updates, and per-control refusal lines.
- `R-48XTJ` (`INTERNALS.md`): Use only exhaustive `HostKind` dispatch in `hosts/offers.rs`.
- `R-8EQFY` & `R-NPQ44` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): Use ordinary tooltips on sidebar nav buttons
  (or pair both `R-8EQFY` and `R-NPQ44` and register an in-tree help edge if using `.beside_list(...)`).

### Must change

1. **`R-FDMZZ` (`CONTRACT/hosts-connection.md`)** — _Follows directly from settled behavior_ (PR 2; record 2026-12-18
   confirmation in `spec-lore/HISTORY.md`).
   - **Current:** Summary:
     `In the host settings dialog the header and footer stay visible while only the settings between them scroll.`
     Detail:
     `The header and footer include the close controls and the note that the checkout folder, and on an ordinary SSH host its credentials, need an explicit Save while other changes save as they are made.`
   - **Planned:** Summary:
     `In the host settings dialog the header, footer, section sidebar and selected section's heading stay fixed at a height capped by the window while the selected section's body (and an overflowing sidebar) scrolls, or the whole card scrolls when the window is too short.`
     Detail: preserve the close controls, the explicit-Save note (and `footer_lead` / pinned `Discard` + `Save` answers
     for Checkouts and Credentials), and state that sections are chosen from the left sidebar (one page shown at a
     time), the sidebar scrolls independently if it overflows, and a window too short for the frame scrolls the whole
     card (`R-GN61V`).
2. **New rule (`CONTRACT/hosts-connection.md`, no ID minted here)** — _Follows directly from settled behavior_ (PR 2).
   - **Current:** No current rule.
   - **Planned:** Summary:
     `Switching sections in host settings keeps unsaved drafts, pending saves and outcome lines alive across switches (except an idle open Connection editor, which cancels on switch), and keeps the footer visible.`
     Detail: section buttons follow platform Tab rules; pending saves continue running and retain their refusal or
     outcome lines when returning; switching away from Connection while an idle Destination or Alias editor is open
     cancels that editor so Escape on another page never cancels a hidden field (and an in-flight save whose attempt
     fails does not leave a hidden editor swallowing Escape on another page).
3. **`R-VJ0D4` (`crates/gui/farhelm-gui/src/hosts/INTERNALS.md`)** — _Confirmed with maintainer_ (pinned footer
   `Discard`/`Save` and unsaved dots; PR 2).
   - **Current:** Documents inline `Save credentials`, notes the checkout folder draft is dropped silently on close
     (known gap against `R-DBKX9`), and does not specify child-entity lifetime across section switches or a cross-page
     footer press guard.
   - **Planned:** Summary:
     `Beyond R-WTKZZ, HostSettingsDialog keeps CheckoutField and HostCredentialsSection alive across section switches, puts Checkouts and Credentials Discard/Save in the pinned footer with per-page IDs and ActionFrame binding, marks both with sidebar unsaved dots, holds close while saving, prompts naming whichever section(s) are unsaved, and preserves Credentials' expected_identity, OpKey::host serialization, untouched-choice push updates, and separate delivery reporting.`
     Detail: rename `Save credentials` -> `Save`; specify shown-page-only `ActionFrame` presentation and preserving
     Credentials' `ActionFrame<HostCredentialsView, bool>` (not just an edit counter), `Discard` invariants (discarding
     only the active page's in-memory draft), and `Use default` `read_generation` (`R-ZHDR3`); state `ask_discard()`
     names **Checkouts**, **Credentials**, or both (`Keep editing` / `Discard`, no `Save` on the prompt, per `R-CYFE7` /
     `R-DBKX9`); remove the checkout-folder silent-drop known gap (keeping only the
     close-control-passes-open-Connection-field note).
4. **`R-WTKZZ` (`CONTRACT/environments-credentials.md`)** — _Confirmed with maintainer_ (mechanical wording alignment
   matching the pinned footer `Save` button; PR 2; record 2026-12-18 confirmation in `spec-lore/HISTORY.md`).
   - **Current:**
     `Save credentials sends the whole selection; how the dialog treats a save that is out, or unsaved choices, is R-0GZCQ's and R-DBKX9's.`
   - **Planned:** Align `Save credentials` -> `Save` without altering any security boundary, delivery guarantee, or
     whole-selection semantics.

### Concern answers

- `R-3BX7G` (supervisor wire): No — GUI-only change.
- `R-6D400` (terminal/agent host wire): No.
- `R-RDJKN` (release site/web): No.
- `R-ZM4W8` (persisted state): No — no schema, file format, or default changes (selected tab is ephemeral per dialog
  opening).
- `R-QMPWJ` (running sessions): No.
- `R-C5698` (installer/updater layout): No.
- Older/newer wire/persisted format or snapshot fixtures: No (golden PNGs are visual test fixtures updated in PR 3).
- Restart survival: No.
- Installer/updater/Mac bundle/release site: No.
- CLI surface / agent terminal: No.
- Outbound connection, credential flow, trust decision, or destructive action: No — credential routes, delivery,
  `expected_identity`, and permission toggles keep identical semantics (opened `CONTRACT/environments-credentials.md`
  and `CONTRACT/hosts-connection.md`). Pinned footer `Discard` discards only an unsaved in-memory form draft, guarded
  against held presses across page switches (`R-2JC9M`).
- Per-harness or per-provider branch outside `AGENTS.md` maps: No.

## Release note

No release note needed.

## Decisions

### 2026-12-18: follow-up after review

Maintainer's decision on 2026-12-18 (from landed-plan review):

> The options aren't listed on this page for some reason, but let's go ahead and fix it. The executor should block the
> plan if it turns out that there is significantly more complexity than the plan is calling for. Do not put an arbitrary
> line number limit.

Restatement and scope for this follow-up round (incorporating the GPT 6.3 Astra medium and Gemini 4 Neon high complexity
consults):

- Implement the one-question close/Escape fix: protect a changed `Destination` or `Alias` field whenever the Host
  settings dialog would close through the header close button, footer **Close**, or `Escape` from another section. Keep
  existing behavior for `Escape` on `Connection` (cancels the inline field only), inline **Cancel**, and leaving
  `Connection` (cancels an idle field; leaves an in-flight save alone). Preserve the existing save-first ordering
  (`Dismissal::Stay` while any inline, checkout-folder, or credential save is in flight).
- Replace the growing static match with a single parameterized/generated-list wording template that names every affected
  section from `Connection`, `Checkouts`, and `Credentials` (7 non-empty combinations, 4 new), updating existing
  exact-title tests as needed. Keep the wording strictly about dropping **local drafts**: do not promise "keeps this
  host's current …" for `Connection`, because a 504 timeout while the host lock is held leaves the edit pending in the
  helm where it can still apply after clicking **Discard**. State that discarding closes Host settings, drops local
  drafts, and does not cancel a save already sent.
- Define `Connection` dirty strictly as `is_touched() && raw != stored` on the single input currently selected by
  `editing` (when the host view is present) — never bare `editing.is_some()` — so untouched opens, reverted edits,
  retained hidden inputs, and the sub-frame `Outcome::Done` defer window (where `saving`/`touched` clear synchronously
  before `editing` clears in `cx.defer`) do not trigger phantom prompts.
- Freeze the dirty section set as the prompt payload so **Discard** declines to close (leaving the dialog open for a
  fresh close) if a protected save has started or a newly dirty section is not covered by the prompt. Do not silently
  widen consent across background store pushes.
- Keep sidebar unsaved dots limited to `Checkouts` and `Credentials` (preserving the 2026-12-18 two-dot decision in
  `R-VJ0D4`) and keep **Keep editing** on the current page (preserving `R-DK175` focus return) rather than importing
  `Settings`'s close coordinator or adding a second close state machine. Leave helm and wire protocol unchanged.
- Update `R-VJ0D4` (summary, detail, enforcing tests, and spec history) to remove both closed gaps, update the
  unreleased changelog fragment (`releasing/changelog.d/host-settings-sidebar.md`), and run the mandatory user-facing
  text review on the new copy. Cover all 8 dirty-section combinations, the `Outcome::Done` defer window, a 504 timeout +
  push under the open prompt, and probe the reverse-order pre-redraw `Save` click race (using the existing pre-redraw
  test helper technique). No GUI golden churn is expected.
- **Complexity block gate (no arbitrary line-number limit):** Expected scope is roughly 4–5 files, one derived dirty
  bit, zero new persistent states, one reusable wording pattern, 7–10 new or revised tests, and one substantive spec
  edit (`R-VJ0D4`). Block the plan if the implementation turns out to require significantly more complexity than this
  (for example, changing `Settings`'s close coordinator, introducing a second close state machine, helm/protocol
  changes, or broad `R-48RSY`/focus rewrites). Do not block on any arbitrary line-count threshold.
