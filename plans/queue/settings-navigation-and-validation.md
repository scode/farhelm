# Settings refusal scrolling, error reasons, search targets, editor focus, and ntfy setup guidance

Improve five usability rough edges in Settings: keep refused saves scrolled into view when focus leaves a departing
page, show the helm's actual refusal reason beside failed Settings switches and pickers, jump Settings search results
for choice groups and catalog/leftover lists to their controls or groups (and reveal the Credentials overview when a
credential editor is open), return keyboard focus cleanly when closing a credential or recipe editor, and tell
first-time ntfy users visibly to subscribe in their ntfy app.

**Executor effort estimate:** `Medium` — three focused GUI PRs across Settings dialog rendering, immediate preference
failure lines, search targets and bounds reveals, credential/recipe editor focus return, and ntfy card copy/tests, with
no helm, supervisor, or protocol changes.

## Project identity

This goal runs inside the nearest Git worktree or Jujutsu workspace containing your working directory (a `.git` file
counts as well as a `.git` directory; never walk past the nearest checkout to an enclosing one). Before doing anything
else — including starting the resume protocol or writing any log — verify that the checkout has a remote pointing to
GitHub repository `scode/farhelm` (comparing host, owner, and repository name; SSH and HTTPS URLs match, with or without
`.git`). If it does not, stop immediately, write nothing (not even a log), and report that the goal must be started from
a checkout of `scode/farhelm`.

Every project path below is relative to the root of the checkout the executing session runs in.

## Goal and acceptance criteria

Address five findings under `efforts/user-experience-tweaks/`:

1. **Reveal refused Settings controls after focus recovery settles (`settings-scrolls-past-refused-save.md`):**
   - In `crates/gui/farhelm-gui/src/settings.rs` (`SettingsDialog::render`), when consuming `self.close_scroll` while
     not searching, follow `HostSettingsDialog::render` (`crates/gui/farhelm-gui/src/hosts/settings.rs`):
     - Apply `from` (`editing::PageEnd::Top` → `gpui::Point::default()`, `editing::PageEnd::Bottom` →
       `self.page_scroll.scroll_to_bottom()`) before paint as today.
     - Always schedule `window.defer` (even when `reveal` is `None`, such as a bottom-of-page ntfy refusal), re-apply
       `from` after focus recovery has settled (`gpui::Point::default()` for `Top`,
       `gpui::point(px(0.), -page_scroll.max_offset().y)` for `Bottom`), call `reveal.show(window, cx)` when `reveal` is
       `Some`, and call `window.refresh()`.
     - Keep `PageEnd::Top` for questions above the control, including the Tensorlake key question (`Edit::Key` when
       `question(cx).is_some()`).
   - Add regression tests in `crates/gui/farhelm-gui/src/settings/tests.rs` where focus starts **inside the departing
     page** (never on a sidebar button, which survives the page switch and misses focus recovery) on a tall page when a
     refused switch or bottom-of-page ntfy refusal stops a close (`R-FCTN5`), and confirm a Tensorlake key question
     still reveals from `PageEnd::Top`.
   - Update `R-FCTN5`'s `enforced_by` in `crates/gui/farhelm-gui/src/settings/INTERNALS.md` with the new departing-page
     tests.
   - Remove `efforts/user-experience-tweaks/settings-scrolls-past-refused-save.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count) in the PR that resolves this.

2. **Show the helm's refusal reason on failed Settings switches, auto-suspend, color theme, and terminal links
   (`switch-save-hides-reason.md`):**
   - Generalize `choices::host_failure_line` (`crates/gui/farhelm-gui/src/settings/choices.rs`) to accept
     `id: impl Into<SharedString>` (using `ElementId::Name`, matching `failure_sentence` and `outcome_line`) so both
     static and owned error IDs reuse the single escaped host-text failure helper (`R-07RYQ`, `R-BHA03`, `R-N9C6S`).
   - Stop dropping `draft.refusal()` across all four sites and append the helm's reason as host text after each lead
     prefix (dropping the hardcoded `" Try again."` suffix):
     - `crates/gui/farhelm-gui/src/settings/choices.rs` (`Choice::failure` and `choices::group`): keep each switch's
       lead phrase ending in `": "` and append `reason` via `host_failure_line`. For `Choice::SkipSessionConfirmations`
       with `!sent` (turning confirmations back on), lead with `"Could not save"` and preserve `R-1PRZX`'s warning
       without phrasing the reason as the cause of confirmations being off:
       `"Could not save: <reason>. Confirmations may still be off for this helm."` (escaping `<reason>` as host text).
     - `crates/gui/farhelm-gui/src/settings/choices.rs` (`idle_picker`):
       `"Could not save the auto-suspend setting: <reason>"` via `host_failure_line`.
     - `crates/gui/farhelm-gui/src/settings/appearance.rs` (`FAILURE` and `section`):
       `"Could not save the color theme: <reason>"` via `host_failure_line`.
     - `crates/gui/farhelm-gui/src/settings/terminal.rs` (`FAILURE` and `links`):
       `"Could not save the terminal link setting: <reason>"` via `host_failure_line`.
   - Update existing tests in `crates/gui/farhelm-gui/src/settings/tests.rs` that pin the old fixed `"Try again."`
     sentences (including `a_refused_appearance_save_shows_the_stored_choice_and_a_failure_line`,
     `a_refused_link_choice_shows_the_stored_choice_and_a_failure_line`, the switch refusal tests, and
     `idle_auto_suspend_refusal_reveals_the_restored_custom_duration`), and verify that turning
     `SkipSessionConfirmations` off says `"Could not save"` plus that confirmations may still be off and that
     invisible/direction-changing characters in a helm refusal reason are escaped (`R-07RYQ`).
   - Remove `efforts/user-experience-tweaks/switch-save-hides-reason.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count) in the PR that resolves this.

