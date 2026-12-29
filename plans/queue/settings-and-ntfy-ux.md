# Settings validation visibility, updates, and ntfy setup

Improve seven usability rough edges across Settings and ntfy alert setup: bring failed page Saves and unseen refusals
into view, clarify where hosts are managed versus Settings → Hosts, show update-check outcomes directly in Settings →
App, focus Name when opening New recipe in Settings, warn when blocked ntfy alerts are enabled while agents are not
asked to report, tighten ntfy setup validation and redirect wording, and replace raw or double-escaped Send test
refusals with actionable advice.

## Project identity

This goal runs inside the nearest Git worktree or Jujutsu workspace containing your working directory (a `.git` file
counts as well as a `.git` directory; never walk past the nearest checkout to an enclosing one). Before doing anything
else — including starting the resume protocol or writing any log — verify that the checkout has a remote pointing to
GitHub repository `scode/farhelm` (comparing host, owner, and repository name; SSH and HTTPS URLs match, with or without
`.git`). If it does not, stop immediately, write nothing (not even a log), and report that the goal must be started from
a checkout of `scode/farhelm`.

Every project path below is relative to the root of the checkout the executing session runs in.

## Goal and acceptance criteria

Address the remaining work for seven findings under `efforts/user-experience-tweaks/`:

1. **Failed Settings page Saves and red-marked sections reveal their error (`refused-settings-save-shows-no-reason.md`,
   partial — checkout draft loss and moved-on focus protection are already fixed on `main`):**
   - When an ordinary page Save (the footer **Save** button on Notifications, Checkouts, Terminal, Voice, or Tensorlake)
     is refused and the user has **not** moved on since pressing Save, scroll the refused form's error into view without
     moving focus, reusing `scroll_to_close_refusal` in `crates/gui/farhelm-gui/src/settings/editing.rs`. For example,
     enabling ntfy alerts with no topic and pressing Save scrolls Notifications to the refusal at the bottom of the
     card.
   - When the user has moved on after pressing Save, continue to preserve their page, search, focus, and text
     (`R-6EQWQ`).
   - When the user clicks a Settings sidebar section marked with an unseen refusal (`!`), schedule
     `scroll_to_close_refusal` from the sidebar click handler in `crates/gui/farhelm-gui/src/settings/frame.rs` (after
     `dialog.show(...)`), never inside `SettingsDialog::show` itself so `open_search_target` (`R-2KR14`),
     `show_delivery_reports`, `reveal_key_conflict`, and other callers of `show` stay completely unaffected. Share one
     unseen-refusal lookup helper (`unseen_refusal_for`) with `has_unseen_refusal` so the filter is not duplicated.
   - Remove `efforts/user-experience-tweaks/refused-settings-save-shows-no-reason.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count) in the PR that resolves this.

2. **Settings → Hosts and in-Settings messages clearly distinguish the Hosts panel
   (`settings-hosts-page-misdirects.md`):**
   - Add a short `card::help` guidance note at the top of Settings → **Hosts**
     (`crates/gui/farhelm-gui/src/settings.rs`) explaining that individual hosts are added, edited, updated, taken over,
     and removed in the **Hosts** panel in the main window (close Settings and choose **Hosts** in the sidebar).
   - Update these in-Settings messages that currently say "in Hosts" or "open Hosts" to name **the Hosts panel**
     explicitly so they cannot be mistaken for the Hosts page in Settings' own sidebar:
     - `crates/gui/farhelm-gui/src/settings/recipes/editor/users.rs` (`GUIDANCE`, `InUse::reason`, `InUse::sentence`,
       and `warning`).
     - `crates/gui/farhelm-gui/src/settings/transfer.rs` (`IMPORT_HELP`, `imported_line`, `KEEPS`, and the local-host
       connection blocker line).
     - `crates/farhelm-helm/src/config_routes.rs` (`describe` for `ConfigImportBlocker::LocalHostUnidentified`, which
       answers a blocked import shown in Settings → Export & import under `R-D49ES`).
   - Leave `crates/gui/farhelm-gui/src/settings/tensorlake.rs` ("under Hosts") untouched — it refers to Settings →
     Hosts.
   - Leave the two container-probe identity-refusal strings in `crates/farhelm-helm/src/environment/podman_probe.rs`
     (`ordinary_identity_refusal`: `"from Hosts"` and `"in Hosts"`, also shown in Settings → Containers) out of this
     plan's scope so the helm environment module stays untouched, and note them as a follow-up in the delivery report.
   - Remove `efforts/user-experience-tweaks/settings-hosts-page-misdirects.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves this.

3. **Settings → App displays update-check outcomes inline (`settings-update-check-shows-no-result.md`):**
   - Carry standalone warning text on `Readout` (`pub warning: Option<String>` in
     `crates/gui/farhelm-gui/src/update_readout.rs`, populated in `crates/farhelm-desktop/src/updater.rs` from the same
     withdrawal, interrupted-install/uninstall, verification, and upgrade-floor advice without splicing sidebar-only
     hover sentences like `"Click to restart and update, or see what's new."` or
     `"this highlights so you can restart"`).
   - Under the **Version** row in `crates/gui/farhelm-gui/src/settings/app.rs`, render at most one outcome/warning line
     directly from `updates::readout(cx)` (no separate expiry timer, no dismissal suppression, and no second Restart
     button inside Settings):
     - While `Activity::Checking` or `Activity::Installing(_)`, keep the button showing `Checking…` / `Installing…` and
       disabled (`R-2NWB4`).
     - Compute the Settings outcome sentence (when not `Checking` / `Installing`):
       - `Activity::Failed(reason)` with `readout.update_ready`: show the failure reason and note that an update is
         installed and waiting for a restart (close Settings and use the update badge in the sidebar, or quit and reopen
         Farhelm).
       - `Activity::Failed(reason)` without `readout.update_ready`: show `"The update check failed: <reason>."`.
       - `readout.update_ready` (for any non-failed activity, including `Idle`, `UpToDate`, and `RestartFailed`): state
         that an update is installed and waiting for a restart (close Settings and use the update badge in the sidebar,
         or quit and reopen Farhelm).
       - `Activity::UpToDate(latest)` (when not `update_ready`): state the last check's result — e.g.
         `"Up to date at the last check (Farhelm <latest>)."` — so a check kept across days with automatic updates off
         does not read as a fresh live answer.
       - `Activity::RestartFailed` (when not `update_ready`) and `Activity::Idle` (when not `update_ready`): no outcome
         sentence (`Activity::RestartFailed` stays in the sidebar hover only, preserving `R-ZD7S5`).
     - When `readout.warning` is `Some(warning)` (withdrawal, interrupted install/uninstall, or reinstall needed), show
       the warning text, combining it with the outcome sentence when one is also present — outcome sentence first, so a
       warning's reinstall command always ends the line (so `Activity::Failed(reason)` still surfaces its concrete
       reason alongside a warning under `R-0GZCQ`, without repeating the reason or leaking sidebar-only click/highlight
       prose).
     - Escape untrusted/dynamic text once via `HostText` / `escaped_or_placeholder` (`R-07RYQ`), checking whether
       advisory reasons are already escaped in `updater.rs` so escapes are never doubled.
     - When there is neither a warning nor an outcome sentence, show no extra line.
   - Update `CHECK_HELP` in `crates/gui/farhelm-gui/src/settings/app.rs` so it no longer tells the user the result only
     appears in the sidebar.
   - Give the outcome line appropriate assistive role (`Role::Status`, or `Role::Alert` for failures/warnings) and
     accessible text (`R-R6TZG`), without introducing a duplicate live-region announcement alongside the sidebar's
     existing live region (`R-CN3TN`).
   - Remove `efforts/user-experience-tweaks/settings-update-check-shows-no-result.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves this.

4. **New recipe in Settings focuses the Name field (`added-form-rows-start-unfocused.md`, partial — Add tunnel focus in
   both Host settings and the recipe editor is already fixed on `main`):**
   - In `crates/gui/farhelm-gui/src/settings/recipes/editor.rs`, simplify `Editor::start` to focus **Back** for a saved
     recipe (`self.saved.is_some()`, whose name is read-only) and **Name** (`self.name.state.focus_handle(cx)`)
     otherwise (covering both Settings → New recipe and Add host, matching `settings/credentials/editor.rs`).
   - Keep `R-VZESP` true: pass a cloned `ScrollHandle` (`self.page_scroll.clone()`) into `Recipes::new`, and in
     `Recipes::open_editor` (`crates/gui/farhelm-gui/src/settings/recipes.rs`) reset `page_scroll` to the top
     (`gpui::Point::default()`) before focusing the target so **Back** and the editor title remain wholly visible at the
     top when opened from a scrolled recipe list.
   - Remove `efforts/user-experience-tweaks/added-form-rows-start-unfocused.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves this.

