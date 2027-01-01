# Plan: Retry guidance for undelivered host credentials (`host-credential-retry-guidance`)

## Goal

When a connected host carries an amber **Credentials not delivered** warning (`HostView::credential_warning`), users
currently see the warning in the main window's **Hosts** panel without retry instructions, see no standing warning in
**Host settings → Credentials** (where **Save** stays disabled on unchanged choices, and where a failed save shows the
reason with no next step), and see only generic reconnect copy on **Retry** in the host's menu.

Deliver the following changes:

1. **Main window Hosts panel (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`):** When a host is connected
   (`HostStateView::Connected { .. }`) and carries `HostView::credential_warning`, tell the user to choose **Retry**
   from this host's menu to reconnect and retry credential delivery. Emit this connected-only guidance directly with the
   `Credentials not delivered` block in `detail_lines` — never via `remedy(...)`, which is shared with
   `session_pane/unavailable.rs` and already holds the `Too new` version-comparison and update-helm remedy on connected
   hosts (`R-15A3P`). Gate the advice strictly on `HostStateView::Connected { .. }` so it never appears on disconnected,
   retired, suspended, stopped, deleting, or failed-deletion hosts where **Retry** retries deletion instead (`R-G9KB0`,
   `R-9JJ4R`, `R-HH78C`).
2. **Host settings → Credentials (`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs`):** Read the host's live
   `HostView::credential_warning` and `HostView::state` directly from `self.listed(cx)` (`R-H800G`). Render the standing
   `Credentials not delivered: <reason>` warning in the Credentials page card body (below `host-credentials-intro`,
   outside the `"Credential save result"` footer scroll-stop in `outcome_lines`, `R-73S9R`), escaped via
   `HostSentence` + `HostText::from_host(reason)` and exposed to assistive technology with `Role::Status` and
   `aria_label(sentence.accessible_name())` (`R-07RYQ`, `R-R6TZG`). Hide the standing warning while `self.saving` or
   `self.identity_changed`, and deduplicate it against a fresh `Saved::Warning` in `outcome_lines` only while
   `!self.touched()` and the live `view.credential_warning` matches that saved warning's reason (so a newer or different
   live warning after a 20 s reply bound or multi-slot failure still shows, `R-KRECB`, `R-RACCN`, `R-T15QW`, `R-VGMBW`).
   Share one small connected-only Retry guidance helper (gated on `!self.identity_changed` and
   `matches!(view.state, HostStateView::Connected { .. })`) between the standing warning and a fresh `Saved::Warning` in
   `outcome_lines`, advising the user to choose **Retry** from this host's menu in the main window's **Hosts** panel to
   reconnect and retry delivery. Omit that connected-only advice when the host is offline or after an installation
   identity change. Do not add a separate resend button.
3. **Host menu Retry wording (`crates/gui/farhelm-gui/src/hosts/menu.rs`):** Keep failed-deletion **Retry**
   (`deletes_again == true`) wording and its `drawn_deleting` race guard completely unchanged (`R-G9KB0`). Leave
   `same_rerun_target` and `same_remove_target` untouched (`credential_warning: _` stays ignored for Re-run and Remove).
   When `!deletes_again && matches!(view.state, HostStateView::Connected { .. }) && view.credential_warning.is_some()`,
   use Retry tooltip and description wording that explains reconnecting and retrying credential delivery (keeping `help`
   at least as complete as `description` because Retry sets `.help_covers_line()`, `R-95RYK`, `R-R6TZG`), while keeping
   the concise `"Reconnect to this host now"` / `"Try the connection again"` copy otherwise. Rely on
   `HostMenu::unchanged` (`MenuItem::face()`) to close an open menu — and drop any press on the changed menu — whenever
   `credential_warning` appears or clears or connection state toggles Retry's description (`R-2805S`); reopening the
   menu shows the updated copy.
4. **Specs, tests, goldens, and bookkeeping:** Update `CONTRACT/environments-recipes.md` (`R-JP9V3`),
   `CONTRACT/environments-credentials.md` (`R-WTKZZ`), and `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` (`R-VJ0D4`)
   as specified in `## Spec compliance`, with `enforced_by` citations to the new tests. Add focused unit tests in
   `crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs`, `crates/gui/farhelm-gui/src/hosts/settings/tests.rs`, and
   `crates/gui/farhelm-gui/src/hosts/menu/tests.rs`. Inspect and refresh the GUI test golden for
   `hosts_panel_credentials_not_delivered_setup` (`crates/gui/farhelm-gui/src/goldens/hosts.rs`), which renders a
   connected sandbox with `credential_warning`, via `scripts/check-gui-goldens.py --update` and
   `scripts/gui-goldens.py publish` (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report"). Add a changelog
   fragment under `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments") and remove this plan's entry from
   `TODO.md` in the final code PR.

## Acceptance criteria

- A connected host with `HostView::credential_warning` shows the standing warning and connected-only Retry guidance in
  Hosts panel details (without displacing `R-15A3P`'s `Too new` update remedy when both apply) and in Host settings →
  Credentials (both on the standing card warning and on a fresh `Saved::Warning` from saving in that opening).
- Disconnected, retired, suspended, stopped, deleting, and failed-deletion hosts still show
  `Credentials not delivered: <reason>` in Hosts details without connected-only Retry advice, and offline or
  identity-changed hosts in Host settings → Credentials omit connected-only Retry advice (with the standing warning
  hidden during an in-flight save or after an identity change).
- A live `HostView::credential_warning` whose reason differs from an untouched fresh `Saved::Warning` (such as after a
  20 s reply bound or multi-slot failure) still surfaces on the Credentials card rather than being silently hidden.
- Host menu **Retry** keeps failed-deletion copy and guards untouched (`R-G9KB0`), clarifies reconnecting and retrying
  credential delivery when connected with `credential_warning`, keeps tooltip `help` at least as complete as
  `description` (`R-95RYK`), closes an open menu without activating an item if `credential_warning` or connection state
  changes Retry's visible description (`R-2805S`), and shows the updated wording when reopened (in both Hosts and the
  host rail, `R-KJ5VF`).
- No separate resend button, no wire protocol or helm/supervisor change, and no change to `Save` disablement or
  credential storage/delivery semantics.
- All affected `farhelm-gui` hosts tests (existing and new), `scripts/check-gui-goldens.py`, `cargo fmt --check`,
  `cargo clippy`, `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`, and
  `python3 releasing/check-changelog.py format` pass.

## Decisions already made

- **Adopted product direction (2027-01-01 landed-plan review of `credential-save-and-close-guards`, Q1 confident,
  `product-council/decisions/2026-12-31-credential-save-and-close-guards-landed-review.md`):** Show the standing
  `Credentials not delivered` warning in Host settings → Credentials, tell users in both Hosts and Host settings →
  Credentials (only while connected, so it never collides with failed-deletion Retry on sandboxes or containers) to
  choose **Retry** from the host's menu to reconnect and retry delivery, and clarify **Retry**'s menu wording without
  adding a separate resend button.
- **No backend or wire changes:** Keep credential storage, delivery, and reconnect mechanics untouched.
- **Review gate (settled on planning questions page):** Option 1 — a single fresh-context agent on `opus` at `high`
  effort with the general review charter below.
- **Release note (settled on planning questions page):** `No release note needed.` (no highlight; normal PR changelog
  fragment still goes in `releasing/changelog.d/` for the folded full list).
- **Effort link:** Linked to `efforts/user-experience-tweaks.md`. Leave the effort brief (`Status:`, direction, existing
  decisions, `## Review of host-credential-retry-guidance`, and any new TODOs) to plan review; reassess the effort in
  the delivery report.

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer request and decisions (verbatim from 2027-01-01 review in `efforts/user-experience-tweaks.md`):** "Show
  the standing `Credentials not delivered` warning in Host settings → Credentials, tell users in both Hosts and Host
  settings → Credentials (only while connected) to choose Retry from the host's menu to reconnect and retry delivery,
  and clarify Retry's menu wording without adding a separate resend button." Review gate: Opus high single fresh-context
  agent. Release note: `No release note needed.`
- **Binding repository constraints:** `CONTRACT/environments-recipes.md` (`R-JP9V3`),
  `CONTRACT/environments-credentials.md` (`R-WTKZZ`, `R-CZ971`), `CONTRACT/hosts-ui.md` (`R-15A3P`, `R-X5SGW`),
  `CONTRACT/helm-connection.md` (`R-G9KB0`), `CONTRACT/keyboard-focus.md` (`R-2805S`, `R-R6TZG`), `CONTRACT/security.md`
  (`R-07RYQ`), `CONTRACT/global.md` (`R-KJ5VF`), `CONTRACT/environments-containers.md` (`R-HH78C`),
  `CONTRACT/environments-sandbox-sessions.md` (`R-9953G`), `crates/farhelm-proto/src/gui_api/CONTRACT.md` (`R-KRECB`),
  `crates/farhelm-helm/src/credentials/CONTRACT.md` (`R-B3HPR`, `R-RACCN`, `R-T15QW`, `R-VGMBW`),
  `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-9JJ4R`, `R-H9ZJQ`),
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-7KPFS`, `R-BHA03`, `R-95RYK`, `R-73S9R`),
  `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-H800G`), `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`
  (`R-VJ0D4`), `INTERNALS.md` (`R-48XTJ`), `AGENTS.md` ("Code rules", "Conventional Commits", "Changelog fragments",
  "Tests and validation"), `website/AGENTS.md` ("Regular changes do not edit docs pages").
- **Planner-proposed implementation choices:**
  - Deliver as a single bite-sized PR (`plan/host-credential-retry-guidance/01-retry-guidance`) because all code changes
    live in three closely related files under `crates/gui/farhelm-gui/src/hosts/` plus their tests, goldens, and spec
    updates.
  - Specialize non-deletion Retry copy only when connected with `credential_warning`, leaving disconnected and healthy
    hosts with the concise reconnect wording.
  - Reuse `HostSentence` + `HostText::from_host`, `HostCredentialsSection::listed(cx)`, and `HostMenu::unchanged`
    instead of adding parallel state or custom menu refresh logic.
  - Extract one small private helper for the connected-only Retry advice in `hosts/settings/credentials.rs` so both the
    standing warning card block and `Saved::Warning` stay consistent.

### Outline

1. **PR 1 (`plan/host-credential-retry-guidance/01-retry-guidance`):**
   - `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`: In `detail_lines`, where `host.credential_warning` is
     rendered, attach connected-only Retry guidance when `matches!(host.state, HostStateView::Connected { .. })` (either
     appended to the warning line or as a dedicated `Kind::Remedy` line right after it — verify `phase/tests.rs` and
     `goldens/hosts.rs` line assertions cleanly). Leave `remedy(...)` untouched so
     `Connected { newer_version: true, .. }` keeps its `R-15A3P` remedy alongside credential Retry advice.
   - `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs`: Read live `HostView::credential_warning` and
     `HostView::state` from `self.listed(cx)`. Render the standing warning in the Credentials card body below
     `host-credentials-intro` using `HostSentence` + `HostText::from_host` with `Role::Status` and
     `aria_label(sentence.accessible_name())`. Suppress it when `self.saving`, `self.identity_changed`, or when
     `!self.touched()` and `self.saved` is `Some(Saved::Warning(saved_reason))` matching the live warning reason. Add
     the shared connected-only Retry guidance helper
     (`!self.identity_changed && matches!(view.state, HostStateView::Connected { .. })`) to both the standing warning
     and `Saved::Warning` in `outcome_lines`.
   - `crates/gui/farhelm-gui/src/hosts/menu.rs`: Add an `else if` branch in `HostMenu::render` for
     `!deletes_again && matches!(view.state, HostStateView::Connected { .. }) && view.credential_warning.is_some()`
     setting Retry's `(help, description)` to explain reconnecting and retrying credential delivery (keeping `help` at
     least as complete as `description` for `.help_covers_line()`). Leave `deletes_again == true`, `same_rerun_target`,
     `same_remove_target`, and `HostMenu::unchanged` (`R-2805S`) untouched.
   - Update `CONTRACT/environments-recipes.md` (`R-JP9V3`), `CONTRACT/environments-credentials.md` (`R-WTKZZ`), and
     `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` (`R-VJ0D4`) with the planned texts and `enforced_by` test paths.
   - Add focused tests in `hosts/identity/phase/tests.rs` (connected vs.
     disconnected/retired/suspended/stopped/deleting/ failed-deletion, plus connected `Too new` with
     `credential_warning`), `hosts/settings/tests.rs` (standing warning escaped and accessible, connected vs. offline,
     suppressed during save and identity change, fresh `Saved::Warning` connected vs. offline/identity-changed, live
     warning with different reason after 20 s reply bound), and `hosts/menu/tests.rs` (connected with
     `credential_warning` description + tooltip, menu closes on live `credential_warning` or connection toggle per
     `R-2805S` and reopened menu shows updated wording, failed-deletion Retry unchanged even with `credential_warning`
     per `R-G9KB0`).
   - Run `scripts/check-gui-goldens.py`; inspect any changed screenshot (`hosts_panel_credentials_not_delivered_setup`),
     update and publish goldens if intended (`scripts/check-gui-goldens.py --update` and
     `scripts/gui-goldens.py publish`).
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
`cargo xtask records path plan/host-credential-retry-guidance` (`plans/.agents/outside-files.md`, "Files outside the
repository"), and invoke the `agent-resumeable` skill on that path. If the log already exists, read it in full and
resume from where the previous session left off — cross-checking against VCS state and open
`plan/host-credential-retry-guidance/*` PRs per `plans/.agents/executing.md` step 7 — rather than starting over. If it
does not exist, start fresh.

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
  `plan/host-credential-retry-guidance/<nn>-<short-name>`, open draft PRs only, and never mark a PR ready or merge.
- Restructure a PR in place rather than stacking a correction PR on top (including open PRs from an earlier run).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" (plus `releasing/.agents/changelog-fragments.md` and
  `releasing/EDITORIAL_GUIDANCE.md`), and "Tests and validation" (plus `.agents/test-evidence.md`,
  `.agents/test-authoring.md`, and `.agents/validation.md`).
- Never edit `plans/`. Never edit user-facing docs under `website/src/content/docs/` or `scripts/docs-shots/`
  (`website/AGENTS.md`, "Regular changes do not edit docs pages"); an optional brief factual pointer note in
  `website/docs-notes.d/` is fine if helpful for the next docs refresh.
- Remove this plan's TODO entry from `TODO.md` in the last code PR.
- **Effort handling:** This is an ordinary code plan linked to `efforts/user-experience-tweaks.md`. Leave the effort
  brief alone (`Status:`, direction, existing decisions, `## Review of host-credential-retry-guidance`, and any new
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

- **Status file:** `farhelm-plan-host-credential-retry-guidance-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files", never inside the `plan/host-credential-retry-guidance`
  record directory).
- **Watched paths and settings:** Watch the executing checkout root, `$HOME`, `/tmp`, the status file's parent
  directory, the session's scratch directory, and any extra worktree/build filesystem created during the run; 60 s
  interval; default alert thresholds.
- **Verification, delivery, acting, and lifecycle:** Verify on throwaway status files in scratch first, run under the
  harness's observer/sampler mechanism (or background fallback with `watchdog check` before launches and at natural
  boundaries), act immediately on `ALERT`/`WORSE`/`STALE`/`ERROR`, record handles in the working log, reconcile any
  prior sampler on resume, and stop owned monitors when done.

## Decision logging

Log consequential design choices in the `plan/host-credential-retry-guidance` working log with a scannable `DECISION`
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
gate and required validation checks (including GUI golden verification), and satisfies the latest `## Decisions` entry
if any. Delivering the report is the executor's closing step (`plans/.agents/executing.md` step 11), not part of the
goal.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

Run the whole-stack spec-compliance review once at step 11 (`plans/.agents/executing.md`, "Executing one plan", step
11), and follow `.agents/spec-compliance-review.md`, "Repeating a review", for any follow-up fixes. Any rule change not
listed below that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block
(step 10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or
unaffected runtime checks.

### Must honor

- `R-2805S` (`CONTRACT/keyboard-focus.md`): A host menu in Hosts or the host rail closes (and drops any press on the
  changed menu) whenever an item's visible description changes (including when `credential_warning` appears/clears or
  connection state changes Retry's description); never mutate an open menu's Retry description in place, and leave
  `same_rerun_target`/`same_remove_target` ignoring `credential_warning`.
- `R-G9KB0` (`CONTRACT/helm-connection.md`): Keep failed-deletion **Retry** (`deletes_again == true`) wording
  (`"Finish the deletion"` / `"Try deleting this host again"`) and its `drawn_deleting` race guard unchanged; never show
  connected-only credential Retry advice in non-connected or failed-deletion phases.
- `R-15A3P` (`CONTRACT/hosts-ui.md`): Preserve the `Too new` version-comparison and update-helm remedy in `remedy(...)`
  on connected hosts running a newer Farhelm build; attach connected-only credential Retry guidance directly with the
  credential-warning block in `detail_lines` rather than replacing `remedy(...)`.
- `R-KRECB` (`crates/farhelm-proto/src/gui_api/CONTRACT.md`): Keep a committed credential save's own delivery result
  (`outcome_lines`) distinct from the host's live `HostView::credential_warning`; never promise delivery or show
  connected-only Retry advice after an installation identity change freezes the form.
- `R-07RYQ` (`CONTRACT/security.md`), `R-7KPFS`, `R-BHA03`, `R-N9C6S`, `R-V21EK`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Escape and direction-isolate `HostView::credential_warning` via
  `HostSentence` + `HostText::from_host` in both Hosts details and Host settings → Credentials, including accessible
  names.
- `R-R6TZG` (`CONTRACT/keyboard-focus.md`), `R-95RYK`, `R-73S9R` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`):
  Expose the standing warning and Retry guidance to assistive technology (`aria_label` from
  `HostSentence::accessible_name()`); keep Retry's tooltip at least as complete as its visible description because
  `.help_covers_line()` is set; keep the standing warning out of the `"Credential save result"` footer scroll-stop.
- `R-B3HPR` (`crates/farhelm-helm/src/credentials/CONTRACT.md`) and `R-X5SGW` (`CONTRACT/hosts-ui.md`): Keep
  `Credentials not delivered` visible in Hosts details across all connection phases and keep blocking red phases red.
- `R-KJ5VF` (`CONTRACT/global.md`): Keep Hosts row menu and host rail avatar menu identical by sharing `hosts/menu.rs`.
- `R-H800G` (`crates/gui/farhelm-gui/src/store/CONTRACT.md`): Read live `HostView::credential_warning` and
  `HostView::state` directly from `HelmStore` without keeping a private copy.
- `R-48XTJ` (`INTERNALS.md`), `R-H9ZJQ` (`crates/farhelm-helm/src/environment/CONTRACT.md`): Gate Credentials UI via
  exhaustive `HostKind::offers_credentials()` and Retry guidance via `HostStateView::Connected { .. }`, with no
  per-provider or per-harness branches in shared code.
- `R-9JJ4R`, `R-HH78C`, `R-9953G`: Preserve sandbox/container failed-deletion Retry behavior and wording.

### Must change

1. **`R-JP9V3` (`CONTRACT/environments-recipes.md`) — follows directly from settled behavior (no maintainer confirmation
   needed)**
   - **Current summary:** A failed credential delivery leaves the connection usable, turns the host's status and mark
     amber (a blocking red phase keeps its red, R-X5SGW) with a bounded, control-escaped, secret-free reason, and
     retries only on next connection or replacement. See detail for required command diagnostics and settings parse
     locations.
   - **Planned summary:** A failed credential delivery leaves the connection usable, turns the host's status and mark
     amber (a blocking red phase keeps its red, R-X5SGW) with a bounded, control-escaped, secret-free reason, and
     retries only on next connection or replacement. While the host is connected, Hosts details and the host menu's
     **Retry** wording tell the user that choosing **Retry** reconnects and retries delivery (detail). See detail for
     required command diagnostics and settings parse locations.
   - **Current detail:** The reason shows in the host's details: non-secret preparation, check, and helper steps
     preserve bounded, control-escaped command stderr and exit status, and settings parse failures report the structural
     error kind and location without quoting file contents or secret values; steps that carry Farhelm-managed secret
     bytes never include those secret values. The next connection or credential replacement retries; there is no
     periodic retry, timer or separate retry worker. A host whose phase already waits for someone to act (a protocol
     skew, an identity or ownership refusal, a duplicate, a retired entry, a stopped environment, a failed delete) keeps
     that phase's red status and mark; the warning still shows in its details and hover words.
   - **Planned detail:** The reason shows in the host's details: non-secret preparation, check, and helper steps
     preserve bounded, control-escaped command stderr and exit status, and settings parse failures report the structural
     error kind and location without quoting file contents or secret values; steps that carry Farhelm-managed secret
     bytes never include those secret values. The next connection or credential replacement retries; there is no
     periodic retry, timer or separate retry worker. While the host is connected, Hosts details advise choosing
     **Retry** from the host's menu to reconnect and retry delivery (without displacing a connected `Too new` host's
     update remedy, R-15A3P), and the host menu's **Retry** item clarifies that it reconnects and retries credential
     delivery. Non-connected phases (disconnected, retired, suspended, stopped, deleting, or failed deletion) omit this
     connected-only guidance and keep their own **Retry** wording so it never collides with failed-deletion **Retry** on
     sandboxes or containers (R-G9KB0, R-9JJ4R). A host whose phase already waits for someone to act (a protocol skew,
     an identity or ownership refusal, a duplicate, a retired entry, a stopped environment, a failed delete) keeps that
     phase's red status and mark; the warning still shows in its details and hover words.
   - Add the new `hosts/identity/phase/tests.rs` and `hosts/menu/tests.rs` tests to `enforced_by`.

2. **`R-WTKZZ` (`CONTRACT/environments-credentials.md`) — follows directly from settled behavior (no maintainer
   confirmation needed; Category 1 wording alignment for already-approved UX behavior with no security boundary or
   guarantee change)**
   - **Current summary:** Ordinary SSH hosts (not local or recipe-backed hosts) offer a Host settings Credentials
     section (GitHub token and Claude/Codex None or API endpoint) with explicit Save, 20 s supervisor push,
     private-state-only delivery, and nonfatal warning surfacing, always in Host details (rail and attention list per
     R-B3HPR; detail). The same Codex restriction applies as in recipes (R-4GJDX).
   - **Planned summary:** Ordinary SSH hosts (not local or recipe-backed hosts) offer a Host settings Credentials
     section (GitHub token and Claude/Codex None or API endpoint) with explicit Save, 20 s supervisor push,
     private-state-only delivery, and nonfatal warning surfacing in Host details and Host settings → Credentials (with
     connected-only **Retry** guidance and no separate resend button; rail and attention list per R-B3HPR; detail). The
     same Codex restriction applies as in recipes (R-4GJDX).
   - **Current detail:** The section is offered on ordinary SSH hosts only; its place in Host settings is R-G8CKR's. Its
     GitHub token picker offers None and the named GitHub tokens; Claude Code and Codex each choose None or API
     endpoint, with a base URL and an optional named endpoint token, as a recipe's agents do (R-4GJDX, R-R7KJH). Its
     Save sends the whole selection; how the dialog treats a save that is out, or unsaved choices, is R-0GZCQ's and
     R-DBKX9's. A connected host receives the change within 20 s over the supervisor protocol; a disconnected one at its
     next connection (R-CZ971). Delivery writes private-state files only (no `~/.claude.json` onboarding seed or
     vendor-config edits). A failed delivery is a warning beside a successful save, shown in Host details, on the rail
     avatar and as **Credentials not delivered** in the attention list unless a row that outranks it takes the host
     (R-B3HPR).
   - **Planned detail:** The section is offered on ordinary SSH hosts only; its place in Host settings is R-G8CKR's. Its
     GitHub token picker offers None and the named GitHub tokens; Claude Code and Codex each choose None or API
     endpoint, with a base URL and an optional named endpoint token, as a recipe's agents do (R-4GJDX, R-R7KJH). Its
     Save sends the whole selection; how the dialog treats a save that is out, or unsaved choices, is R-0GZCQ's and
     R-DBKX9's. A connected host receives the change within 20 s over the supervisor protocol; a disconnected one at its
     next connection (R-CZ971). Delivery writes private-state files only (no `~/.claude.json` onboarding seed or
     vendor-config edits). A failed delivery is a warning beside a successful save, shown in Host details, in Host
     settings → Credentials (as a standing **Credentials not delivered** warning, escaped as host text, with no separate
     resend button), on the rail avatar and as **Credentials not delivered** in the attention list unless a row that
     outranks it takes the host (R-B3HPR). While the host is connected (and its installation identity has not changed
     while Host settings is open), both Host details (R-JP9V3) and Host settings → Credentials (standing warning and
     failed-save warning alike) advise choosing **Retry** from the host's menu in the main window's **Hosts** panel to
     reconnect and retry delivery; offline hosts and non-connected phases omit that connected-only advice.
   - Add the new `hosts/settings/tests.rs` tests to `enforced_by`.

3. **`R-VJ0D4` (`crates/gui/farhelm-gui/src/hosts/INTERNALS.md`) — follows directly from settled behavior (no maintainer
   confirmation needed)**
   - **Current summary (last sentence):** Distinguish saving from delivery or live status, and warn about shared-host
     access (R-WTKZZ, R-35CEX).
   - **Planned summary (last sentence):** Distinguish saving from delivery or live status (including the host's standing
     credential warning and connected-only Retry advice), and warn about shared-host access (R-WTKZZ, R-35CEX).
   - **Current detail (last paragraph):** A tunnel save confirms only the saved list. The helm reports live status
     separately (R-1Z8ZE). Report a committed credentials save separately from its delivery result (R-KRECB). Say sent
     only on confirmed delivery, show the reason when an attempt fails and leave pending or unconfirmed delivery
     explicit regardless of the current connection state. A successful reply with an unreadable body confirms only the
     save.
   - **Planned detail (last paragraph):** A tunnel save confirms only the saved list. The helm reports live status
     separately (R-1Z8ZE). Report a committed credentials save separately from its delivery result (R-KRECB). Say sent
     only on confirmed delivery, show the reason when an attempt fails and leave pending or unconfirmed delivery
     explicit regardless of the current connection state. A successful reply with an unreadable body confirms only the
     save. Separately from the footer's save outcome, the Credentials page shows the host's live
     `HostView::credential_warning` (escaped as host text and exposed to assistive technology, R-07RYQ, R-R6TZG) unless
     a save is in flight, the installation identity changed while settings were open, or an untouched fresh failed-save
     outcome already reports the exact same reason. While the host is connected and its identity is unchanged, both the
     standing warning and a fresh failed-save outcome advise choosing **Retry** from the host's menu in the main
     window's **Hosts** panel; offline or identity-changed states omit that advice.
   - Add the new `hosts/settings/tests.rs` tests to `enforced_by`.

### Concern answers

- **Root `INTERNALS.md` concern triggers:** `R-3BX7G` No; `R-6D400` No; `R-RDJKN` No; `R-ZM4W8` No; `R-QMPWJ` No;
  `R-C5698` No (GUI presentation and wording only).
- **Path-independent concerns:**
  - Wire/protocol/schema/stored format or snapshot fixtures: No (GUI golden
    `hosts_panel_credentials_not_delivered_setup` in `crates/gui/farhelm-gui/src/goldens/hosts.rs` intentionally changes
    pixels and is updated in the PR).
  - Restart survival or running sessions after update: No.
  - Installer/updater/Mac bundle/release site: No.
  - Agent CLI surface or terminal output: No.
  - Outbound connection, credential flow, trust decision, or destructive action: Yes (UI presentation of credential
    warnings and Retry wording only) — opened `CONTRACT/environments-credentials.md`,
    `CONTRACT/environments-recipes.md`, `CONTRACT/hosts-ui.md`, `CONTRACT/helm-connection.md`, `CONTRACT/security.md`,
    `CONTRACT/environments-sandbox-sessions.md`, and `CONTRACT/environments-containers.md`. No change to credential
    storage, delivery, redaction, trust decisions, or failed-deletion Retry consent (`R-G9KB0`, `R-9JJ4R`, `R-HH78C`).
  - Per-harness or per-provider branch outside `AGENTS.md` maps (`R-48XTJ`): No.
- **Short UI operations:** Pass. Adds no new async UI operation, resend button, or overlap; reuses existing
  modal/close-holding Host settings Save (`R-VJ0D4`, `R-DBKX9`, `R-KB711`) and existing immediate host menu Retry
  (`R-AGKEP`, `R-G9KB0`).

## Release note

No release note needed.