3. **Jump Settings search results to their control or group and reveal the Credentials overview when an editor is open
   (`search-result-opens-page-top.md`):**
   - Add a pure-region variant `Reveal::Region(FocusHandle, transfer::LineMeasurement)` to `editing::Reveal` in
     `crates/gui/farhelm-gui/src/settings/editing.rs` whose `show` calls **only**
     `focus::reveal_bounds(&anchor, bounds, window, cx)` (never `focus::reveal_control(&anchor, ...)` first, honoring
     `R-3ZXYP`, `R-RQADB`, and `R-MGT79` by moving no focus and scrolling directly to the measured group). Use this one
     region-reveal mechanism — setting `self.close_scroll` with `PageEnd::Top` and `Reveal::Region(anchor, bounds)`
     **after** `self.show(...)` (which clears `close_scroll`) and keeping focus in Search — for all five group results
     that take no focus (no synthetic tab stops under `R-A06TZ`, and no deferred focus moves under `R-MGT79` /
     `R-RW94D`):
     - **Grace period**, **Priority**, and **Quiet hours priority** on Notifications
       (`crates/gui/farhelm-gui/src/settings/ntfy.rs`): measure each group container with `transfer::LineMeasurement`
       and pass Notifications' **Topic** field handle (`Field::Topic`'s `TextInputState::focus_handle(cx)`, which is
       always drawn focusable even while the form loads) as the `reveal_bounds` anchor. Bounds are available on the
       first frame even before `GET /api/ntfy-alerts` answers, so opening Notifications for the first time from search
       reveals the group immediately without waiting. Do **not** add `report_entry_handle` slots or any `window.defer`
       focus handover in `SettingsDialog::render`, and do **not** call `focus::` directly from `settings/ntfy.rs`.
     - **Containers not on this helm** on Containers (`crates/gui/farhelm-gui/src/settings/containers.rs`): measure
       `"containers-leftovers"` with `transfer::LineMeasurement` and pass Containers' **Refresh**
       (`self.refresh_focus.refresh`, always drawn busy rather than disabled per `R-7P3DR`) as the `reveal_bounds`
       anchor.
     - **Cached repositories** on Checkouts (`crates/gui/farhelm-gui/src/settings/checkouts.rs`): measure the `Div`
       returned by `cached_repositories` (`checkouts::CACHE_ID` is only its heading) with `transfer::LineMeasurement`
       and pass Checkouts' default folder field handle (`checkout_fields.folder.read(cx).search_focus(cx)`, always drawn
       focusable even while loading) as the `reveal_bounds` anchor.
   - Give dedicated focus targets (replacing `Target::Top`) in `crates/gui/farhelm-gui/src/settings/search.rs` and
     `crates/gui/farhelm-gui/src/settings.rs` to:
     - **GitHub tokens** and **API endpoint tokens** on Credentials: expose `Credentials::add_focus(group)` (returning
       `Some(self.add[group.0].clone())` when the catalog is loaded and no credential editor is open) in
       `crates/gui/farhelm-gui/src/settings/credentials.rs`, observe `Credentials` from `SettingsDialog::show` to call
       `finish_handover(cx)` when the initial catalog read answers, and add `Target::CredentialGroup(_)` to
       `focus_or_wait`'s waiting list.
     - **Tensorlake SSH key** on Tensorlake: add `SshKey::search_focus(&self, cx: &App) -> Option<FocusHandle>` in
       `crates/gui/farhelm-gui/src/settings/tensorlake_ssh_key.rs` returning `create_focus` when
       `SshKeyStatus::NotCreated` and `copy_focus` when `SshKeyStatus::Ready { .. }` (keeping `create_focus` /
       `create_ssh_key_focus` unchanged for `Link::TensorlakeSshKey` under `R-9BKQW`), wired through `Tensorlake` and
       `focus_or_wait`'s waiting list.
     - **Sandboxes not on this helm** on Tensorlake: add `Sandboxes::search_focus(&self) -> Option<FocusHandle>` in
       `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs` returning `self.refresh_focus.refresh` when a
       Tensorlake API key is saved, wired through `Tensorlake` and `focus_or_wait`'s waiting list.
     - **Command** on Custom agents (`custom-agent-command`): add
       `Editor::command_focus(&self, cx: &App) -> FocusHandle` returning `self.command.focus_handle(cx)` beside
       `name_focus` in `crates/gui/farhelm-gui/src/settings/custom_agents.rs` and wire `Target::CustomAgentCommand` so
       the available Command field takes focus directly (`R-2KR14`).
   - Re-key the `ntfy::GRACE_ID` (`"push phone delay"`) and `ntfy::QUIET_PRIORITY_ID` (`QUIET_HOURS_PARTS_SYNONYMS`)
     synonym arms in `crates/gui/farhelm-gui/src/settings/search.rs` from `Target::Top` to their new targets so
     `"delay"` and `"do not disturb"` keep matching (`R-JTDBW`), and keep
     `authored_help_and_radio_options_lead_to_their_settings` passing.
   - When `open_search_target` opens `Section::Credentials` while a credential editor is open, reuse the existing
     `self.show_credential_key(cx)` (widening its visibility to `pub(super)`; calls `Credentials::reveal_key`)
     **before** `focus_or_wait` (do not add a duplicate `reveal_overview` helper) to reveal the Credentials overview
     without discarding the editor draft (showing **Resume editing credential** at the top). For **Tensorlake API key**,
     focus lands on the key input immediately; for **GitHub tokens** or **API endpoint tokens**, because the open editor
     disables **Add**, `add_focus` returns `None` and `open_search_target` shows the top of the overview (where **Resume
     editing credential** sits) with focus in Search — do **not** add separate credential-list bounds measurements.
     Ordinary sidebar clicks on Credentials when the overview has not been revealed keep showing the open editor as
     today (once `key_revealed` is set by a search reveal or failed key save, **Resume editing credential** or a refused
     editor save returns to the editor).
   - Update `R-2KR14` in `CONTRACT/settings-and-preferences.md` per `## Spec compliance`, and add tests in
     `crates/gui/farhelm-gui/src/settings/search/tests.rs` covering every newly targeted entry (including opening
     Notifications for the first time from search while the read is still in flight, revisiting Notifications after
     leaving it, empty leftover lists in a short window, and Credentials search with an open editor).
   - Remove `efforts/user-experience-tweaks/search-result-opens-page-top.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count) in the PR that resolves this.

4. **Return focus cleanly when closing a credential or recipe editor (`closing-settings-editor-loses-place.md`):**
   - Reuse the single-handle pattern already in `Recipes` (`linked: Option<(String, FocusHandle)>` with
     `link_to(name)`): do **not** maintain a per-row `HashMap<String, FocusHandle>`, do **not** track a row index, and
     do **not** mutate `self.catalog` early on Delete. Only one row is ever the return target, the list is undrawn while
     the editor replaces it, and `focus::focus_in_layer` holds a move until a frame draws its target (`R-FZ5CF`). Both
     catalogs are returned by the helm ordered by name (`ORDER BY name`), so after a delete the neighbour is the first
     listed name after the deleted one, or else the last listed name before it (within the same group for credentials).
   - Honor `R-DK175` (and `R-R42A3`, `R-60DWB`) on every platform: in `open_editor` on both `Credentials` and `Recipes`,
     record:
     - `edited: Option<String>` (the existing item's name, or `None` when opened from **Add** / **New recipe**); and
     - `opener: Option<WeakFocusHandle>` from what held focus when the editor opened (`window.focused(cx)`, matching
       `layers.rs`, falling back to `focus::focus_as_the_press_began(cx)` if the dialog container held focus), clearing
       `opener` when it matches the opened row's own `self.linked` handle (so deleting a linked row cannot aim at a
       vanished handle). On Linux clicks and keyboard opens, **Edit** holds focus (its ephemeral handle drops while the
       editor replaces the list, or matched `self.linked`), so close falls through to the row-return target below; on
       macOS clicks where a control such as **Search** held focus before the click, `opener.upgrade()` still holds
       **Search**, so closing returns focus to **Search** (`R-DK175`).
   - In `crates/gui/farhelm-gui/src/settings/credentials.rs` and
     `crates/gui/farhelm-gui/src/settings/credentials/editor.rs`:
     - Add `linked: Option<(String, FocusHandle)>` with
       `link_to(&mut self, name: &str, cx: &mut Context<Self>) -> FocusHandle` and attach `.focus(focus)` on the
       matching row's **Edit** button in `group(...)`.
     - Pass `deleted: Option<&str>` into `Credentials::close_editor` (`Some(name)` on confirmed Delete `Outcome::Done`
       in `Editor::delete`, `None` otherwise).
     - In `Credentials::close_editor`:
       - Preserve the `closing.is_some() && missed_hosts` branch unchanged (`R-FCTN5`: recover to `settings_close` so
         missed-host lines stay in view at the top of the overview).
       - Otherwise, if `opener.and_then(|handle| handle.upgrade())` is `Some(prior)` (`R-DK175`), return focus to
         `prior` via `focus::focus_after_editor_close`.
       - Otherwise, when `missed_hosts` is true on an ordinary Save (`closing.is_none() && missed_hosts`), keep today's
         move to `&self.add[group.0]` instead of the edited row or its neighbour (`R-JTP60`, `R-0GZCQ`), so those row
         targets do not scroll the delivery failure lines at the top of the overview further out of view than today.
         When **Edit** held focus before opening, this is a remaining gap against `R-DK175`, unchanged from today and
         read under `R-R42A3` (the rule is the intent, the UI is behind). It is not an exception to the rule. Say so in
         `close_editor`'s comment and in the delivery report.
       - Otherwise, pick the return target from `self.catalog` in `group` excluding `deleted`:
         - if `edited` is `Some(name)` and `name` is still listed: `link_to(&name, cx)` (that row's **Edit** button);
         - if `edited` is `Some(name)` and `name` is absent: `link_to(neighbour, cx)` where `neighbour` is the first
           listed name `> name` in `group` or else the last listed name `< name` in `group`;
         - otherwise (opened from **Add**, or `group` has no remaining rows): `&self.add[group.0]`.
       - Continue to use `focus::focus_after_editor_close` so `R-8E0C9` moved-on is honored.
   - In `crates/gui/farhelm-gui/src/settings/recipes.rs`:
     - Keep `linked: Option<(String, FocusHandle)>` and `Link::Recipe` intact.
     - In `close_editor`:
       - If `opener.and_then(|handle| handle.upgrade())` is `Some(prior)` (`R-DK175`), return focus to `prior` via
         `focus::focus_after_editor_close`.
       - Otherwise, if `edited` is `Some(name)`, look up the pushed `catalog(cx)` rows:
         - if `name` is still listed (Back, Cancel, Save — revealing the row's **Edit** button via `R-4XB1H` — or a 504
           cleanup-still-running Delete whose row stays listed): call `link_to(&name, cx)` and focus that handle;
         - if `name` is gone (Delete): pick the first listed name `> name` or else the last listed name `< name`, call
           `link_to(neighbour, cx)` and focus that handle;
         - if the catalog is empty: focus `&self.new_recipe`.
       - If `edited` is `None` (opened from **New recipe**): focus `&self.new_recipe`.
       - Continue to use `focus::focus_after_editor_close`.
   - Add tests in `crates/gui/farhelm-gui/src/settings/credential_tests.rs` and
     `crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs` / `recipe_leave_tests.rs` verifying:
     - keyboard opening of the second of multiple rows and returning focus to that row's **Edit** button on
       Back/Cancel/Save, to the neighbour row (next, or previous when deleting the last row) on Delete, and to **Add** /
       **New recipe** when opened from there or when deleting the last remaining row;
     - macOS click rule (`press_focuses_buttons = false`) with focus starting in Search: clicking **Edit** (or **Add** /
       **New recipe**) and closing returns focus to Search (`R-DK175`);
     - replacing a credential far down a long list with an ordinary Save that misses a host does **not** focus the row
       (`R-JTP60`); and
     - preserving `closing.is_some() && missed_hosts` (`R-FCTN5`). Update any existing edit-close tests that previously
       pinned **Add** / **New recipe** after closing an Edit.
   - Update comments made stale by this stack, in the PR that makes them stale (stating local rationale and citing rule
     IDs instead of restating contracts):
     - PR 1: `crates/gui/farhelm-gui/src/settings/choices.rs` (`host_failure_line`).
     - PR 2: `crates/gui/farhelm-gui/src/settings/editing.rs` (`RefusedControl`, `Reveal` and its `show`);
       `crates/gui/farhelm-gui/src/settings/ntfy.rs` (`QuietHour`); `crates/gui/farhelm-gui/src/settings/search.rs`
       (`QUIET_HOURS_PARTS_SYNONYMS`, `Target::TensorlakeSshKey`); `crates/gui/farhelm-gui/src/settings.rs`
       (`open_search_target`); `crates/gui/farhelm-gui/src/settings/credentials.rs` (`add` field, `editor`,
       `key_revealed`, `close_editor` — including the `R-DK175` / `R-R42A3` note for ordinary `missed_hosts` saves) and
       `crates/gui/farhelm-gui/src/settings/credentials/editor.rs` (Back and Cancel);
       `crates/gui/farhelm-gui/src/settings/recipes.rs` (`new_recipe`, `linked`, `link_to`, `close_editor`, module doc
       "One editor in place").
     - PR 3: `crates/gui/farhelm-gui/src/settings/ntfy.rs` (module doc "Send test is not a save", `tested_line`) and the
       docs of the two Send test tests in `crates/gui/farhelm-gui/src/settings/tests.rs`.
   - Remove `efforts/user-experience-tweaks/closing-settings-editor-loses-place.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count) in the PR that resolves this.