5. **Warn when Agent is blocked alerts are enabled without asking agents to report
   (`blocked-alert-switch-asks-no-agent.md`):**
   - Preserve switch independence (`R-8X42V`, `R-T62T2`): never silently toggle **Ask agents to notify when blocked**
     when the user toggles **Agent is blocked**.
   - Keep one warning rather than duplicating it on the same card: add a new arm and constant in
     `NtfyAlerts::saved_state()` (`crates/gui/farhelm-gui/src/settings/ntfy.rs`, beside `OFF_LINE` and
     `EVENTS_OFF_LINE`) when saved `stored.enabled && stored.notify_blocked && !stored.asks_agents_when_blocked()`
     (after the unsaved-edits, master-off, and both-event-switches-off checks).
   - Word the line to honor `R-WZ1M0`, `R-0QJFB`, and `R-ZWYMS`: state that **Ask agents to notify when blocked** is off
     so Farhelm will not ask sessions started or restarted after saving to report being blocked, and do not claim that
     no blocked alerts can arrive (earlier sessions and agents the user instructs manually still can).
   - Remove `efforts/user-experience-tweaks/blocked-alert-switch-asks-no-agent.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves this.

6. **Handle common ntfy setup slips cleanly (`ntfy-setup-refusals-miss-the-slip.md`):**
   - Trim leading and trailing whitespace from `save.server_url` and `save.topic` in `Config::saved`
     (`crates/farhelm-helm/src/ntfy.rs`) before length checks and parsing so stray copied spaces on either field are
     accepted and normalized explicitly. Do not add a separate trimmed comparison to Settings' edited dots: `answered`
     refills the form from the helm's saved response after Save, and keeping edited dots aligned with
     `has_unsaved_edits` keeps `UNSAVED_LINE` and the close question consistent.
   - Use two clear **fixed** server-URL refusal messages (`&'static str`, never echoing input, honoring `R-8FS5D`):
     - Parse failure, non-`http`/`https` scheme, or missing host (covering `ntfy.example.com`, `ntfy.example.com:8080`,
       and malformed URLs): `"enter a valid server URL starting with https:// or http://"`.
     - Over 2048 bytes, or credentials, query, or fragment present: keep the existing fixed sentence
       `"use an http or https server URL without credentials, query or fragment"`.
   - Warn inline when the server URL's last non-empty path segment matches the entered topic (after trimming whitespace,
     with a non-empty topic): show a clear inline warning note under **Server URL** in
     `crates/gui/farhelm-gui/src/settings/ntfy.rs` explaining that the topic belongs in **Topic** rather than the server
     URL, while still allowing Save (settled with the maintainer via `ntfy-topic-in-server-url` = `warn-inline`,
     preserving `R-7YYNM` for legitimate self-hosted reverse-proxy subpaths and preserving same-version configuration
     import under `R-CC2S1`). Draw it with `card::help`, as `ntfy-token-origin-hint` is, so that screen readers get its
     text (`R-R6TZG`). Do not warn on an arbitrary path while **Topic** is empty.
   - For HTTP 3xx redirect replies in `post` (`crates/farhelm-helm/src/ntfy.rs`), keep `redirect::Policy::none()`
     unchanged (`R-TJ3KT`, `R-PX0ES`), do **not** read the redirect response body, keep the existing bare status
     sentence on background alert logs (`Outgoing::Alert`), and on Send test (`Outgoing::Test`) return a
     redirect-specific message including `(HTTP <code>)` explaining that the server redirected the request, Farhelm does
     not follow redirects, and the user should check the server URL (for example, using `https://` instead of
     `http://`).
   - Remove `efforts/user-experience-tweaks/ntfy-setup-refusals-miss-the-slip.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves this.

7. **Replace raw and double-escaped Send test refusals with actionable advice
   (`refused-test-alert-shows-raw-reply.md`):**
   - In `crates/farhelm-helm/src/ntfy.rs`:
     - On Send test (`Outgoing::Test`), lead HTTP error refusals with actionable advice that **always** keeps
       `(HTTP <code>)`:
       - `3xx`: redirect explanation (item 6 above; never read body).
       - `401` / `403`: tell the user the server rejected the alert `(HTTP <code>)` and to check the access token and
         topic.
       - `404`: tell the user the server returned `(HTTP 404)` and to check the server URL.
       - `429`: tell the user the server is rate-limiting requests `(HTTP 429)` and to wait and try again.
       - Other non-2xx statuses: keep `"The ntfy server refused the alert (HTTP <code>)"`.
     - Keep background alert logs (`Outgoing::Alert`) on the existing bare status sentence with no response body
       (`R-KWMXF`, `R-PX0ES`, `R-C4SMG`).
     - For `Outgoing::Test` non-redirect response bodies (`test_refusal`):
       - Read under the existing 6 KiB byte cap (`R-PX0ES`).
       - Drop HTML bodies based on the `Content-Type` header (`text/html` or `application/xhtml+xml`, ignoring
         parameters such as `; charset=utf-8`).
       - When the body parses as a JSON object with a string `"error"` field (ntfy's standard error format), use that
         `"error"` string as the source text; otherwise fall through to the raw text.
       - **Preserve secret redaction order (`R-BN9KY`, `R-KWMXF`):** take ONLY the first 512 scalars
         (`MAX_DETAIL_CHARS`) of the source text as the display window, mask `token` and `topic` across that window
         using lookahead into the full text read (as `diagnostic` does today so even a 4096-byte token starting at the
         512th scalar is recognized), cut the masked result back to `MAX_DETAIL_CHARS` unescaped scalars (because
         `[redacted]` can be longer than what it hides), and **only then** collapse runs of ASCII whitespace (`\r`,
         `\n`, `\t`, space) into a single `' '` and trim outer ASCII whitespace. Never collapse before taking the
         512-scalar window, and never pull later characters in to refill space freed by collapsing. (Using ASCII
         whitespace keeps non-ASCII invisible/bidi characters intact for `HostText` to reveal under `R-07RYQ`.)
     - **Escape by destination, not by helper (`R-KWMXF`, `R-07RYQ`, `R-C4SMG`):** remove the `escaped_units` loop from
       `diagnostic` and keep its second cap without the escaping: after masking, `diagnostic` cuts its result to
       `MAX_DETAIL_CHARS` unescaped characters, because `[redacted]` can be longer than what it hides. Send test
       collapses ASCII whitespace after that cut, and `overlapping_secrets_are_masked_before_truncation` keeps its
       expected results. Every Send test reason — HTTP error bodies, transport causes, and interrupted reply errors
       alike — reaches the app unescaped and is escaped once by the GUI's `HostText::from_host` (`R-07RYQ`). Escape
       every background alert reason once with `farhelm_proto::text::escaped` at the `tracing::warn!` log call site
       (`ntfy.rs:1000`).
   - Update `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md` manifest to declare `"R-07RYQ"` in
     `implements_rules`.
   - Add app-level tests in `crates/gui/farhelm-gui/src/settings/tests.rs` verifying that Send test refusals (both HTTP
     error bodies and transport causes) carrying newlines and `\u{202E}` render cleanly in Settings without `<U+003C>U+`
     double-escaping.
   - Remove `efforts/user-experience-tweaks/refused-test-alert-shows-raw-reply.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves this.