5. **Tell ntfy users visibly to subscribe in their ntfy app (`ntfy-setup-omits-subscribing.md`):**
   - In `crates/gui/farhelm-gui/src/settings/ntfy.rs`:
     - Add a visible, screen-reader-accessible guidance note in the **ntfy alerts** card near **Topic** (separate from
       `INTRO`, which Settings search indexes under every ntfy switch, so searching `"send ntfy"` keeps matching only
       the master switch under `R-JTDBW`): `"Install the ntfy app on your phone and subscribe to this topic."` with an
       external link button (`Role::Link`, `Tier::Link`, label `"ntfy.sh ↗"`, accessible name
       `"ntfy.sh (opens in your browser)"`, opening `"https://ntfy.sh/"` via `cx.open_url`, matching `custom-agent-docs`
       in `crates/gui/farhelm-gui/src/settings/custom_agents.rs` and `feedback-discord` in
       `crates/gui/farhelm-gui/src/feedback.rs`). Keep `TOPIC_HELP` intact (`R-P1H0N`).
     - Update `tested_line` (`crates/gui/farhelm-gui/src/settings/ntfy.rs`) so every Send test success variant states
       that the server accepted the test alert (retaining the priority and quiet-hours clauses required by `R-YAFDH`)
       and reminds the user: `"If nothing arrived, check that your ntfy app is subscribed to this topic."`.
   - Update `R-YAFDH` in `CONTRACT/notifications-alerts.md` per `## Spec compliance` (summary, detail, and
     `enforced_by`).
   - Update unit tests in `crates/gui/farhelm-gui/src/settings/ntfy.rs` and
     `crates/gui/farhelm-gui/src/settings/tests.rs` for the updated `tested_line` wording, and add a test verifying the
     visible subscription note and `ntfy.sh` external link while confirming `"send ntfy"` search behavior stays intact.
   - Update affected Notifications GUI goldens (`crates/gui/farhelm-gui/tests/goldens.txt`) if rendered Notifications
     scenes change, inspecting every changed image and publishing via `scripts/gui-goldens.py publish`.
   - Do **not** edit `website/src/content/docs/`; optionally leave a brief factual pointer note in
     `website/docs-notes.d/` noting that the website's ntfy documentation does not yet mention installing the ntfy app
     and subscribing to the topic.
   - Remove `efforts/user-experience-tweaks/ntfy-setup-omits-subscribing.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the section count) in the PR that resolves this.

6. **Remove this plan's `TODO.md` entry** in the last code PR of the stack.

## Decisions already made

- Wait for `settings-and-ntfy-ux.md` to land first (`(after settings-and-ntfy-ux.md)`), because both plans modify
  `settings.rs`, `settings/editing.rs`, `settings/recipes.rs`, `settings/ntfy.rs`, and `settings/tests.rs`.
- Keep every change strictly within the five kept findings above:
  - Do **not** touch `custom-command-refusal-misleads`, `file-types-error-names-field`, or
    `feedback-length-limit-hides-count` (all three are already resolved on `main` in `#7019` and `#7011`).
  - Do **not** implement Enter-to-save on one-line Settings fields (`settings-fields-ignore-enter` is excluded for a
    separate maintainer decision because of `R-BTDV3`, multi-field/secret forms, and `R-EN4P4` approval-card safe focus
    return).
- Run in **no-workhorse mode** (no `scode-galaxy-brain` or `scode-model-routing`).
- Use the per-PR review gate (Option 4): a single fresh-context agent on `gpt-6.3-astra` at `medium` reasoning effort
  with the full general review charter (no skill, no swarm), launched natively if available or through
  `$scode-harness-shellout`.
- Leave `efforts/user-experience-tweaks.md` untouched (ordinary code plan: leave `Status:`, direction, existing
  decisions, `## Review of settings-navigation-and-validation`, and any new TODOs to plan review, and reassess the
  effort in the delivery report).
- Never edit user-facing docs pages under `website/src/content/docs/` or screenshot specs under `scripts/docs-shots/`
  (`website/AGENTS.md`, "Regular changes do not edit docs pages").

## Implementation outline and requirement sources

### Requirement sources

- **User request and kept findings:** Resolve the five verified, unambiguous `user-experience-tweaks` findings listed in
  Goal and acceptance criteria, remove each finding file and its `efforts/user-experience-tweaks/INDEX.md` entry in the
  PR that resolves it, and remove this plan's `TODO.md` entry in the last code PR.
- **Binding repository constraints:**
  - `INTERNALS.md` (`R-STXSN`, `R-SMCM7`, `R-F64VS`)
  - `CONTRACT/global.md` (`R-0GZCQ`, `R-BN9KY`, `R-X654M`, `R-KJ5VF`)
  - `CONTRACT/settings-and-preferences.md` (`R-GP73S`, `R-2KR14`, `R-JTDBW`, `R-9BKQW`, `R-EV4ZQ`, `R-2743Q`, `R-NR1D5`,
    `R-NS0X3`, `R-MBG7X`, `R-V4FJX`, `R-32JTB`)
  - `crates/gui/farhelm-gui/src/settings/INTERNALS.md` (`R-FCTN5`, `R-6EQWQ`, `R-4ZHP5`, `R-82HQS`)
  - `CONTRACT/destructive-consent.md` (`R-1PRZX`)
  - `CONTRACT/keyboard-focus.md` (`R-DK175`, `R-R42A3`, `R-8E0C9`, `R-V4P1S`, `R-KR9GC`, `R-ZQ9X6`, `R-R6TZG`,
    `R-FSJA7`, `R-A06TZ`)
  - `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-MGT79`, `R-V4D20`, `R-FZ5CF`, `R-RW94D`, `R-60DWB`, `R-4XB1H`,
    `R-3ZXYP`, `R-RQADB`)
  - `CONTRACT/security.md` (`R-07RYQ`) and `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-BHA03`, `R-N9C6S`)
  - `CONTRACT/notifications-alerts.md` (`R-YAFDH`, `R-P1H0N`, `R-8BSR6`, `R-0FQV5`, `R-ZWP0Q`) and
    `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md` (`R-84MEN`)
  - `CONTRACT/environments-credentials.md` (`R-8C32M`, `R-RW2E7`, `R-JTP60`, `R-YX7JW`),
    `crates/gui/farhelm-gui/src/settings/credentials/INTERNALS.md` (`R-PEX44`, `R-FJKDA`), and
    `crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md` (`R-C5M7F`)
  - `CONTRACT/environments-recipes.md` (`R-VZESP`, `R-H6N07`, `R-7Y32C`, `R-KF51V`) and
    `crates/gui/farhelm-gui/src/settings/recipes/INTERNALS.md` (`R-80DKA`, `R-JS8ZS`)
  - `CONTRACT/tensorlake-hosts.md` (`R-KXZ37`, `R-DG6BQ`, `R-D3VYB`), `CONTRACT/environments-containers.md` (`R-DNXMR`),
    and `crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md` (`R-J1A8Q`)
  - `AGENTS.md`, "Tests and validation", "Conventional Commits", "Changelog fragments", and "TODO.md and FLAKES.md"
  - `.agents/spec-compliance-review.md`, "Short UI operations"