8. **Remove the plan's `TODO.md` entry** in the last code PR of the stack.

## Decisions already made

- **Settled with the maintainer (`ntfy-topic-in-server-url` = `warn-inline`):** Warn inline under **Server URL** in
  Settings when the server URL's last non-empty path segment matches the entered topic (after trimming whitespace, with
  a non-empty topic), without refusing Save. This preserves legitimate self-hosted reverse-proxy subpaths (`R-7YYNM`)
  and same-version configuration imports (`R-CC2S1`). No executor may reverse this decision or turn the inline warning
  into a Save refusal.
- Keep every change focused, minimal, and unambiguous; drop out-of-scope polish rather than expanding into unrelated
  Settings redesigns.
- Follow Product Council principles (`product-council/PRINCIPLES.md`) when making routine UX wording or layout calls.
- Run in **no-workhorse mode** (no `scode-galaxy-brain` or `scode-model-routing`).
- Use the per-PR review gate: a single fresh-context reviewer on `opus` at `high` effort with the full general review
  charter (no swarm).
- Keep Settings → Hosts and Settings → App changes wording/readout-focused without adding close-and-navigate or Restart
  buttons inside Settings (which would complicate Settings' unsaved-changes close flow and `R-9BKQW`).
- Keep `Activity::RestartFailed` in the sidebar hover only (`R-ZD7S5`); Settings → App focuses on update-check outcomes,
  waiting-update status, and warnings.
- Keep **Agent is blocked** and **Ask agents to notify when blocked** independent (`R-8X42V`, `R-T62T2`), and show one
  blocked-alert mismatch warning in `saved_state()` beside **Send test** rather than duplicating it under the switch.
- Do not edit `efforts/user-experience-tweaks.md` (this is an ordinary code plan; leave `Status:`, direction, decisions,
  `## Review of settings-and-ntfy-ux`, and any new TODOs to plan review, and reassess the effort in the delivery
  report).
- Do not edit user-facing docs pages under `website/src/content/docs/` or screenshot specs under `scripts/docs-shots/`
  (`website/AGENTS.md`, "Regular changes do not edit docs pages"); add a brief factual note in `website/docs-notes.d/`
  only if a non-obvious gotcha would otherwise be missed from the diff and `CONTRACT/`.

## Implementation outline and requirement sources

### Requirement sources

- **User request, triage decisions, and maintainer answers:** Resolve the remaining scope of the seven assigned
  `user-experience-tweaks` findings listed in Goal and acceptance criteria, apply the maintainer's settled up-front
  answer (`ntfy-topic-in-server-url` = `warn-inline`: warn inline in Settings without refusing Save), clean up the
  finding files and `INDEX.md` entries as each is resolved, and remove the plan's `TODO.md` entry in the last code PR.
- **Binding repository constraints:**
  - `INTERNALS.md` (`R-SMCM7`, `R-F64VS`)
  - `CONTRACT/global.md` (`R-0GZCQ`, `R-BN9KY`)
  - `CONTRACT/settings-and-preferences.md` (`R-AP3N5`, `R-9BKQW`, `R-2KR14`, `R-MBG7X`, `R-NS0X3`, `R-NR1D5`, `R-5YFKT`,
    `R-818J3`, `R-EV4ZQ`, `R-V4FJX`)
  - `crates/gui/farhelm-gui/src/settings/INTERNALS.md` (`R-FCTN5`, `R-6EQWQ`, `R-82HQS`) and
    `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md` (`R-84MEN`)
  - `CONTRACT/app-updates.md` (`R-A2W40`, `R-2NWB4`, `R-M0TFZ`, `R-C5R6A`, `R-ZD7S5`, `R-CN3TN`, `R-WJQWR`, `R-KQ5YV`,
    `R-N7N21`, `R-DP6FW`, `R-ZNCTS`, `R-VJ0SC`, `R-E5MAA`, `R-D93D2`)
  - `CONTRACT/environments-recipes.md` (`R-M101V`, `R-VZESP`, `R-H6N07`),
    `crates/gui/farhelm-gui/src/settings/recipes/CONTRACT.md` (`R-TTVXZ`), and
    `crates/gui/farhelm-gui/src/settings/recipes/INTERNALS.md` (`R-80DKA`, `R-JS8ZS`)
  - `CONTRACT/notifications-alerts.md` (`R-8BSR6`, `R-YAFDH`, `R-QW9BV`, `R-75NAZ`, `R-C4SMG`, `R-12B3A`, `R-FN3SH`)
  - `CONTRACT/agent-integration.md` (`R-WZ1M0`, `R-0QJFB`, `R-ZWYMS`)
  - `CONTRACT/durability-and-upgrades.md` (`R-CC2S1`) and `crates/farhelm-helm/src/store/CONTRACT.md` (`R-YQD2C`,
    `R-XQSR9`)
  - `CONTRACT/destructive-consent.md` (`R-D49ES`)
  - `CONTRACT/keyboard-focus.md` (`R-R6TZG`, `R-8E0C9`, `R-V4P1S`)
  - `crates/farhelm-helm/src/notices/CONTRACT.md` (`R-8FS5D`, `R-7YYNM`, `R-8X42V`, `R-T62T2`, `R-8FHWR`, `R-HFHJS`,
    `R-SS16D`) and `crates/farhelm-helm/src/notices/INTERNALS.md` (`R-PX0ES`, `R-KWMXF`)
  - `CONTRACT/security.md` (`R-TJ3KT`, `R-NBT3T`, `R-07RYQ`)
  - `AGENTS.md`, "Tests and validation", "Conventional Commits", "Changelog fragments", and "TODO.md and FLAKES.md"
  - `.agents/spec-compliance-review.md`, "Short UI operations"
- **Planner-proposed implementation choices:**
  - Reuse `SettingsDialog::scroll_to_close_refusal` in `settings/editing.rs` for ordinary page Save refusals, and
    trigger red-marked-section scrolling from the sidebar click handler in `settings/frame.rs` via a single shared
    `unseen_refusal_for` helper rather than inside `SettingsDialog::show`.
  - Pass a cloned `ScrollHandle` (`self.page_scroll.clone()`) to `Recipes::new` so `Recipes::open_editor` resets scroll
    to the top directly when focusing **Name** on a new recipe, keeping `R-VZESP` intact without relying on Back focus.
  - Add `pub warning: Option<String>` on `Readout` (`update_readout.rs`, populated in `updater.rs`) so Settings → App
    renders clean standalone withdrawal/reinstall/interrupted warnings alongside `updates::readout(cx)` outcomes without
    duplicating templates or showing sidebar-only hover instructions.
  - Remove escaping from `ntfy::diagnostic` (keeping its post-mask `MAX_DETAIL_CHARS` cap) and escape once at the
    background log call site so every Send test failure (HTTP, transport, interrupted body) is escaped once by GUI
    `HostText`, with no helper-vs-destination split.
  - Slice the work into three clean, reviewable PRs in one linear stack.

### PR slicing

1. **PR 1 — `01-settings-validation-focus-hosts`: Scroll failed Settings saves into view, clarify Hosts panel, focus
   Name on New recipe**
   - `crates/gui/farhelm-gui/src/settings/editing.rs`:
     - In `reveal_loop_failure`, call `self.scroll_to_close_refusal(&CloseRefusal::edit(edit), cx)` after
       `self.reveal_edit_failure(edit, window, cx)` (since `reveal_edit_failure` can call `show`, which clears
       `close_scroll`) when `!asking && !focus::has_moved_on(&page, cx)`.
     - Add `unseen_refusal_for(&self, section: &Section, cx: &App) -> Option<CloseRefusal>` and have
       `has_unseen_refusal` call `self.unseen_refusal_for(section, cx).is_some()`.
     - Update the doc comments on `close_scroll`, `CloseScroll`, and `scroll_to_close_refusal` that currently describe
       the scroll as used only by closes.
   - `crates/gui/farhelm-gui/src/settings/frame.rs`: in the sidebar section button click handler, after
     `dialog.show(...)`, look up `dialog.unseen_refusal_for(&section, cx)` and call `dialog.scroll_to_close_refusal` if
     present. Leave `SettingsDialog::show` clearing `close_scroll` as today.
   - `crates/gui/farhelm-gui/src/settings.rs`: add the `card::help` guidance note at the top of `Section::Hosts`
     pointing to the Hosts panel; pass `self.page_scroll.clone()` to `Recipes::new`.
   - `crates/gui/farhelm-gui/src/settings/recipes.rs` & `crates/gui/farhelm-gui/src/settings/recipes/editor.rs`: store
     `page_scroll` in `Recipes`, reset it to `gpui::Point::default()` in `open_editor`, simplify `Editor::start` to
     return `self.back.clone()` when `self.saved.is_some()` and `self.name.state.focus_handle(cx)` otherwise, and update
     `Editor::start`'s doc comment.
   - `crates/gui/farhelm-gui/src/settings/recipes/editor/users.rs`, `crates/gui/farhelm-gui/src/settings/transfer.rs`,
     and `crates/farhelm-helm/src/config_routes.rs` (`describe` for `ConfigImportBlocker::LocalHostUnidentified`):
     clarify these in-Settings `"in Hosts"` / `"open Hosts"` messages to name `"the Hosts panel"`.
   - Spec updates:
     - `crates/gui/farhelm-gui/src/settings/INTERNALS.md` (`R-6EQWQ`): apply the exact summary/detail wording in
       `## Spec compliance` and add the new tests to `enforced_by`.
     - `crates/gui/farhelm-gui/src/settings/recipes/INTERNALS.md` (`R-80DKA`): apply the exact summary/detail wording in
       `## Spec compliance` (fixing stale `"focuses its heading"` wording).
   - Tests:
     - Update `recipe_editor_tests.rs` (`new_recipe_opens_the_editor_in_place_and_back_returns_to_the_list`, and keep
       `the_editor_opens_at_its_top_from_a_scrolled_list` covering both new and saved recipes so `R-VZESP` verifies Name
       has focus and Back stays in view), `recipe_leave_tests.rs`, `transfer_tests.rs`, and any helm test pinning
       `config_routes.rs`'s local-host import refusal wording.
     - Add unit tests in `settings/tests.rs` covering page-Save refusal scroll (e.g. Notifications with missing topic),
       moved-on non-scroll preservation, clicking a red-marked Checkouts section (Checkouts holds clean-form refusal
       marks; ntfy keeps its draft), and choosing a Checkouts search result while Checkouts has an unseen refusal
       (`R-2KR14` reveals the search target, not the refusal).
     - Update affected GUI goldens if rendered scenes change.
   - Remove `refused-settings-save-shows-no-reason.md`, `settings-hosts-page-misdirects.md`, and
     `added-form-rows-start-unfocused.md` from `efforts/user-experience-tweaks/` and `INDEX.md`; add changelog fragment.

2. **PR 2 — `02-settings-app-update-outcome`: Show update check outcomes inline in Settings → App**
   - `crates/gui/farhelm-gui/src/update_readout.rs` & `crates/farhelm-desktop/src/updater.rs`: add
     `pub warning: Option<String>` to `Readout` holding the standalone withdrawal, interrupted-install/uninstall,
     verification, or upgrade-floor advice without splicing sidebar-only hover instructions (`"Click to restart..."` or
     `"this highlights so you can restart"`), keeping `Readout::tooltip` unchanged for the sidebar.
   - `crates/gui/farhelm-gui/src/settings/app.rs`:
     - Render at most one outcome/warning line under the Version row from `updates::readout(cx)`: outcome-then-warning
       composition (so a warning's reinstall command always ends the line) covering `Failed(reason)` (with and without
       `update_ready`), `update_ready` (Settings-accurate restart advice, no second Restart button), `UpToDate(latest)`
       worded as last-check status (e.g. `"Up to date at the last check (Farhelm <latest>)."`), and standalone
       `readout.warning` for withdrawal / interrupted / reinstall states. Keep `Activity::RestartFailed` hover-only
       (`R-ZD7S5`).
     - Update `CHECK_HELP`, module doc, and `busy_status` doc comment (removing the stale claim that the sidebar alone
       owns check results).
     - Assign `Role::Status` / `Role::Alert` and accessible text without adding duplicate live-region announcements
       (`R-CN3TN`, `R-R6TZG`), and escape dynamic strings once (`R-07RYQ`).
   - Spec updates in `CONTRACT/app-updates.md`:
     - `R-A2W40`, `R-2NWB4` (retitle detail heading and update `enforced_by`), `R-M0TFZ`, and `R-C5R6A` per the exact
       wording in `## Spec compliance`.
   - Tests:
     - Update `crates/farhelm-desktop/src/updater.rs` tests for `Readout::warning`.
     - Extend `app_version_checks_once_and_follows_the_updaters_busy_state` and add focused tests in
       `crates/gui/farhelm-gui/src/settings/tests.rs` for `UpToDate`, `Failed(reason)`, `update_ready`,
       `withdrawn + update_ready` (confirming no `"Click to restart"` text appears), `warning + Failed(reason)`
       (confirming both the concrete failure reason and warning appear without duplication, and that a reinstall
       warning's line ends with `REINSTALL_COMMAND`), `RestartFailed` (hover-only, `R-ZD7S5`), and sidebar
       expiry/dismissal not hiding Settings → App's line (`R-M0TFZ`, `R-C5R6A`).
     - Update affected GUI goldens if rendered App scenes change.
   - Remove `settings-update-check-shows-no-result.md` from `efforts/user-experience-tweaks/` and `INDEX.md`; add
     changelog fragment.

3. **PR 3 — `03-ntfy-setup-and-test-refusals`: Clearer ntfy setup warnings, validation, and test refusal messages**
   - `crates/farhelm-helm/src/ntfy.rs`:
     - Trim `save.server_url` and `save.topic` in `Config::saved` before length checks and parsing; split server-URL
       validation into the two fixed static messages (`"enter a valid server URL starting with https:// or http://"` for
       parse failure / non-http(s) scheme / missing host, and the existing combined message for length / credentials /
       query / fragment).
     - In `post` / `test_refusal` / `diagnostic`:
       - On `Outgoing::Test`, lead HTTP error refusals with actionable advice keeping `(HTTP <code>)` for `3xx` (without
         reading the redirect body, keeping `redirect::Policy::none()`), `401`/`403`, `404`, and `429`; keep the bare
         status sentence for other non-2xx statuses and for all `Outgoing::Alert` background logs.
       - On non-redirect `Outgoing::Test` error bodies, read under the 6 KiB cap, drop HTML bodies by `Content-Type`
         (`text/html`, `application/xhtml+xml`), extract a JSON object's string `"error"` field when present (falling
         back to raw text otherwise), take the first 512 scalars, mask `token` and `topic` across that 512-scalar window
         with full-buffer lookahead, cut the masked result back to `MAX_DETAIL_CHARS` (512) unescaped characters, and
         only then collapse ASCII whitespace runs to a single space and trim outer ASCII whitespace.
       - Remove the `escaped_units` loop from `diagnostic` and keep its second cap without the escaping: after masking,
         `diagnostic` cuts its result to `MAX_DETAIL_CHARS` unescaped characters, because `[redacted]` can be longer
         than what it hides (Send test collapses ASCII whitespace after that cut, and
         `overlapping_secrets_are_masked_before_truncation` keeps its expected results). Escape once at the background
         `tracing::warn!` log call site (`farhelm_proto::text::escaped`) so every Send test reason (HTTP, transport,
         interrupted body) reaches Settings unescaped for single-pass `HostText` escaping.
       - Update doc comments on `transport_cause`, `test_refusal`, and `diagnostic` to describe the masking/collapse
         order and destination-based escaping, citing `R-KWMXF` and `R-07RYQ`.
   - `crates/gui/farhelm-gui/src/settings/ntfy.rs`:
     - Add the `saved_state()` arm and constant beside `OFF_LINE` / `EVENTS_OFF_LINE` when saved
       `stored.enabled && stored.notify_blocked && !stored.asks_agents_when_blocked()`, honoring `R-WZ1M0` and
       `R-0QJFB`.
     - Add the inline warning note under **Server URL** when the server URL's last non-empty path segment equals the
       trimmed non-empty topic, without refusing Save. Draw it with `card::help`, as `ntfy-token-origin-hint` is, so
       that screen readers get its text (`R-R6TZG`).
   - Spec, history & manifest updates:
     - `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md`: add `"R-07RYQ"` to `implements_rules`.
     - `CONTRACT/notifications-alerts.md`: update `R-QW9BV` and mint a new rule ID
       (`python3 -B scripts/spec-for new-id`) for the topic-in-server-URL warning rule beside it per
       `## Spec compliance`.
     - `crates/farhelm-helm/src/notices/CONTRACT.md`: update `R-7YYNM` (trimming) and add the trimming test to
       `enforced_by`.
     - `crates/farhelm-helm/src/notices/INTERNALS.md`: update `R-PX0ES` and `R-KWMXF` per `## Spec compliance` and add
       the new tests to `enforced_by`.
     - `spec-lore/HISTORY.md`, `"Notifications and alerts"`: add
       `"- <answer date> (<new rule ID>, R-7YYNM): the maintainer chose to warn in Settings when the ntfy server URL ends in the topic, and to keep accepting the URL on Save. A self-hosted server can live under such a path, and an exported configuration can hold one. Rejected: refusing Save. Source: planning answer `ntfy-topic-in-server-url`for the`settings-and-ntfy-ux` plan."`
     - `spec-lore/crates/farhelm-helm/src/notices/HISTORY.md`, `"Alerts"`: add
       `"- <landing date> (R-KWMXF, R-PX0ES): Send test's excerpt leaves out redirect and HTML bodies and prefers the `error`text of a JSON reply. The app escapes it. Until then the helm escaped it too, so line breaks showed as escaped escapes. The 2026-12-19 decision stands: masked, bounded, and Send test only. Source: review finding`refused-test-alert-shows-raw-reply.md`, plan `settings-and-ntfy-ux`."`
   - Tests:
     - Update and expand `crates/farhelm-helm/src/ntfy_tests.rs`: trimmed `server_url` and `topic` saves, scheme/port
       refusals, same-version config-bundle import with a server URL ending in the topic (`R-CC2S1`), 3xx redirect
       wording with `(HTTP <code>)` without reading body or following redirects, 401/403/404/429 advice keeping
       `(HTTP <code>)` while background logs keep the bare status sentence, JSON `"error"` extraction, `Content-Type`
       HTML dropping, ASCII whitespace collapsing, ~4,000-newline + cut-off 4,096-byte token redaction regression
       (`R-BN9KY` / `R-KWMXF`), overlapping secrets inside JSON and plain text, a reply that repeats a one-character
       topic shows at most 512 characters, and background log escaping preserved while Send test reasons leave the helm
       unescaped.
     - Update and expand `crates/gui/farhelm-gui/src/settings/tests.rs`:
       `the_line_beside_send_test_says_what_the_saved_settings_send` (blocked-without-ask arm), topic-in-server-URL
       inline warning (without blocking Save, and silent when Topic is empty), and end-to-end GUI rendering of both HTTP
       and transport-cause Send test refusals containing newlines and `\u{202E}` escaped once without `<U+003C>U+`.
     - Update affected GUI goldens if Notifications scenes change.
   - Remove `blocked-alert-switch-asks-no-agent.md`, `ntfy-setup-refusals-miss-the-slip.md`, and
     `refused-test-alert-shows-raw-reply.md` from `efforts/user-experience-tweaks/` and `INDEX.md`; remove this plan's
     `TODO.md` entry; add changelog fragment.

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and the applicable entries in
`.agents/validation.md` (recording runtime test runs through `python3 scripts/record-test-run.py`, running
`python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, `dprint check`, and `scripts/check-gui-goldens.py` — updating and publishing
goldens via `scripts/gui-goldens.py publish` if any rendered Settings golden intentionally changed, after inspecting
every changed image). Use boats or the SSH test worker when the slot's settings assign them
(`plans/.agents/outside-files.md`, "The maintainer's settings").

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at your own model and
effort with the charter below. Supply the original request, settled decisions, this outline, the current diff, and the
proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). A new persistent
state store, cross-dialog close callback protocol, or duplicate mechanism for something the repository already has can
signal such a departure, and so can a generalization the outline did not plan. A close reuse-versus-duplication call
within agreed scope is a routine fork: decide it after the reassessment and log it as `DECISION`. Repeated corrective
reviews of the same component also require reassessing its necessity before another repair round. Give any sub-agents
bounded units within the outline; unapproved new mechanisms are outside their task.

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

## Resume protocol

Right after confirming the checkout identity, invoke the `agent-resumeable` skill with this plan's working log: `log.md`
in the directory `cargo xtask records path plan/settings-and-ntfy-ux` prints (`plans/.agents/outside-files.md`, "Files
outside the repository"; never create a working log beside the checkout). If `log.md` already exists, read it in full
and resume where the previous session left off — cross-checking the log against VCS state and GitHub's open
`plan/settings-and-ntfy-ux/*` PRs (per `plans/.agents/executing.md`, "Executing one plan", step 7) — rather than
starting over. If it does not exist, this is a fresh start.

## Execution mode

Run in **no-workhorse mode**. Do not send any unit of your own decomposition to a weaker model or a lower effort than
your own, and do **not** invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If
`scode-galaxy-brain` is already active when the run starts, this explicit no-workhorse choice is the user's instruction
to stop it.

Same-model sub-agents at your own model and effort are allowed whenever they are likely to finish the work sooner
without costing quality (you may run concurrent writers in separate worktrees or jj workspaces and merge results back,
while keeping ownership of the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, Blocked-question and report cold reads, the whole-stack
spec-compliance review (step 11), and the holistic user-facing text review (`gemini-4-neon` at `high` effort via
Antigravity at step 11) — as well as the per-PR review gate below and any scope reassessment review, are exempt from
no-delegation limits and are never routed through `scode-galaxy-brain`. When a demanded reviewer model is not available
as a native sub-agent type, launch it through `$scode-harness-shellout`.

## PR discipline

Build the work as a linear stack of draft PRs using the `jjstack` skill:

- Bookmarks: `plan/settings-and-ntfy-ux/<nn>-<short-name>` (`01-settings-validation-focus-hosts`,
  `02-settings-app-update-outcome`, `03-ntfy-setup-and-test-refusals`).
- Base: `main@origin` on a fresh start, or the plan's own open `plan/settings-and-ntfy-ux/*` PRs on resume (set up once
  at step 6 of `plans/.agents/executing.md`, "Executing one plan"). Never stack on another plan's PRs and never rebase
  onto `main@origin` mid-stack or before delivery.
- Keep every PR a draft; never mark ready and never merge.
- Restructure an earlier PR in place rather than stacking a fixup PR on top if review or testing finds a defect in it.
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" for commit messages and PR titles, and `AGENTS.md`, "Changelog fragments"
  for adding a fragment under `releasing/changelog.d/` in every user-facing PR.

## Review gate

Before finishing each PR in the stack, delegate a fresh-context review of that PR's changes to a **single reviewer on
`opus` at `high` effort** (natively if available, otherwise via `$scode-harness-shellout`). Supply the checkout root,
the commit range or bookmark to review, the relevant acceptance criteria from this goal, and a private findings file in
your scratch directory, with this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the supplied private file,
> most severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Address every valid finding before moving on to the next PR. Per `plans/.agents/executing.md`, "Executing one plan",
step 8, do **not** run a spec-compliance review or a user-facing text review per PR; run the whole-stack spec-compliance
review once at step 11, followed by one holistic user-facing text review (`gemini-4-neon` at `high` effort via
Antigravity per `.agents/user-facing-text-review.md`) over `<stack-base>..<stack-tip>` because this stack changes
user-visible in-app wording.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run. Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with
`realpath` at run time so every harness runs the same file.

- **Status file:** `farhelm-plan-settings-and-ntfy-ux-watchdog.json` in the parent directory of the executing checkout
  (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/settings-and-ntfy-ux` record directory.
- **Watched paths** (each passed to `sample` as `--path`): the root of the executing checkout, the home directory,
  `/tmp`, the directory holding the status file, your own scratch directory, and any worktree or build directory you
  later create on another filesystem (restart the sampler with it added). Interval: 60 seconds, with the script's
  default alert levels (filesystem under 5 GiB free, or under a quarter of its size for one smaller than 20 GiB, or
  under 10% free while under 20 GiB; memory including any cgroup limit under 10% available while under 4 GiB).
- **Verification:** In each session before starting the real monitors, prove the mechanism on fresh throwaway status
  files in your scratch directory with `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler
  killed via the `pid` in its status file reports an exit; and a sampler with `--stall-after 2` watched by its own
  observer armed first produces `STALE` within two intervals of the missed sample. Stop the throwaway runs afterward.
- **Claude Code:** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at maximum timeout (30 minutes). Keep
  the two in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `check`.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then
  `watchdog sample --status <file> --path <dir>...`, as two separate runs via `skillette-codex-wake-on-exit` (load
  `skillette` and follow that entry), then run `check`. On an observer callback (exit 10), acknowledge it, arm a fresh
  observer (and on `STALE`, stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, and arm
  a new sampler), then run `check` and act.
- **Acting on it:** On `ALERT`, `WORSE`, or a failing `check`, stop launching new delegates, remove gated worktrees and
  build caches you own, wait for or kill the delegate most likely responsible, and resume launches only once `check`
  passes again; if nothing you own can free enough, log a blocker and keep launches paused. On `STALE`, `ERROR`, a
  monitor exit, or `check` failing on heartbeat age or an unreadable source, pause launches until monitoring is restored
  and `check` passes (stopping any hung sampler first so two never write the same status file); if a sampler dies again
  before writing a sample or stays unreadable, log a blocker and keep launches paused. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback:** If the harness has neither mechanism or verification fails, log that, run `sample` as a plain background
  process, and rely on `check` before launches and at boundaries (never poll on a timer or lengthen the interval). If
  `deno` is absent, there is no watchdog and launches stay paused until it is installed.
- **Lifecycle:** Record monitor handles, status and watched paths, and delivery mechanism in the working log. If the
  status file heartbeat is fresh at session start, stop the earlier session's sampler first before starting yours, and
  run `check` before your first launch. Stop owned monitors when the run ends.

## Decision logging and unattended fallback

Log consequential design choices in the plan's working log as they happen with a scannable `DECISION` label and the
alternatives considered.

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation, not even an optional question or offer. Resolve routine implementation forks within the agreed scope and
log them as `DECISION`. If you encounter a material scope expansion, a weakened guarantee, an omitted required behavior,
or an unlisted spec rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", block per `plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block`). Things to know and
possible follow-ups go into the delivery report.

## Dependencies

None.

## Done criterion

Every PR in the linear stack exists as an open draft PR and has passed its per-PR `opus` `high` review gate, all seven
kept findings have been removed from `efforts/user-experience-tweaks/` and `efforts/user-experience-tweaks/INDEX.md`,
this plan's `TODO.md` entry has been removed in the last code PR, and any `## Decisions` entry is satisfied.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `R-SMCM7`, `R-F64VS` (`INTERNALS.md`): Maintainer-confirmed decisions are recorded in `spec-lore/` history and
  respected without contradicting confirmed guarantees.
- `R-0GZCQ` (`CONTRACT/global.md`): Every failed operation surfaces a concrete, actionable error in the client
  (including a failed update check shown alongside a withdrawal/reinstall warning).
- `R-BN9KY` (`CONTRACT/global.md`): Secret-redaction promises hold even against senders with local authority — no part
  of the ntfy token or topic reaches the screen, including after ASCII whitespace collapsing.
- `R-AP3N5` (`CONTRACT/settings-and-preferences.md`): Keep the existing Settings sidebar groups and sections intact
  (**Hosts** stays under **Where sessions run**; **App** appears only with an active updater).
- `R-9BKQW` (`CONTRACT/settings-and-preferences.md`): New messages name settings/places in words only and add no
  Settings-opening or Settings-closing buttons.
- `R-2KR14` (`CONTRACT/settings-and-preferences.md`): Settings search results always open and reveal their own target
  control, whatever unseen refusal the section holds.
- `R-MBG7X`, `R-NS0X3`, `R-NR1D5` (`CONTRACT/settings-and-preferences.md`) and `R-FCTN5`
  (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`): Preserve closing-Save ordering, reveal rules, and close
  question.
- `R-V4P1S`, `R-8E0C9`, `R-895Y0`, `R-4XB1H` (`CONTRACT/keyboard-focus.md`,
  `crates/gui/farhelm-gui/src/focus/CONTRACT.md`): A late refusal never moves a user who has moved on; reuse existing
  reveal primitives.
- `R-EV4ZQ` (`CONTRACT/settings-and-preferences.md`): Drafts, edited dots, and outcome lines survive section switches.
- `R-5YFKT`, `R-818J3`, `R-D49ES` (`CONTRACT/settings-and-preferences.md`, `CONTRACT/destructive-consent.md`): Export &
  import keeps its modal semantics, opt-ins, and failure handling while clarifying "Hosts" wording to "the Hosts panel".
- `R-CC2S1`, `R-YQD2C`, `R-XQSR9` (`CONTRACT/durability-and-upgrades.md`, `crates/farhelm-helm/src/store/CONTRACT.md`):
  Same-version configuration imports keep working (including a server URL whose subpath matches the topic), and bundle
  refusals stay fixed sentences naming no bundle values.
- `R-M101V`, `R-VZESP`, `R-H6N07` (`CONTRACT/environments-recipes.md`): Keep recipe deletion host lists/refusals intact
  while naming "the Hosts panel", keep the Settings recipe editor opening scrolled to its top with **Back** beside its
  title, and keep leaving-editor behavior intact.
- `R-JS8ZS` (`crates/gui/farhelm-gui/src/settings/recipes/INTERNALS.md`) and `R-TTVXZ`
  (`crates/gui/farhelm-gui/src/settings/recipes/CONTRACT.md`): Deferred recipe-editor focus never redirects typing once
  the user has moved on, and the Add host mount keeps its behavior.
- `R-WJQWR`, `R-CN3TN`, `R-KQ5YV`, `R-R6TZG` (`CONTRACT/app-updates.md`, `CONTRACT/keyboard-focus.md`): Keep the App
  section's control order, quiet automatic work, and screen-reader announcements without duplicating announcements.
- `R-ZD7S5` (`CONTRACT/app-updates.md`): An installed update takes over with the red readout; an up-to-date answer while
  an update waits shows nothing beside it; a failure to restart into an update stays in the hover only.
- `R-N7N21`, `R-DP6FW`, `R-ZNCTS`, `R-VJ0SC`, `R-E5MAA`, `R-D93D2` (`CONTRACT/app-updates.md`): Keep sidebar marks and
  warnings intact, and give Settings → App the same withdrawal/reinstall/interrupted warnings in words that are true
  inside Settings (never sidebar click/highlight instructions).
- `R-8X42V`, `R-T62T2`, `R-8FHWR` (`crates/farhelm-helm/src/notices/CONTRACT.md`): Keep **Ask agents to notify when
  blocked** and **Agent is blocked** independent switches, and keep an absent stored choice reading as implied.
- `R-WZ1M0`, `R-0QJFB`, `R-ZWYMS` (`CONTRACT/agent-integration.md`): Turning **Ask agents to notify when blocked** on
  reaches only sessions started or restarted afterwards; warnings must not imply it affects running sessions or that no
  blocked alerts can arrive while off.
- `R-8FS5D`, `R-HFHJS` (`crates/farhelm-helm/src/notices/CONTRACT.md`): Every ntfy validation refusal uses a fixed
  static message that never echoes input, and a saved token is kept only for the same server origin.
- `R-YAFDH`, `R-75NAZ`, `R-12B3A`, `R-FN3SH` (`CONTRACT/notifications-alerts.md`), `R-SS16D`
  (`crates/farhelm-helm/src/notices/CONTRACT.md`), `R-84MEN` (`crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md`),
  and `R-82HQS` (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`): Send test uses saved settings even while disabled,
  waits for one bounded send, reports inline, and keeps its single-form lock and close-wait rules.
- `R-C4SMG` (`CONTRACT/notifications-alerts.md`): Background alert failures are masked, escaped before logging, omit
  response bodies, and are never retried.
- `R-TJ3KT`, `R-NBT3T`, `R-07RYQ`, `R-BHA03` (`CONTRACT/security.md`,
  `crates/gui/farhelm-gui/src/components/CONTRACT.md`): Never follow redirects, keep accepting plain-HTTP servers, and
  escape every host-supplied/server-supplied string once in the GUI via `HostText`.
- `R-V4FJX` (`CONTRACT/settings-and-preferences.md`): Add no new asynchronous flow to Settings.

### Must change

Each rule change below preserves every security and cross-cutting guarantee and is marked as either **confirmed with the
maintainer** or **follows directly from settled behavior**.

- **`R-6EQWQ`** (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`) — PR 1 (**follows directly from settled
  behavior**):
  - Current summary: "A page Save refused after the user moved on leaves page, search and focus alone unless a close
    shows it. A clean form's refusal marks its page until seen. A close shows it first (Discard and Save in detail)."
  - Proposed summary: "A page Save refused while the user stayed shows its page with the refusal in view and moves no
    focus. After the user moved on it leaves page, search and focus alone unless a close shows it. A clean form's
    refusal marks its page until seen, and choosing the marked section brings it into view. A close shows it first
    (Discard and Save in detail)."
  - Proposed detail: replace `"With no input since, the refused form's page is shown."` with
    `"With no input since, the refused form's page is shown and scrolled to the refusal as in R-FCTN5, without moving focus."`
    After the sentence about the mark, add
    `"Choosing the marked section scrolls to the refusal the same way. A search result still reveals its own control (R-2KR14)."`
    Add the new tests to `enforced_by`.
- **`R-80DKA`** (`crates/gui/farhelm-gui/src/settings/recipes/INTERNALS.md`) — PR 1 (**follows directly from settled
  behavior**; also fixes stale `"focuses its heading"` wording):
  - Current summary: "Mounted in Add host, the recipe editor focuses Name; in Settings it aligns its top with the body's
    top and focuses its heading without a second scroll."
  - Proposed summary: "Mounted in Add host, the recipe editor focuses Name. In Settings it opens at its top with Back in
    view (R-VZESP) and focuses Name for a new recipe, or Back for a saved one, whose name is fixed."
  - Proposed detail: "The editor's Add host mount focuses Name. Its Settings mount aligns the editor's top, including
    Back, to the existing body's top. It then focuses Name for a new recipe or Back for a saved one, without a second
    scroll."
- **`R-A2W40`** (`CONTRACT/app-updates.md`) — PR 2 (**follows directly from settled behavior**):
  - Current detail sentence: "The result appears beside the version in the sidebar."
  - Proposed detail sentence: "The result appears beside the version in the sidebar and under the version in Settings →
    App (R-2NWB4)."
- **`R-2NWB4`** (`CONTRACT/app-updates.md`) — PR 2 (**follows directly from settled behavior**; retitle detail heading
  and add new tests to `enforced_by`):
  - Current summary: "The Settings Check for updates button shows Checking… or Installing… while progress is reported
    and cannot be activated until it ends."
  - Proposed summary: "The Settings Check for updates button shows Checking… or Installing… while progress is reported
    and cannot be activated until it ends. A line under the version shows the updater's current outcome or warning
    (cases in detail)."
  - Proposed detail: "The line comes from the same updater state as the sidebar's readout: up to date, a failed check
    with its reason, an update waiting for a restart, or the reinstall, interrupted-install or withdrawal warning. The
    sidebar's expiry and dismissal do not hide it. It offers no restart of its own, and there is no line when there is
    nothing to report."
- **`R-M0TFZ`** (`CONTRACT/app-updates.md`) — PR 2 (**follows directly from settled behavior**):
  - Current summary: "Up to date shows for about five seconds; Check failed has a warning look and stays until the next
    check starts or the user clicks it, with the reason in the hover (exceptions in detail)."
  - Proposed summary: "Beside the version, Up to date shows for about five seconds; Check failed has a warning look and
    stays until the next check starts or the user clicks it, with the reason in the hover (exceptions in detail)."
  - Proposed detail: replace `"Both show beside the version. Exceptions:"` with
    `"Settings → App keeps both for as long as the updater reports them, except that a waiting update replaces Up to date there too (R-2NWB4). Exceptions beside the version:"`,
    and replace `"has no inline outcome"` with `"has no outcome beside the version"`.
- **`R-C5R6A`** (`CONTRACT/app-updates.md`) — PR 2 (**follows directly from settled behavior**):
  - Current summary: "An automatically shown failure (or a user failure replacing it) stays until a check succeeds, a
    newer version is installed, or the user dismisses it (more in detail)."
  - Proposed summary: "An automatically shown failure (or a user failure replacing it) stays until a check succeeds, a
    newer version is installed, or the user dismisses it beside the version (more in detail)."
  - Proposed detail: after `"Later unsuccessful work does not silently clear it."`, add
    `"Dismissing it hides it only beside the version; Settings → App still shows it (R-2NWB4)."`
- **`R-QW9BV`** (`CONTRACT/notifications-alerts.md`) — PR 3 (**follows directly from settled behavior**):
  - Current summary: "A line beside Send test says when the form has unsaved changes, the saved master switch is off, or
    both saved alert switches are off."
  - Proposed summary: "A line beside Send test says when the form has unsaved changes, the saved master switch is off,
    both saved alert switches are off, or saved blocked alerts are on while **Ask agents to notify when blocked** is
    off."
  - Proposed detail (add before `"Why:"`): "The blocked-alert line shows only when none of the other cases applies.
    Neither switch changes the other (R-8X42V). Turning on **Ask agents to notify when blocked** reaches sessions
    started or restarted after Save (R-WZ1M0, R-ZWYMS), so the line does not say that no blocked alert can arrive." (The
    existing enforcing test gains the new case in PR 3.)
- **New rule in `CONTRACT/notifications-alerts.md`** (beside `R-QW9BV`; mint ID with
  `python3 -B scripts/spec-for new-id`) — PR 3 (**confirmed with the maintainer** via `ntfy-topic-in-server-url` =
  `warn-inline`):
  - Proposed summary: "The ntfy form warns when the server URL's path ends in the entered topic. Save still accepts the
    URL."
  - Proposed heading and detail:
    - `### R-<new>: The topic in the server URL`
    - "When the server URL's last non-empty path segment matches the entered topic (after trimming whitespace), the form
      warns under **Server URL** that the topic belongs in **Topic**. An empty topic gives no warning. This stays a
      warning because a self-hosted server can live under a path (R-7YYNM)."
    - `enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::<the topic-in-server-URL test>`
- **`R-7YYNM`** (`crates/farhelm-helm/src/notices/CONTRACT.md`) — PR 3 (**follows directly from settled behavior**;
  keeping subpath URLs accepted on Save was **confirmed with the maintainer** via `ntfy-topic-in-server-url` =
  `warn-inline`):
  - Current summary: "ntfy server URLs are http(s), at most 2048 bytes, without credentials, query or fragment; topics
    follow ntfy's 64-character grammar; tokens are at most 4096 visible ASCII bytes."
  - Proposed summary: "Save trims surrounding whitespace from the ntfy server URL and topic. Server URLs are http(s), at
    most 2048 bytes, without credentials, query or fragment; topics follow ntfy's 64-character grammar; tokens are at
    most 4096 visible ASCII bytes." Add the trimming test to `enforced_by`.
- **`R-PX0ES`** (`crates/farhelm-helm/src/notices/INTERNALS.md`) — PR 3 (**follows directly from settled behavior**):
  - Current summary clause: "Send test reads non-success response bodies under a small byte cap for bounded masked
    inline display (R-KWMXF)."
  - Proposed summary clause: "and Send test may read a non-success, non-redirect response body under a small byte cap
    for bounded masked inline display (R-KWMXF)."
  - Proposed detail first sentence: "Only Send test reads a refusal body, never a redirect's, up to 6 KiB under the same
    request timeout."
- **`R-KWMXF`** (`crates/farhelm-helm/src/notices/INTERNALS.md`) — PR 3 (**follows directly from settled behavior**):
  - Current summary: "ntfy failure reasons carry a sanitized transport cause (URLs stripped) or an HTTP status, never
    including the topic, token or title; Send test also shows a bounded, token-and-topic-masked excerpt of an HTTP error
    response body inline, while background alert logs omit response bodies."
  - Proposed summary: "ntfy failure reasons carry a sanitized transport cause (URLs stripped) or an HTTP status, never
    including the topic, token or title. Send test adds advice for common statuses and a bounded, token-and-topic-masked
    excerpt of the error reply, except for redirects and HTML. Background alert logs omit response bodies."
  - Proposed detail: "Strip the request URL before formatting the transport cause. Mask the token, topic and any alert
    title before truncation. Send test gives advice for redirects, 401 and 403, 404 and 429, always with the status
    code. Its excerpt is the `error` string of an ntfy JSON reply, otherwise the reply's text. Consider only the first
    512 characters of that source, mask them, cut the masked text to 512 characters again (counted before escaping,
    since a mask can be longer than what it hides), and then turn each run of ASCII whitespace into one space. The order
    matters: the byte cap leaves room to recognize even a 4096-byte token starting at the last of those characters, and
    collapsing first could bring the start of a cut-off token into view. Escape unsafe characters in background alert
    reasons before logging. Send test reasons, transport causes included, go to the app unescaped because its host text
    escapes them (R-07RYQ), and a second pass would escape the escapes." Add the new tests to `enforced_by`.
- **Manifest honesty** (`crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md`) — PR 3 (**follows directly from settled
  behavior**):
  - Add `"R-07RYQ"` to `implements_rules` (`["R-TJ3KT","R-NBT3T","R-07RYQ"]`) because the ntfy form's `HostText` display
    becomes the sole escaping pass for Send test refusals.

### Concern checklist

- **`R-3BX7G` (supervisor wire):** No — no helm–supervisor protocol, framing, hello, grid, direct-agent stream, or
  stored launch changes.
- **`R-6D400` (terminal and agent host wire):** No — no terminal/agent host wire, tag, hello, adoption/replay, or
  checkpoint changes.
- **`R-RDJKN` (release site and web):** No — Settings → App reads the updater's existing in-memory `Readout` (plus its
  new `warning` field built from the same state); no release-site or feedback fetch changes.
- **`R-ZM4W8` (persisted state):** No — no schema, file format, state-directory layout, or default changes. Trimming
  leading/trailing whitespace on newly saved ntfy server URLs and topics normalizes input on Save without changing
  stored format, existing rows, or same-version configuration imports (`R-CC2S1`).
- **`R-QMPWJ` (running sessions):** No — no running-session or conversation-resume path changes.
- **`R-C5698` (installer and updater layout):** No — no installer, updater binary/layout, Mac bundle, or release-site
  changes.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Path-independent concerns"):**
  - Wire/protocol/persisted format/default/snapshot fixtures: No. (Rendered GUI screenshot goldens in
    `crates/gui/farhelm-gui/tests/goldens.txt` are updated and inspected if touched Settings scenes change.)
  - Restart survival / running sessions after update: No.
  - Installer/updater layout / Mac bundle / release site: No.
  - Agent CLI surface / terminal visibility: No.
  - Outbound connection / credential flow / trust decision / destructive action: **Yes** — modifies ntfy config
    validation and HTTP error formatting in `crates/farhelm-helm/src/ntfy.rs` and `settings/ntfy.rs`. Opened
    `CONTRACT/security.md` (`R-TJ3KT`, `R-NBT3T`, `R-07RYQ`), `CONTRACT/notifications-alerts.md`,
    `crates/farhelm-helm/src/notices/CONTRACT.md` (`R-HFHJS`, `R-8FS5D`, `R-7YYNM`), and
    `crates/farhelm-helm/src/notices/INTERNALS.md` (`R-PX0ES`, `R-KWMXF`), and added `R-07RYQ` to
    `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md`. No new outbound connection or trust relaxation is added:
    redirects stay disabled without reading bodies, secrets stay masked across the pre-collapse 512-char window with
    4096-byte lookahead and post-mask 512-char cap and are never echoed, and escaping runs once per destination
    (`HostText` in GUI for Send test, helm-side for background logs).
  - Per-harness or per-provider branching outside `AGENTS.md`, "Code rules": No.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - Settings page Save preserves `R-6EQWQ`'s existing moved-on guarantee and adds no new overlap machinery, reusing
    `scroll_to_close_refusal` when the user stayed or clicks a red-marked section in `settings/frame.rs`.
  - Settings → App **Check for updates** drives the multi-second desktop updater and already disables re-activation
    while busy (`R-2NWB4`); displaying the `Readout` outcome/warning adds no overlap.
  - Settings → Notifications **Send test** already locks the ntfy form while in flight (`R-YAFDH`, `R-82HQS`); improving
    error wording/escaping adds no overlap.
  - New recipe opening focus and Hosts wording are synchronous local UI updates.

### Execution-time review

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11 (never per PR), and govern any follow-up fixes under `.agents/spec-compliance-review.md`, "Repeating a review".
Any unlisted rule change discovered during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer" is a block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections
do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