- **Planner-proposed implementation choices:**
  - Mirror `HostSettingsDialog::render`'s deferred re-application of `from` + `reveal.show` + `window.refresh()` in
    `SettingsDialog::render` so every `close_scroll` (including `reveal: None` and `PageEnd::Top`) survives focus
    recovery when leaving a departing page (kept separate from `HostSettingsDialog::render`, which always starts from
    Bottom and has no `Reveal`).
  - Generalize `choices::host_failure_line` to accept `impl Into<SharedString>` instead of duplicating a second
    host-text failure renderer for `Choice::error_id()`.
  - Use one `Reveal::Region(FocusHandle, transfer::LineMeasurement)` mechanism (calling only `focus::reveal_bounds`,
    moving no focus, anchored on an always-drawn control on the same scrolling page) for all five search groups that
    take no focus (`Grace period`, `Priority`, `Quiet hours priority`, `Containers not on this helm`,
    `Cached repositories`), eliminating any deferred focus move (`R-MGT79`) and avoiding synthetic tab stops
    (`R-A06TZ`).
  - Reuse `SettingsDialog::show_credential_key` / `Credentials::reveal_key` when search opens Credentials with an editor
    open, leaving unavailable **Add** at the top of the overview where **Resume editing credential** sits rather than
    adding separate credential-list bounds measurements.
  - Reuse the single `linked: Option<(String, FocusHandle)>` handle pattern in both `Recipes` and `Credentials` with
    name-ordered neighbour selection on Delete and `opener` capture for `R-DK175`, instead of maintaining per-row
    `HashMap`s or mutating `self.catalog` early.
  - Keep the ntfy subscription hint separate from `INTRO` so Settings search indexing for ntfy switches stays unchanged.

### PR slicing

1. **PR 1 — `01-settings-refusal-scroll-and-reasons`: Reveal refused Settings controls after focus recovery and show
   helm refusal reasons on switches and pickers**
   - `crates/gui/farhelm-gui/src/settings.rs`: update `SettingsDialog::render`'s `self.close_scroll.take()` block to
     re-apply `from` inside `window.defer` after focus recovery settles (even when `reveal` is `None`), call
     `reveal.show(window, cx)` if present, and call `window.refresh()`.
   - `crates/gui/farhelm-gui/src/settings/choices.rs`, `appearance.rs`, `terminal.rs`: generalize `host_failure_line` to
     accept `impl Into<SharedString>` (and update its stale doc comment), update `Choice::failure` (wording
     `SkipSessionConfirmations` with `!sent` as
     `"Could not save: <reason>. Confirmations may still be off for this helm."` to satisfy `R-1PRZX`), and render
     `draft.refusal()` via `host_failure_line` for every preference switch, `idle_picker`, `appearance::section`, and
     `terminal::links`.
   - `crates/gui/farhelm-gui/src/settings/INTERNALS.md`: add the new departing-page focus-recovery refusal scroll tests
     to `R-FCTN5`'s `enforced_by`.
   - `crates/gui/farhelm-gui/src/settings/tests.rs`: add departing-page focus-recovery tests for switch, ntfy bottom,
     and Tensorlake key-question close refusals; update refusal-wording tests and verify `R-07RYQ` escaping.
   - Remove `efforts/user-experience-tweaks/settings-scrolls-past-refused-save.md` and
     `efforts/user-experience-tweaks/switch-save-hides-reason.md` and update `efforts/user-experience-tweaks/INDEX.md`;
     add changelog fragment.

2. **PR 2 — `02-settings-search-targets-and-editor-focus`: Scroll Settings search results to their groups and restore
   editor-close focus cleanly**
   - `crates/gui/farhelm-gui/src/settings/editing.rs`, `ntfy.rs`, `containers.rs`, `checkouts.rs`, `credentials.rs`,
     `tensorlake.rs`, `tensorlake_ssh_key.rs`, `tensorlake_sandboxes.rs`, `custom_agents.rs`, `search.rs`,
     `settings.rs`:
     - Add `Reveal::Region(FocusHandle, transfer::LineMeasurement)` (calling only `focus::reveal_bounds`) and wire
       measured group reveals anchored on Topic (`ntfy.rs`: **Grace period**, **Priority**, **Quiet hours priority**),
       Refresh (`containers.rs`: **Containers not on this helm**), and checkout folder (`checkouts.rs`: **Cached
       repositories**), keeping focus in Search and moving no focus from `window.defer` (`R-MGT79`, `R-3ZXYP`).
     - Wire control focus targets for **GitHub tokens** and **API endpoint tokens** (`Credentials::add_focus`, observing
       `Credentials` for `finish_handover`), **Tensorlake SSH key** (`SshKey::search_focus`, preserving `create_focus`
       for `Link::TensorlakeSshKey`), **Sandboxes not on this helm** (`Sandboxes::search_focus`), and custom agent
       **Command** (`Editor::command_focus`).
     - Re-key the `GRACE_ID` and `QUIET_PRIORITY_ID` synonym arms in `settings/search.rs` to their new targets
       (`R-JTDBW`).
     - Reuse `self.show_credential_key(cx)` (widened to `pub(super)`, calling `Credentials::reveal_key`) before
       `focus_or_wait` when search opens Credentials while a credential editor is open.
   - `crates/gui/farhelm-gui/src/settings/credentials.rs`, `credentials/editor.rs`, `recipes.rs`:
     - Reuse the single `linked: Option<(String, FocusHandle)>` pattern in both `Recipes` and `Credentials`, track
       `edited: Option<String>` and `opener: Option<WeakFocusHandle>` (`R-DK175`), pass `deleted: Option<&str>` into
       `Credentials::close_editor` (without mutating `self.catalog` early), keep `settings_close` for
       `closing.is_some() && missed_hosts` (`R-FCTN5`), keep `&self.add[group.0]` for ordinary `missed_hosts`
       (`R-JTP60`; document the remaining `R-DK175` / `R-R42A3` gap in `close_editor` and the delivery report), and
       otherwise return focus to `opener` if still alive, else the edited row's **Edit** / name-ordered neighbour /
       **Add** or **New recipe** via `focus::focus_after_editor_close`.
   - Update stale comments in `settings/editing.rs`, `settings/ntfy.rs`, `settings/search.rs`, `settings.rs`,
     `settings/credentials.rs`, `settings/credentials/editor.rs`, and `settings/recipes.rs`.
   - `CONTRACT/settings-and-preferences.md`: update `R-2KR14` summary, detail, and `enforced_by` per
     `## Spec compliance`.
   - Tests in `crates/gui/farhelm-gui/src/settings/search/tests.rs`, `credential_tests.rs`, `recipe_editor_tests.rs`,
     and `recipe_leave_tests.rs` (including first-visit and revisit Notifications search, empty leftover lists in a
     short window, Credentials search with an open editor, macOS click focus return to Search under `R-DK175`, and
     ordinary `missed_hosts` save staying off the edited row under `R-JTP60`).
   - Remove `efforts/user-experience-tweaks/search-result-opens-page-top.md` and
     `efforts/user-experience-tweaks/closing-settings-editor-loses-place.md` and update
     `efforts/user-experience-tweaks/INDEX.md`; add changelog fragment.

3. **PR 3 — `03-ntfy-subscribe-guidance`: Add visible ntfy app subscription guidance and clarify Send test success**
   - `crates/gui/farhelm-gui/src/settings/ntfy.rs`: add the visible subscription line and `ntfy.sh ↗` external link near
     Topic (outside `INTRO`), keeping `TOPIC_HELP` intact; update `tested_line` across all four variants to say the
     server accepted the test alert and to check that the ntfy app is subscribed to this topic if nothing arrived;
     update stale comments in the module doc and `tested_line`.
   - `CONTRACT/notifications-alerts.md`: update `R-YAFDH` summary, detail, and `enforced_by` per `## Spec compliance`.
   - Tests in `crates/gui/farhelm-gui/src/settings/ntfy.rs` and `crates/gui/farhelm-gui/src/settings/tests.rs`
     (including updating the docs of the two Send test tests); update affected Notifications GUI goldens if rendered
     scenes change.
   - Optional brief factual pointer note in `website/docs-notes.d/` (never edit `website/src/content/docs/`).
   - Remove `efforts/user-experience-tweaks/ntfy-setup-omits-subscribing.md` and update
     `efforts/user-experience-tweaks/INDEX.md`; remove this plan's `TODO.md` entry; add changelog fragment.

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
state store, synthetic focus stops for non-focusable headings, per-row focus-handle maps, or duplicate scroll/failure
mechanisms for something the repository already has can signal such a departure, and so can a generalization the outline
did not plan. A close reuse-versus-duplication call within agreed scope is a routine fork: decide it after the
reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its
necessity before another repair round. Give any sub-agents bounded units within the outline; unapproved new mechanisms
are outside their task.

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
in the directory `cargo xtask records path plan/settings-navigation-and-validation` prints
(`plans/.agents/outside-files.md`, "Files outside the repository"; never create a working log beside the checkout). If
`log.md` already exists, read it in full and resume where the previous session left off — cross-checking the log against
VCS state and GitHub's open `plan/settings-navigation-and-validation/*` PRs (per `plans/.agents/executing.md`,
"Executing one plan", step 7) — rather than starting over. If it does not exist, this is a fresh start.

## Execution mode

Run in **no-workhorse mode**. Do not send any unit of your own decomposition to a weaker model or a lower effort than
your own, and do **not** invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If
`scode-galaxy-brain` is already active when the run starts, this explicit no-workhorse choice is the user's instruction
to stop it.

Same-model sub-agents at your own model and effort are allowed whenever they are likely to finish the work sooner
without costing quality (you may run concurrent writers in separate worktrees or jj workspaces and merge results back,
while keeping ownership of the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, Blocked-question and report cold reads, the whole-stack
spec-compliance review (step 11, at your own model and effort), and the holistic user-facing text review
(`gemini-4-neon` at `high` effort via Antigravity at step 11) — as well as the per-PR review gate below (`gpt-6.3-astra`
at `medium` reasoning effort, no skill) and any scope reassessment review (at your own model and effort), are exempt
from no-delegation limits and are never routed through `scode-galaxy-brain`. When a demanded reviewer model is not
available as a native sub-agent type, launch it through `$scode-harness-shellout`.

## PR discipline

Build the work as a linear stack of draft PRs using the `jjstack` skill:

- Bookmarks: `plan/settings-navigation-and-validation/<nn>-<short-name>` (`01-settings-refusal-scroll-and-reasons`,
  `02-settings-search-targets-and-editor-focus`, `03-ntfy-subscribe-guidance`).
- Base: `main@origin` on a fresh start, or the plan's own open `plan/settings-navigation-and-validation/*` PRs on resume
  (set up once at step 6 of `plans/.agents/executing.md`, "Executing one plan"). Never stack on another plan's PRs and
  never rebase onto `main@origin` mid-stack or before delivery.
- Keep every PR a draft; never mark ready and never merge.
- Restructure an earlier PR in place rather than stacking a fixup PR on top if review or testing finds a defect in it.
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" for commit messages and PR titles, and `AGENTS.md`, "Changelog fragments"
  for adding a fragment under `releasing/changelog.d/` in every user-facing PR.

## Review gate

Before finishing each PR in the stack, delegate a fresh-context review of that PR's changes to a **single fresh-context
agent on `gpt-6.3-astra` at `medium` reasoning effort** with no skill (Option 4; launched natively if available,
otherwise through `$scode-harness-shellout` — never a review swarm). Supply the checkout root, the commit range or
bookmark to review, the relevant acceptance criteria from this goal, and a private findings file in your scratch
directory, with this charter:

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

- **Status file:** `farhelm-plan-settings-navigation-and-validation-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files"), never inside the
  `plan/settings-navigation-and-validation` record directory.
- **Watched paths** (each passed to `sample` as `--path`): the root of the executing checkout, the home directory, the
  system temporary directory, the directory holding the status file, your own scratch directory, and any worktree or
  build directory you later create on another filesystem (restart the sampler with it added). Interval: 60 seconds, with
  the script's default alert levels (filesystem under 5 GiB free, or under a quarter of its size for one smaller than 20
  GiB, or under 10% free while under 20 GiB; memory including any cgroup limit under 10% available while under 4 GiB).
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

Depends on `settings-and-ntfy-ux.md` landing on `main` first (`(after settings-and-ntfy-ux.md)`).

## Done criterion

Every PR in the linear stack exists as an open draft PR and has passed its per-PR `gpt-6.3-astra` `medium` review gate,
all five kept findings have been removed from `efforts/user-experience-tweaks/` and
`efforts/user-experience-tweaks/INDEX.md`, this plan's `TODO.md` entry has been removed in the last code PR, and any
`## Decisions` entry is satisfied.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/settings.rs crates/gui/farhelm-gui/src/settings/editing.rs crates/gui/farhelm-gui/src/settings/choices.rs crates/gui/farhelm-gui/src/settings/appearance.rs crates/gui/farhelm-gui/src/settings/terminal.rs crates/gui/farhelm-gui/src/settings/search.rs crates/gui/farhelm-gui/src/settings/ntfy.rs crates/gui/farhelm-gui/src/settings/credentials.rs crates/gui/farhelm-gui/src/settings/credentials/editor.rs crates/gui/farhelm-gui/src/settings/recipes.rs crates/gui/farhelm-gui/src/settings/tensorlake.rs crates/gui/farhelm-gui/src/settings/tensorlake_ssh_key.rs crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs crates/gui/farhelm-gui/src/settings/containers.rs crates/gui/farhelm-gui/src/settings/custom_agents.rs crates/gui/farhelm-gui/src/settings/checkouts.rs crates/gui/farhelm-gui/src/settings/INTERNALS.md CONTRACT/settings-and-preferences.md CONTRACT/notifications-alerts.md`
- `python3 -B scripts/spec-for --part settings-and-preferences`
- `python3 -B scripts/spec-for --part keyboard-focus`
- `python3 -B scripts/spec-for --part notifications-alerts`
- `python3 -B scripts/spec-for --part environments-credentials`
- `python3 -B scripts/spec-for --part environments-recipes`
- `python3 -B scripts/spec-for --part tensorlake-hosts`
- `python3 -B scripts/spec-for --part environments-containers`
- `python3 -B scripts/spec-for --part destructive-consent`
- `python3 -B scripts/spec-for --part checkouts`
- `python3 -B scripts/spec-for --part harness-custom`

### Must honor

- `R-0GZCQ`, `R-BN9KY`, `R-X654M`, `R-KJ5VF` (`CONTRACT/global.md`): Every failed operation surfaces a concrete,
  actionable error without closing as if it succeeded; helm/host text stays untrusted and redacted without discarding
  evidence; no new outbound app connection is added (`ntfy.sh ↗` opens the browser on click); controls acting on the
  same target share state (`Link::Recipe` and editor close share one **Edit** handle).
- `R-STXSN`, `R-SMCM7`, `R-F64VS` (`INTERNALS.md`): Product parts govern and are updated with the behavior; no confirmed
  decision in `spec-lore/` is contradicted.
- `R-GP73S` (`CONTRACT/settings-and-preferences.md`): Immediate-save Settings switches, idle auto-suspend, color theme,
  and terminal link clicks revert to the stored value and show an adjacent error when the newest save fails.
- `R-1PRZX` (`CONTRACT/destructive-consent.md`): Turning the session-confirmation opt-out off restores confirmations
  only once saved; a refused save keeps them skipped, says beside the switch that saving failed and confirmations may
  still be off, and keeps Settings open on a waiting close.
- `R-07RYQ` (`CONTRACT/security.md`), `R-BHA03`, `R-N9C6S` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Every
  helm-supplied refusal reason reaches the screen and assistive technology escaped once through `HostText` /
  `HostSentence` (`choices::host_failure_line`).
- `R-FCTN5`, `R-6EQWQ`, `R-4ZHP5`, `R-82HQS` (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`) and `R-NR1D5`,
  `R-NS0X3`, `R-MBG7X` (`CONTRACT/settings-and-preferences.md`): Refusals and questions that stop a close (or a page
  Save / red-marked section click from `settings-and-ntfy-ux.md`) scroll the refused control or question into view after
  focus recovery settles when the user waited, while `closing.is_some() && missed_hosts` continues to leave focus out of
  the page so missed-host lines remain visible at the top of Credentials.
- `R-JTP60` (`CONTRACT/environments-credentials.md`): Delivery failures stay visible on the Credentials overview — for
  an ordinary Save that missed hosts too, keeping focus on **Add** (or the surviving `opener`) rather than scrolling
  down to the edited row.
- `R-MGT79`, `R-V4D20`, `R-FZ5CF`, `R-RW94D`, `R-60DWB`, `R-4XB1H`, `R-3ZXYP`, `R-RQADB`
  (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`): Never defer a focus move with `window.defer` or schedule a focus
  move on a frame from area code; route in-dialog moves through `focus::focus_in_layer`; reveal measured regions through
  `focus::reveal_bounds` using a control that is always drawn in the same scrolling page without moving focus or
  revealing the anchor first; remember that a focus move (`R-4XB1H`) scrolls only the focused control itself into view.
- `R-DK175`, `R-R42A3`, `R-8E0C9`, `R-V4P1S`, `R-KR9GC`, `R-ZQ9X6`, `R-R6TZG`, `R-FSJA7`, `R-A06TZ`
  (`CONTRACT/keyboard-focus.md`): Closing an editor returns focus to the control that held it before opening (including
  after a macOS click when a control such as Search held focus); if that control is gone, focus goes to the edited row's
  **Edit**, its neighbour after Delete, or **Add** / **New recipe** (an ordinary credential Save that missed hosts still
  goes to **Add**, a known gap under `R-R42A3`). Honor moved-on before any deferred move, keep assistive labels
  accurate, and add no synthetic tab stops.
- `R-JTDBW` (`CONTRACT/settings-and-preferences.md`): Keep the new ntfy subscription guidance outside `INTRO` so
  Settings search matches for `"send ntfy"` and other switch queries do not regress, and re-key the `GRACE_ID` and
  `QUIET_PRIORITY_ID` synonym arms to their new targets.
- `R-9BKQW` (`CONTRACT/settings-and-preferences.md`), `R-KXZ37`, `R-DG6BQ` (`CONTRACT/tensorlake-hosts.md`), `R-DNXMR`
  (`CONTRACT/environments-containers.md`), and `R-J1A8Q` (`crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md`):
  Keep `Link::TensorlakeSshKey`, `Link::Recipe`, and leftover list controls and layouts intact.
- `R-P1H0N`, `R-8BSR6`, `R-84MEN` (`CONTRACT/notifications-alerts.md`,
  `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md`): Keep `TOPIC_HELP`'s topic-privacy warning visible and keep
  Blocked agents and ntfy alerts as one form with one Save.
- `R-RW2E7` (`CONTRACT/environments-credentials.md`), `R-PEX44`, `R-FJKDA`
  (`crates/gui/farhelm-gui/src/settings/credentials/INTERNALS.md`), `R-C5M7F`
  (`crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md`), and `R-VZESP`, `R-H6N07`, `R-KF51V`, `R-80DKA`,
  `R-JS8ZS` (`CONTRACT/environments-recipes.md`, `crates/gui/farhelm-gui/src/settings/recipes/INTERNALS.md`): Preserve
  credential and recipe editor lifecycles, in-place opening, and unsaved-changes behavior.
- `R-EV4ZQ`, `R-V4FJX`, `R-32JTB` (`CONTRACT/settings-and-preferences.md`): Keep drafts across section switches and add
  no new asynchronous flows to Settings.

### Must change

All spec edits below follow directly from settled behavior and none meets `.agents/spec-compliance-review.md`, "Rules
that need the maintainer" (no security-critical rule change, no fundamental cross-cutting principle change, and no
genuine product ambiguity).

- **`R-2KR14`** (`CONTRACT/settings-and-preferences.md`) — PR 2 (**follows directly from settled behavior**):
  - Current summary: "A click or Enter on a search result opens it and reveals its control, or the top of its section
    for a choice group, a help entry or a control that is unavailable at that moment (result cards and marking in
    detail)."
  - Proposed summary: "A click or Enter on a search result opens it and reveals its control or group. A help entry, a
    group or list that starts its page, or a control that is unavailable at that moment shows the top of its section
    (focus, an open credential editor, result cards and marking in detail)."
  - Proposed detail (replacing the paragraph starting `"A control that is unavailable"` and keeping the cards
    paragraph):
    > A result for a control moves focus to it. Some results are for a group: **Grace period**, **Priority**, **Quiet
    > hours priority**, **Containers not on this helm** and **Cached repositories**. Those scroll the group into view
    > and leave focus in the search field. A credential list moves focus to its **Add**.
    >
    > Choosing a Credentials result while a credential editor is open shows the overview and keeps the draft; **Resume
    > editing credential** sits at the top to go back to it. Because the open editor makes **Add** unavailable, choosing
    > a credential list then shows the top of the overview with focus in the search field.
    >
    > A help entry, and a group or page-level list drawn first on its page (**Sounds**, **Color theme**, the
    > **Terminal** link choice, **Recipes** and **Container hosts**), show the top of the section with focus in the
    > search field. So does a control that is unavailable or still loading (including **Sandboxes not on this helm**
    > without a saved Tensorlake key). If that control becomes available before the user does anything else (R-8E0C9),
    > it then takes focus.
  - Add the new search target tests to `enforced_by`.
- **`R-YAFDH`** (`CONTRACT/notifications-alerts.md`) — PR 3 (**follows directly from settled behavior**):
  - Current summary: "**Send test** uses the saved configuration even while disabled, reports inline, and goes at the
    priority alerts would have now (quiet-hours details in detail)."
  - Proposed summary: "**Send test** uses the saved configuration even while disabled, reports inline, says that success
    means only that the ntfy server accepted the test, and goes at the priority alerts would have now. A success and the
    ntfy alerts card itself both tell the user to subscribe to the topic in the ntfy app (quiet-hours details in
    detail)."
  - Proposed detail addition at the end of `R-YAFDH`:
    > A success says that the ntfy server accepted the test, and to check that the ntfy app is subscribed to the topic
    > if nothing arrived. The ntfy alerts card itself says to install the ntfy app and subscribe to the topic.
  - Add the new subscription-note test and updated `tested_line` tests to `enforced_by`.
- **`R-FCTN5`** (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`) — PR 1 (**follows directly from settled behavior**;
  `enforced_by` update only):
  - Current summary/detail: unchanged.
  - Proposed change: add the new departing-page focus-recovery refusal scroll tests in `settings/tests.rs` to
    `enforced_by`.

### Concern checklist

- **`R-3BX7G` (supervisor wire):** No — GUI-only Settings changes; no helm–supervisor wire messages, framing, hello,
  grid, direct-agent stream, or stored launch changes.
- **`R-6D400` (terminal and agent host wire):** No — no terminal or agent host wire, tag, hello, adoption/replay, or
  checkpoint changes.
- **`R-RDJKN` (release site and web):** No — no fetch from `get.farhelm.io`, `farhelm.io`, or the feedback endpoint
  changes (the `ntfy.sh ↗` link opens the user's browser on an explicit click, not an app fetch).
- **`R-ZM4W8` (persisted state):** No — no database schema, file format, state-directory layout, or default changes.
- **`R-QMPWJ` (running sessions):** No — no running-session or conversation-resume path changes.
- **`R-C5698` (installer and updater layout):** No — no installer, updater, Mac bundle, or release-site changes.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Wire/protocol/persisted format/default/snapshot fixtures: No. (Rendered GUI screenshot goldens in
    `crates/gui/farhelm-gui/tests/goldens.txt` are updated and inspected if touched Settings scenes change.)
  - Restart survival / running sessions after update: No.
  - Installer/updater layout / Mac bundle / release site: No.
  - Agent CLI surface / terminal visibility: No.
  - Outbound connection / credential flow / trust decision / destructive action: **Yes (narrow)** — touches
    `settings/credentials.rs` focus restoration on editor close/delete and `settings/choices.rs` refusal rendering for
    `SkipSessionConfirmations`. Opened `CONTRACT/security.md` (`R-07RYQ`), `CONTRACT/destructive-consent.md`
    (`R-1PRZX`), `CONTRACT/environments-credentials.md` (`R-RW2E7`, `R-JTP60`), and
    `crates/gui/farhelm-gui/src/settings/credentials/INTERNALS.md` (`R-PEX44`). No credential storage, secret exposure,
    consent guard, or outbound connection changes; every helm refusal string passes through `HostText` / `HostSentence`
    (`R-07RYQ`, `R-BHA03`), `SkipSessionConfirmations` keeps its `R-1PRZX` warning, ordinary `missed_hosts` saves keep
    `R-JTP60` intact, and `closing.is_some() && missed_hosts` keeps `R-FCTN5` intact.
  - Per-harness or per-provider branching outside `AGENTS.md`, "Code rules": No.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - Immediate Settings switches, auto-suspend, color theme, and terminal link clicks keep their existing synchronous
    draft/preference-key locking and add no new overlap machinery; they only display the helm's refusal reason already
    received.
  - Credential and recipe editor closes keep `R-PEX44` and `R-H6N07` modal/busy locks during saves and deletes and only
    pick a better return focus handle once the close settles.
  - Refusal scrolling, Settings search navigation, and ntfy card guidance/link are synchronous local UI updates (or
    reuse the existing `finish_handover` wait for reads already in flight, yielding once the user moves on).

### Execution-time spec review

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11 (never per PR), and govern any follow-up fixes under `.agents/spec-compliance-review.md`, "Repeating a review".
Any unlisted rule change discovered during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer" is a block (`plans/.agents/executing.md`, "Executing one plan", step 10). Verified local text
and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
