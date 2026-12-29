# Polish quick switcher, macOS title band, waiting notices, and session pane wording

**Estimated executor effort:** Medium — six localized GUI wording and interaction fixes across three PRs in
`farhelm-gui`, all reusing existing helpers (`window.titlebar_double_click`, `text_ellipsis_start`,
`WaitingAlertSupport` coverage formatting, `stop::program_word`, and `session_list::open_host`), with targeted unit and
GPUI window tests, three manifest updates, and routine spec updates.

## Checkout verification

This goal runs inside the checkout the executing session runs in, identified by its GitHub repository `scode/farhelm`
(never by path). The checkout is the nearest Git worktree or Jujutsu workspace containing the current working directory
(a `.git` file counts as well as a `.git` or `.jj` directory; never fall back to an enclosing checkout if the nearest
one fails).

Before doing anything else — including starting the resume protocol or writing any file — verify that at least one
remote of that nearest checkout points at `scode/farhelm` (comparing host, owner, and repository name; SSH and HTTPS
URLs both match, with or without `.git`). If it does not match, stop immediately, write nothing (not even a log), and
report that this goal must start from a checkout of `scode/farhelm`.

Every repository file path in this goal is relative to the root of the checkout the executing session runs in.

## Dependencies

Wait for these plans to land on `main` before starting:

- `shared-control-feedback.md` (`session_pane/header.rs`)
- `session-list-nav-switcher.md` (`quick_switcher.rs`, `filters.rs`, `menu.rs`, `header.rs`, `card.rs`, `R-KBCWJ`)
- `session-errors-and-retry.md` (`session_pane/unavailable.rs`, `session_pane/header.rs`, `session_pane/card.rs`,
  `R-08DR0`)
- `launcher-recents-and-waits.md` (`launcher/search.rs`, `session_list/menu.rs`)
- `host-ssh-error-clarity.md` (`hosts/identity/phase.rs`, `session_pane/unavailable.rs`, `R-08DR0`)
- `sandbox-environment-errors.md` (`hosts/identity/phase.rs`, `session_pane/unavailable.rs`)
- `settings-and-ntfy-ux.md` (`settings/ntfy.rs`)
- `supervisor-launch-errors.md` (`session_list/restart.rs`, `session_list/delete.rs`, `session_pane/header.rs`,
  `session_pane/card.rs`)

## Goal and acceptance criteria

Resolve six verified findings from `efforts/user-experience-tweaks/` across a linear stack of three draft PRs in the
checkout the executing session runs in:

1. **Distinguish empty catalog and no-match states in quick switcher and launcher `tl:` search
   (`empty-switcher-blames-the-search.md` — PR 1):**
   - Keep `templates::rows::rows` returning `Result<Vec<Row>, HostSentence>` unchanged (templates arrive in the initial
     UI channel snapshot alongside preferences before either surface can open, and failed reads already arrive as
     `Unavailable`, so do not add a dead loading state or change callers in `templates/` or `launcher/view/search/`).
   - In `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs`:
     - In `Mode::Sessions`, when `Read::Loaded(list)` has no matching rows, show `"No sessions yet"` when
       `list.sessions.is_empty() && !list.truncated`, and `"No sessions match"` otherwise — including when the listing
       is truncated or when sessions exist but none matched the query (`R-W4RZH`, `R-JM7BE`).
     - In `Mode::Templates` (Cmd+J / Ctrl+Shift+J) and in `tl:` template search within `Mode::Sessions`, when
       `Ok(templates)` is empty, check `template_rows::rows("", cx).is_ok_and(|all| all.is_empty())` to distinguish an
       empty catalog (`"No templates yet"`) from an unmatched filter (`"No templates match"`).
     - When the template catalog is empty (in `Mode::Templates` or `tl:`), show a quiet **Open Templates** link button
       (`Tier::Link`, with hover text such as `"Open Templates to create a template"` per `R-4J7VJ`) below
       `"No templates yet"` that closes the switcher and opens the Templates dialog via
       `crate::templates::dialog::open(ReturnTo::Opener, None, &Mark::take(cx), window, cx)`. Keep focus starting in the
       search field (`R-WTM2M`, `R-2F5EB`) and keep Enter doing nothing when nothing is chosen (`R-MVFNJ`).
     - Update the "Templates" bullet in `session_list/quick_switcher.rs` module docs so it describes both no-match and
       empty-catalog states with **Open Templates** (`R-WWYEG`).
   - In `crates/gui/farhelm-gui/src/launcher/search.rs`:
     - In `empty_message`, add a `Scope::Templates` arm when `inputs.templates` is `Ok([])` returning
       `("No templates yet", false)` (ordinary non-warning text per `R-QXVGM`), while keeping
       `("No template matches", true)` when templates exist but none matched the query.
     - Update the existing `tl:nope` test fixture in `launcher/search_tests.rs` so it supplies at least one template for
       the no-match assertion, and add an empty-catalog test case.
   - Update `R-PZ31S` in `CONTRACT/launcher-composer.md` (both summary and detail, plus `enforced_by`) and `R-WWYEG` in
     `CONTRACT/desktop-chrome-and-ui.md` (adding complete-listing empty-session, empty-template, and **Open Templates**
     guarantees and `enforced_by`).
   - Add tests in `session_list/quick_switcher/tests.rs` (including a cut empty reply marked `truncated` verifying
     `"No sessions yet"` is absent), `session_list/quick_switcher/template_list_tests.rs`, and
     `launcher/search_tests.rs`.
   - Remove `efforts/user-experience-tweaks/empty-switcher-blames-the-search.md` and its `INDEX.md` entry (updating the
     section count) in PR 1.

2. **Cut quick switcher folders at the start and show host and full path on hover (`switcher-cuts-folder-at-its-end.md`
   — PR 1):**
   - In `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs` (`result_row`), render the abbreviated directory
     element with `.flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis_start()` (matching the
     sidebar row in `session_list/row.rs`) instead of `.min_w_0().truncate()`, so the end of long paths stays visible
     while preserving match highlights (`R-5Z8ZW`).
   - In `result_help`, include the host name (`environment::host_name(row, collections)`) and the full, unabbreviated
     working directory (`row.info.cwd` escaped via `HostText::from_host`) alongside Agent, Status, Age, and
     `"Open this session"`, preserving host-text isolation (`R-07RYQ`).
   - Update `R-KBCWJ` in `CONTRACT/desktop-chrome-and-ui.md` (applying on top of `session-list-nav-switcher.md`'s landed
     `enforced_by` without restoring any test it moved out) to record start-ellipsis truncation and host + full
     directory in hover help.
   - Add tests in `session_list/quick_switcher/tests.rs` verifying start-ellipsis styling and that hover help shows the
     host name and full unabbreviated directory (with control/bidi characters escaped).
   - Remove `efforts/user-experience-tweaks/switcher-cuts-folder-at-its-end.md` and its `INDEX.md` entry (updating the
     section count) in PR 1.

3. **Respect macOS's title-bar double-click setting on the macOS title band (`title-double-click-ignores-mac-setting.md`
   — PR 1):**
   - In `crates/gui/farhelm-gui/src/desktop/title_band.rs` (`act`), call `window.titlebar_double_click()` for macOS
     title-band rows (`row != Row::LinuxTitleBar`), honoring macOS's "Double-click a window's title bar to" setting
     (Zoom, Fill, Minimize, or Do Nothing, implemented in `vendor/gpui_platform_macos/src/window.rs`), while keeping
     `window.zoom_window()` for `Row::LinuxTitleBar`.
   - Update comments in `desktop/title_band.rs` (module docs and `PressAction` / `act` docs, citing `R-N25GD` and
     `R-656ZK`). Leave the assertions and test names in `desktop/tests.rs` alone (those tests assert
     `PressAction::Zoom`, which stays); update only the doc comment that quotes `R-N25GD`, to
     `"a single click without movement never acts"`.
   - Update `R-N25GD` in `CONTRACT/desktop-chrome-and-ui.md` and `R-656ZK` in
     `crates/gui/farhelm-gui/src/desktop/CONTRACT.md`.
   - Remove `efforts/user-experience-tweaks/title-double-click-ignores-mac-setting.md` and its `INDEX.md` entry
     (updating the section count) in PR 1.

4. **Call plain command sessions "command" without mentioning a conversation (`command-sessions-called-agents.md` — PR
   2):**
   - Add one shared helper `pub(crate) fn is_plain_command(row: &SessionRow) -> bool` in
     `crates/gui/farhelm-gui/src/session_list/stop.rs` defined as
     `row.info.launch.launch_kind() == LaunchKind::Command && row.info.launch.agent_type().is_none()`. It reads only
     whether the launch is a `Command` with no declared agent type and never compares `agent_kind` (`R-48XTJ`).
   - Update `stop::program_word` (returning `"shell"`, `"command"`, or `"agent"`), `stop::menu_help`,
     `stop::work_warning`, and `stop::bulk_consequence` in `crates/gui/farhelm-gui/src/session_list/stop.rs` so plain
     command sessions are called `"command"`, without changing `work_at_risk`, `asks`, or `guard` (`R-94YRK`, `R-9BG71`,
     `R-CR7XB`). Verify `delete::deleted_program` (`session_list/delete.rs`) picks up `"command"` through
     `stop::program_word`, and update `delete::in_flight` to show `"Stopping command…"` for plain command sessions.
   - Leave the shared warnings worded for every session unchanged — `stop::cleanup_paragraphs` (`R-A4QZ1`) and
     `delete::Warning::consequence` (`R-HTBMC`) — and leave agent approval cards on `"the main program"` (`R-C5WEG`,
     `R-WEFWM`).
   - Update `replace::menu_help` and `replace::replaced_program` in `crates/gui/farhelm-gui/src/session_list/replace.rs`
     so plain command sessions speak of `"the command"` and never mention a `"conversation"` or `"fresh conversation"`.
     Reuse the existing shell branch in `replaced_program` by feeding `stop::program_word(row)` into it and returning
     `String` (for `row.info.launch.is_shell() || stop::is_plain_command(row)`) instead of duplicating the 5-arm status
     match, while keeping `shows_agent_ended`, `may_run_after_error`, and `delete::guard` intact. Update the stale
     comment above `replaced_program` that says "Always warn about losing the conversation".
   - Update `restart::offer_clause` in `crates/gui/farhelm-gui/src/session_list/restart.rs` so
     `RestartOffer::NoConversationReporting` on a plain command reads
     `"Farhelm can't resume this command, so Replace starts it over"` (never claiming the command has no conversation,
     since a command launch without a declared agent type can still run an agent whose conversation Farhelm cannot track
     or resume, `R-RH97X`, `R-G0SAA`).
   - Use `stop::is_plain_command(row)` across the other GUI surfaces that choose between `"shell"` and `"agent"` wording
     for a session (`R-KJ5VF`):
     - `crates/gui/farhelm-gui/src/session_list/menu.rs`: Replace description (`"Fresh command, same settings"`) and
       Stop description when `environment.is_none()` (`"Ends the command and its processes, and closes terminal tabs"`).
     - `crates/gui/farhelm-gui/src/session_pane/header.rs`: Replace menu `plain_description`
       (`"Start a fresh command with the same settings"`) and `summary` (`"Start a fresh command"`).
     - `crates/gui/farhelm-gui/src/session_pane/card.rs`: `SessionStatus::Interrupted` lead
       (`"A host reboot or a Farhelm update ended this session's command"`). Leave `is_shell()` checks that govern
       behavior (`stop::work_at_risk`, `permission.rs`, `terminal/`, `voice/`, `launcher/entry.rs`) unchanged.
   - Keep command launches that declare an agent type (`launch.agent_type().is_some()`, built-in or custom) on the
     existing agent wording (`R-Z3TQ4`, `R-RH97X`).
   - Update `R-94YRK` in `CONTRACT/sessions-lifecycle.md`, `R-6PA0Z` in `CONTRACT/session-creation.md` (with the new
     plain-command tests and `approvals/model_tests.rs::stop_and_delete_cards_describe_the_target_program` in
     `enforced_by`), and `R-GDF5Z`'s detail in `CONTRACT/sessions-delete.md` (adding `"command"` to Delete's progress
     wording), and add `"R-6PA0Z"` to `implements_rules` in `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`.
   - Add tests in `session_list/stop.rs` (plain command, declared built-in agent, declared custom agent, and legacy
     session), `session_list/replace.rs`, `session_list/restart.rs`, `session_list/delete.rs`,
     `session_list/lifecycle_tests.rs` (or `menu.rs` tests), `session_pane/header_tests.rs`, and
     `session_pane/card_tests.rs`, including coverage verifying that no Stop, Replace, Delete, menu, header, or
     interrupted-card text for a plain command contains `"agent"` or `"conversation"`, apart from the warnings worded
     for every session (the background-jobs sentence `R-A4QZ1` requires and Delete's override warnings under `R-HTBMC`),
     which stay as they are, with a command declaring an agent type as the contrasting case.
   - Remove `efforts/user-experience-tweaks/command-sessions-called-agents.md` and its `INDEX.md` entry (updating the
     section count) in PR 2.

5. **State waiting-detection limits under the Session waiting sound and empty Waiting filter
   (`waiting-limits-named-only-under-ntfy.md` — PR 2):**
   - In `crates/gui/farhelm-gui/src/settings/ntfy.rs`, split `waiting_agents()` into a shared coverage-sentence helper
     iterating `LaunchHarness::BUILT_INS` and `AgentKind::waiting_alert_support()` (`R-48XTJ`, `R-GY219`, preserving the
     folder-trust-only qualification for Antigravity (TUI) per `R-E7RV8`) plus surface-specific endings for:
     - `ntfy::waiting_agents()` (existing ntfy waiting switch wording, unchanged, pointing blocked-report alerts to the
       separate `"Agent is blocked"` switch per `R-0880Z`);
     - `ntfy::waiting_sound_help()` for `Choice::SoundWaiting`, combining the bell description with the generated
       coverage sentences and noting that other agents ring this bell only when they report being blocked (`R-ZXCRA`,
       without referencing the ntfy-only `"Agent is blocked"` switch);
     - `ntfy::waiting_filter_note()` for the empty Waiting filter, stating which built-in agents Farhelm detects
       automatically and that other agents appear here only when they report being blocked.
   - Re-export `waiting_filter_note` from `crates/gui/farhelm-gui/src/settings.rs` as `pub(crate)`, add
     `"crates/gui/farhelm-gui/src/settings/ntfy"` to `depends` in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`,
     and add `"R-S7722"` to `implements_rules` in `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md`.
   - In `crates/gui/farhelm-gui/src/settings/choices.rs`:
     - Draw `ntfy::waiting_sound_help()` as the displayed help under `Choice::SoundWaiting` in `choices::group`
       (Settings → Notifications → Sounds), while keeping `Choice::SoundWaiting.tooltip()` and
       `Choice::SoundWaiting.help(shown)` static so `settings/search.rs` (`Entry::choice`) stays untouched, never
       indexes dynamically listed built-in agent names under Notifications, and keeps `waiting_search_synonyms()` on
       `Target::NtfySwitch(ntfy::Switch::Waiting)` alone (`R-JTDBW` stays unchanged and
       `folder_trust_finds_the_waiting_alert_before_agent_settings` keeps passing).
     - Update the doc comment on `Choice::help` to note the Session waiting sound exception and that Settings search
       still indexes the static text (`R-JTDBW`).
   - In `crates/gui/farhelm-gui/src/session_list/filters.rs` (`empty_state`), when rendering a complete
     `Empty::Filtered(Query { status: Status::Waiting, .. })` listing, keep the existing primary sentence
     (`"No waiting sessions."` / `"No waiting sessions on <host>."`, `R-S7722`) and add
     `crate::settings::waiting_filter_note()` in quiet secondary text (`Role::Label`, matching accessible text) below it
     and above the clear links. Keep `Empty::Cut` returning early with only `CUT_SENTENCE` (`R-W4RZH`). Do not add new
     helm queries or wire fields to inspect hidden non-waiting sessions.
   - Update `R-GY219` in `CONTRACT/notifications-alerts.md` (both summary and detail, distinguishing `R-ZXCRA` for the
     waiting sound from `R-0880Z` for the separate **Agent is blocked** ntfy switch, and updating `enforced_by`) and
     `R-S7722` in `CONTRACT/session-list.md` (scoping the waiting-coverage note to complete Waiting listings while
     preserving `R-W4RZH` for truncated listings).
   - Add tests in `settings/ntfy.rs`, `settings/tests.rs` (verifying `Choice::SoundWaiting` renders the generated
     coverage and blocked-report note without referencing `"Agent is blocked"`), `settings/search/tests.rs` (verifying
     `R-JTDBW` continues to exclude generated agent names from `settings-sound-waiting` search matches), and
     `session_list/filters/tests.rs` (covering both complete and truncated empty Waiting filters).
   - Remove `efforts/user-experience-tweaks/waiting-limits-named-only-under-ntfy.md` and its `INDEX.md` entry (updating
     the section count) in PR 2.

6. **Add an Open Hosts button on the unavailable card and name Hosts in card remedies
   (`session-card-names-absent-controls.md` — PR 3):**
   - In `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`:
     - Ensure every `remedy` sentence (including `duplicate_remedy`) that directs the user to a control in Hosts
       explicitly names **Hosts** (e.g. `"from this host's menu in Hosts"` / `"then choose Retry in Hosts"`), covering
       `IdentityMismatch`, `IdentityUnverified` (when a destination edit or provider delete is offered), `Duplicate`
       (when `duplicate_remedy` returns advice), `Retired`, and standalone `Deleting { failure: Some(_) }`
       (`OwnedElsewhere` and `RemoteSupervisorStopped` already name **Hosts**). Leave similar `"choose Retry"` sentences
       in `crates/farhelm-helm/src/provisioning/service.rs` unchanged.
     - Add a sibling predicate to `fixed_in_settings(host)` beside `remedy` (e.g. `fixed_in_hosts(host, &twin)` with an
       exhaustive match over `HostStateView`) that returns `true` if and only if the explanation `remedy` returns names
       an action in that host's menu in **Hosts**:
       - `true` for `IdentityMismatch`, `OwnedElsewhere`, `Retired`, `Deleting { failure: Some(_) }`, and
         `RemoteSupervisorStopped` (from `host-ssh-error-clarity.md`);
       - `true` for `IdentityUnverified` only when `HostKind::of(host).edits_destination()` or
         `HostKind::of(host).provider().is_some()` (`false` on this computer, whose remedy is only
         `"Fix or update Farhelm on this host"` — `R-DRFP1`);
       - `true` for `Duplicate` only when `duplicate_remedy` returns `Some(_)` (`false` when this computer is duplicated
         beside a sandbox or container and `duplicate_remedy` returns `None` — `R-JWFRY`, `R-DRFP1`);
       - `false` for `VersionSkew` (the helm's own sentence names no Hosts control yet;
         `host-connection-and-ssh-diagnostics.md` changes that sentence and updates this arm with it), `SignInNeeded`
         (the card has **Sign in**), `Unreachable` (including `LOCAL_SUPERVISOR_NOT_RUNNING` and ordinary unreachable
         hosts, which have **Try now** after `session-errors-and-retry.md`), `Connecting`, `Connected`, `Suspended`,
         `Stopped`, `EnvironmentChanging`, and `Deleting { failure: None }`.
     - Update the doc comment on `fixed_in_settings` so it distinguishes **Open Host settings** (`R-9BKQW`) from
       `fixed_in_hosts` deciding **Open Hosts**.
   - In `crates/gui/farhelm-gui/src/session_pane/unavailable.rs`:
     - Add `pub(crate) open_hosts: Option<i64>` on `Notice`, populated from `phase::fixed_in_hosts(host, &twin)` (and
       set to `Some(host.id)` in `environment_notice` when `phase::missing_environment(host).is_some()`). Keep it `None`
       for `HostLookup::Absent`, `Pending`, and `Failed`, and clear `open_hosts` to `None` in `draw` whenever a live SSH
       sign-in question takes over the card (`R-1DB87`).
     - Render a compact neutral **Open Hosts** button (`OPEN_HOSTS_ID = "session-unavailable-open-hosts"`,
       `Tier::Neutral`, tooltip `"Show this host in Hosts"` per `R-4J7VJ` matching `main_view.rs`, `.help_below()`,
       guarded with `ActionFrame::shown_before_press(cx)` per `R-G9KB0`) that calls
       `crate::session_list::open_host(host, Mark::take(cx), window, cx)` to open the Hosts panel at that host with its
       menu button focused. When both **Open Hosts** and **Open Host settings** apply (such as `IdentityMismatch` on an
       editable SSH host), lay them out cleanly side by side in a wrapping action row.
     - Add an **Open Hosts** bullet to `session_pane/unavailable.rs` module docs referencing `phase::fixed_in_hosts` and
       `R-08DR0`.
   - Update `R-08DR0` in `CONTRACT/session-view.md` (applying on top of `host-ssh-error-clarity.md` and
     `session-errors-and-retry.md`'s landed text rather than overwriting it) to record **Open Hosts** precisely when the
     remedy names an action in that host's menu in Hosts that the card doesn't offer itself.
   - Add tests in `session_pane/unavailable_tests.rs` including a table test over host states verifying that **Open
     Hosts** appears if and only if the shown remedy names an action in Hosts: present for each qualifying state
     (opening Hosts scrolled to that host with its menu focused, respecting `ActionFrame::shown_before_press`, and
     sitting cleanly beside **Open Host settings** for `IdentityMismatch` on an editable SSH host), and absent for
     `IdentityUnverified` on this computer, `Duplicate` when `duplicate_remedy` returns `None` (extending
     `a_refused_host_without_advice_is_said_to_be_unconnected`), `VersionSkew`, ordinary unreachable, local
     no-supervisor, removed/absent host, and live SSH sign-in cards. Update existing remedy-text assertions in
     `crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs` (keeping the `enforced_by` test names
     `identity_advice_names_only_what_the_kind_of_host_has` and
     `a_duplicate_never_advises_removing_a_host_that_is_not_just_forgotten` intact) and
     `session_pane/unavailable_tests.rs`.
   - Remove `efforts/user-experience-tweaks/session-card-names-absent-controls.md`, remove its `INDEX.md` entry
     (updating the section count), and remove this plan's `TODO.md` entry in PR 3.

## Decisions already made

- **Focused scope:** Keep all six fixes small, unambiguous, and directly grounded in existing GUI helpers. Drop
  out-of-scope extras (do not add new helm endpoints or wire fields to detect non-waiting agents behind an empty Waiting
  filter; do not add direct Adopt/Take over/Retry/Delete buttons onto the unavailable card itself — **Open Hosts** leads
  to the host's menu in Hosts; do not change Stop/Replace/Delete consent guards for plain command sessions; leave the
  shared warnings worded for every session — `stop::cleanup_paragraphs` under `R-A4QZ1` and
  `delete::Warning::consequence` under `R-HTBMC` — and agent approval cards under `R-C5WEG`/`R-WEFWM` unchanged; do not
  edit `crates/farhelm-helm/src/provisioning/service.rs`; do not touch `shortcuts.rs`).
- **No unreachable `"Loading templates…"` state:** The helm's initial UI channel snapshot always includes
  `Collection::Templates` alongside preferences (`crates/farhelm-helm/src/ui_channel.rs`, `production_collections`),
  `quick_switcher::open` returns early until preferences arrive, and the launcher shares that same `HelmStore`
  (`templates/dialog.rs` already treats `None` like `Available`). A pending template list is therefore unreachable on
  either surface (failed reads already surface as `Unavailable`), so `templates::rows::rows` keeps its existing
  `Result<Vec<Row>, HostSentence>` signature and no dead `"Loading templates…"` code is added.
- **No `waiting_search_synonyms()` on `Choice::SoundWaiting`:** Keeping `Choice::SoundWaiting.tooltip()` and
  `Choice::SoundWaiting.help(shown)` static while drawing `ntfy::waiting_sound_help()` separately in `choices::group`
  keeps generated agent names out of Settings search without changing `settings/search.rs`, `R-JTDBW`, or the search
  ranking verified by `folder_trust_finds_the_waiting_alert_before_agent_settings`.
- **Already-fixed and excluded findings stay out of this plan:** Four findings from the original triage batch
  (`unavailable-card-lowercases-farhelm`, `cmd-w-listed-twice-unexplained`, `replace-question-omits-folder-stays`, and
  `switcher-field-says-name-starts-session`) are already resolved on `main` (#7006 and #7011). One finding
  (`shortcut-list-omits-paste-and-scroll`) was excluded because lifting `R-8SP9C`'s exclusion of standard terminal keys
  (and choosing which keys belong in Keyboard shortcuts) is a product decision for the maintainer.
- **No-workhorse mode:** Explicitly selected. Do not invoke `scode-galaxy-brain` or `scode-model-routing`.
- **Per-PR review gate:** Option 4 — a single fresh-context agent with the general review charter below on
  `gpt-6.3-astra` at `medium` reasoning effort (no skill), launched natively if available or through
  `$scode-harness-shellout`, before finishing each PR.
- **Effort brief discipline:** This is an ordinary code plan linked to `efforts/user-experience-tweaks.md`. Do **not**
  edit `efforts/user-experience-tweaks.md` (leave `Status:`, direction, existing decisions,
  `## Review of switcher-shortcuts-and-pane-copy`, and any new TODOs to plan review). Reassess the effort in the
  delivery report, explaining what was learned and recommending what to take on next.
- **Docs boundary:** Do **not** edit user-facing docs pages under `website/src/content/docs/` or screenshot specs under
  `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Add an optional factual pointer
  note in `website/docs-notes.d/` only for non-obvious gotchas a docs refresh could miss from the diff and `CONTRACT/`
  (for example, that the Sounds docs section does not yet mention waiting-detection agent limits).

## Implementation outline and requirement sources

### Requirement sources

- **User request and effort triage:** The six verified findings under `efforts/user-experience-tweaks/`
  (`empty-switcher-blames-the-search.md`, `switcher-cuts-folder-at-its-end.md`,
  `title-double-click-ignores-mac-setting.md`, `command-sessions-called-agents.md`,
  `waiting-limits-named-only-under-ntfy.md`, `session-card-names-absent-controls.md`) and the settled decisions above.
- **Binding repository constraints:**
  - Product specs: `CONTRACT/global.md`, `CONTRACT/desktop-chrome-and-ui.md`, `CONTRACT/templates-quick-launch.md`,
    `CONTRACT/launcher-composer.md`, `CONTRACT/session-creation.md`, `CONTRACT/sessions-lifecycle.md`,
    `CONTRACT/sessions-delete.md`, `CONTRACT/sessions-restart.md`, `CONTRACT/session-list.md`,
    `CONTRACT/session-status-row.md`, `CONTRACT/notifications-alerts.md`, `CONTRACT/settings-and-preferences.md`,
    `CONTRACT/session-view.md`, `CONTRACT/hosts-ui.md`, `CONTRACT/hosts-connection.md`,
    `CONTRACT/destructive-consent.md`, `CONTRACT/agent-cli-core.md` (`R-C5WEG`, `R-WEFWM`),
    `CONTRACT/process-cleanup.md` (`R-XEDC6`), `CONTRACT/security.md` (`R-07RYQ`), `CONTRACT/helm-connection.md`
    (`R-G9KB0`), `CONTRACT/keyboard-focus.md` (`R-R6TZG`, `R-DK175`).
  - Module specs: `INTERNALS.md` (`R-48XTJ`, `R-STXSN`), `crates/gui/farhelm-gui/src/desktop/CONTRACT.md` (`R-656ZK`),
    `crates/gui/farhelm-gui/src/templates/CONTRACT.md` (`R-ZXYFC`, `R-N5DJ6`, `R-RTA1T`),
    `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` (`R-PJQMQ`), `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`
    (`R-HTBMC`), `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`,
    `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md` (`R-84MEN`), `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`
    (`R-66F7N`), `crates/farhelm-helm/src/manager/CONTRACT.md` (`R-DRFP1`, `R-K156Q`, `R-6E0GJ`),
    `crates/farhelm-helm/src/session_list/CONTRACT.md` (`R-JM7BE`).
  - Repository rules: `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Code rules", "Tests and validation",
    "TODO.md and FLAKES.md"), `.agents/spec-compliance-review.md` ("Short UI operations", "Rules that need the
    maintainer", "Repeating a review"), `.agents/test-authoring.md`, `.agents/test-evidence.md`,
    `.agents/validation.md`, `.agents/user-facing-text-review.md`, `plans/AGENTS.md`, `plans/.agents/executing.md`,
    `website/AGENTS.md`, `efforts/AGENTS.md`.
- **Planner-proposed implementation choices:** The concrete helper reuse and 3-PR slicing below. The executing agent may
  adjust local implementation details within the specs and acceptance criteria, logging consequential choices as
  `DECISION`.

### Existing mechanisms to reuse (avoid duplication)

1. **`templates::rows::rows` (`crates/gui/farhelm-gui/src/templates/rows.rs`):** Keep its existing
   `Result<Vec<Row>, HostSentence>` signature unchanged (`R-ZXYFC`). `launcher/search.rs` already receives all templates
   in `Inputs::templates`, so `Ok([])` directly identifies an empty catalog; `quick_switcher.rs` checks
   `template_rows::rows("", cx).is_ok_and(|all| all.is_empty())` only when the filtered template list is empty.
2. **GPUI start-ellipsis (`text_ellipsis_start`) and `HostText::from_host`:** Reuse GPUI's existing
   `.text_ellipsis_start()` (already used by `session_list/row.rs` and supported on `StyledText` in
   `vendor/gpui/src/elements/text.rs`) on `host_text::marked(...)` in `quick_switcher.rs::result_row`, and reuse
   `environment::host_name` + `HostText::from_host` in `result_help`.
3. **GPUI `window.titlebar_double_click()`:** Call GPUI's existing `Window::titlebar_double_click()` directly in
   `desktop/title_band.rs::act` for macOS rows (`row != Row::LinuxTitleBar`), with zero `vendor/` edits.
4. **Shared `stop::is_plain_command` and `stop::program_word`:** Put the single plain-command predicate
   (`launch_kind() == LaunchKind::Command && agent_type().is_none()`) in `session_list/stop.rs` and reuse it across
   `stop.rs`, `delete.rs`, `replace.rs` (generalizing the shell branch of `replaced_program` with `program_word`),
   `restart.rs`, `menu.rs`, `session_pane/header.rs`, and `session_pane/card.rs` without adding any per-harness branch
   (`R-48XTJ`).
5. **Shared `WaitingAlertSupport` formatting (`settings/ntfy.rs`):** Extract one coverage-sentence builder over
   `LaunchHarness::BUILT_INS` and `AgentKind::waiting_alert_support()` in `settings/ntfy.rs`, with surface-specific
   endings for `ntfy::waiting_agents()`, `ntfy::waiting_sound_help()`, and `settings::waiting_filter_note()`
   (re-exported from `settings.rs` as `pub(crate)`) so all three surfaces stay automatically in sync as agent
   capabilities evolve (`R-48XTJ`, `R-GY219`).
6. **`phase::fixed_in_hosts`, `session_list::open_host`, and `ActionFrame`:** Place the Hosts-remedy predicate beside
   `phase::remedy` and `phase::fixed_in_settings` in `hosts/identity/phase.rs` so button visibility cannot drift from
   the remedy sentences. Call the existing `crate::session_list::open_host(host, Mark::take(cx), window, cx)` from the
   card's **Open Hosts** button, guarded with `ActionFrame::shown_before_press(cx)` (`R-G9KB0`). Do not duplicate host
   reveal or scroll logic in `session_pane`.

### Comments to update with the code they describe

Update these comments alongside the changes they describe so no comment becomes stale:

- `crates/gui/farhelm-gui/src/desktop/title_band.rs` (doc on `row`, alongside the module, `PressAction`, and `act` docs
  — PR 1): replace `a double-click there zooms it` with
  `a double-click there follows macOS's title-bar double-click setting (R-N25GD, R-656ZK)`.
- `crates/gui/farhelm-gui/src/desktop/tests.rs` (doc comment quoting `R-N25GD` — PR 1): replace
  `"a single click without movement never zooms"` with `"a single click without movement never acts"`.
- `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs` (module docs, "Templates" — PR 1): replace
  `No match says "No templates match"` with
  `No match says "No templates match", an empty catalog says "No templates yet" with **Open Templates** (R-WWYEG)`.
- `crates/gui/farhelm-gui/src/session_list/stop.rs` (doc on `program_word` — PR 2): replace
  `The existing agent wording stays with other session types.` with
  `Plain command launches use "command" (R-94YRK, R-6PA0Z); other session types keep the existing agent wording.`
- `crates/gui/farhelm-gui/src/settings/choices.rs` (doc on `Choice::help` — PR 2): replace
  `A sound uses its tooltip as its description.` with
  ``A sound uses its tooltip as its description, except that Session waiting draws `ntfy::waiting_sound_help` instead. Settings search still indexes the static text (R-JTDBW).``
- `crates/gui/farhelm-gui/src/hosts/identity/phase.rs` (doc on `fixed_in_settings` — PR 3): replace
  `but R-9BKQW does not list them, so they get no button.` with
  ``but R-9BKQW does not list them, so they get no **Open Host settings** button. [`fixed_in_hosts`] decides **Open Hosts**.``
- `crates/gui/farhelm-gui/src/session_pane/unavailable.rs` (module docs — PR 3): add a bullet beside Resume and Open
  Host settings:
  ``**A remedy in the host's menu leads to Hosts.** "Open Hosts" stands under it and opens Hosts at that host ([`phase::fixed_in_hosts`], R-08DR0).``

### Proposed PR slicing (3 PRs, linear stack)

- **PR 1 (`plan/switcher-shortcuts-and-pane-copy/01-switcher-empty-paths-and-mac-title-band`):**
  - `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs`, `crates/gui/farhelm-gui/src/launcher/search.rs`,
    `crates/gui/farhelm-gui/src/desktop/title_band.rs`, `crates/gui/farhelm-gui/src/desktop/tests.rs` (doc comment
    update only), plus unit/GPUI tests in `session_list/quick_switcher/tests.rs`,
    `session_list/quick_switcher/template_list_tests.rs`, and `launcher/search_tests.rs`.
  - Spec updates: `CONTRACT/desktop-chrome-and-ui.md` (`R-N25GD`, `R-KBCWJ`, `R-WWYEG`),
    `crates/gui/farhelm-gui/src/desktop/CONTRACT.md` (`R-656ZK`), `CONTRACT/launcher-composer.md` (`R-PZ31S`).
  - Changelog fragment under `releasing/changelog.d/`.
  - Delete `efforts/user-experience-tweaks/empty-switcher-blames-the-search.md`,
    `efforts/user-experience-tweaks/switcher-cuts-folder-at-its-end.md`,
    `efforts/user-experience-tweaks/title-double-click-ignores-mac-setting.md`, and remove their `INDEX.md` bullets
    (updating TOC counts).

- **PR 2 (`plan/switcher-shortcuts-and-pane-copy/02-command-wording-and-waiting-limits`):**
  - `crates/gui/farhelm-gui/src/session_list/stop.rs`, `crates/gui/farhelm-gui/src/session_list/replace.rs`,
    `crates/gui/farhelm-gui/src/session_list/restart.rs`, `crates/gui/farhelm-gui/src/session_list/delete.rs`,
    `crates/gui/farhelm-gui/src/session_list/menu.rs`, `crates/gui/farhelm-gui/src/session_list/filters.rs`,
    `crates/gui/farhelm-gui/src/session_pane/header.rs`, `crates/gui/farhelm-gui/src/session_pane/card.rs`,
    `crates/gui/farhelm-gui/src/settings.rs`, `crates/gui/farhelm-gui/src/settings/ntfy.rs`,
    `crates/gui/farhelm-gui/src/settings/choices.rs`, plus tests in those modules and `session_list/lifecycle_tests.rs`,
    `session_pane/header_tests.rs`, `session_pane/card_tests.rs`, `settings/tests.rs`, `settings/search/tests.rs`,
    `session_list/filters/tests.rs`.
  - Manifest updates: add `"crates/gui/farhelm-gui/src/settings/ntfy"` to `depends` in
    `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`; add `"R-S7722"` to `implements_rules` in
    `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md`; add `"R-6PA0Z"` to `implements_rules` in
    `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`.
  - Spec updates: `CONTRACT/sessions-lifecycle.md` (`R-94YRK`), `CONTRACT/session-creation.md` (`R-6PA0Z`),
    `CONTRACT/sessions-delete.md` (`R-GDF5Z`), `CONTRACT/notifications-alerts.md` (`R-GY219`),
    `CONTRACT/session-list.md` (`R-S7722`).
  - Changelog fragment under `releasing/changelog.d/`.
  - Delete `efforts/user-experience-tweaks/command-sessions-called-agents.md`,
    `efforts/user-experience-tweaks/waiting-limits-named-only-under-ntfy.md`, and remove their `INDEX.md` bullets
    (updating TOC counts).

- **PR 3 (`plan/switcher-shortcuts-and-pane-copy/03-unavailable-card-open-hosts`):**
  - `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, `crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs`,
    `crates/gui/farhelm-gui/src/session_pane/unavailable.rs`, plus tests in `session_pane/unavailable_tests.rs`.
  - Spec updates: `CONTRACT/session-view.md` (`R-08DR0`).
  - Changelog fragment under `releasing/changelog.d/`.
  - Delete `efforts/user-experience-tweaks/session-card-names-absent-controls.md`, remove its `INDEX.md` bullet
    (updating the section count), and remove this plan's `TODO.md` entry.

### Validation

Follow `.agents/test-evidence.md`, `.agents/test-authoring.md`, and the applicable check entries in
`.agents/validation.md` (running slow Rust/GPUI builds and tests on boats or the SSH test worker when the maintainer's
settings provide them, and recording runtime tests through `python3 scripts/record-test-run.py`):

- Targeted `farhelm-gui` unit and GPUI window tests covering each PR's touched modules
  (`session_list::quick_switcher::tests`, `session_list::quick_switcher::template_list_tests`, `launcher::search_tests`,
  `desktop::tests`, `session_list::stop`, `session_list::replace`, `session_list::restart`, `session_list::delete`,
  `session_list::lifecycle_tests`, `session_list::filters::tests`, `session_pane::header_tests`,
  `session_pane::card_tests`, `settings::ntfy`, `settings::tests`, `settings::search::tests`,
  `hosts::identity::phase::tests`, `session_pane::unavailable_tests`).
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` on `farhelm-gui`, `dprint check` on touched Markdown
  files.
- `python -B scripts/check-test-sleeps.py` (per `docs/test-sleep-check.md`) when Rust tests change.
- `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` (PR 2 renames the `R-GY219` heading),
  `python3 releasing/check-changelog.py format`, and `python3 -B scripts/todo-picker.py check` on the final PR removing
  the `TODO.md` entry.
- `scripts/check-gui-goldens.py` — inspect and update `crates/gui/farhelm-gui/tests/goldens.txt` per `plans/AGENTS.md`,
  "Trivial fixes go in the work, not the report", if any golden scene (such as the unavailable card, empty Waiting
  filter, Settings → Notifications, or quick switcher) intentionally changes.
- Note for the delivery report: macOS's `AppleActionOnDoubleClick` native dispatch (`window.titlebar_double_click()`) is
  AppKit glue not exercised live on Linux; note that honestly if executed on Linux.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, changing `templates::rows::rows`'s
signature to add a template loading state, adding a new helm query or wire field for the empty Waiting filter, indexing
waiting prompt synonyms on `Choice::SoundWaiting`, duplicating host-reveal logic outside `session_list::open_host`, or
adding direct Adopt/Take over buttons to the unavailable card), or when repeated corrective reviews keep targeting the
same component, run a fresh-context review at the executing session's own model and effort with the following charter
verbatim, writing findings to a named file in your scratch directory (supplying the request, decisions, outline, current
diff, and proposed departure — what changed, why it is necessary, and which simpler alternative was ruled out):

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

Apply the decision boundary under **Decision logging and unattended fallback** below: a close reuse-versus-duplication
call within agreed scope is a routine fork (decide after reassessment and log as `DECISION`); any material scope
expansion, weakened guarantee, or unlisted maintainer-gated rule change is a block. Give same-model sub-agents bounded
units within the outline; unapproved new mechanisms are outside their task.

## Resume protocol

Immediately after confirming the checkout identity, resolve the plan's record directory by running
`cargo xtask records path plan/switcher-shortcuts-and-pane-copy` from the checkout root
(`plans/.agents/outside-files.md`, "Files outside the repository"), and invoke the `agent-resumeable` skill anchored at
`log.md` inside that printed directory (never beside the checkout).

- If `log.md` already exists, read it in full and cross-check it against GitHub (`gh pr list`), local VCS state
  (`jj status`, `jj log`), and any `## Decisions` entries on this plan file, resuming from where the earlier session
  stopped per `plans/.agents/executing.md`, "Executing one plan", step 7.
- If `log.md` does not exist, treat this as a fresh start: create `log.md` via `agent-resumeable` and keep logging
  through every milestone, decision, and PR push.

## Execution mode

Explicit **no-workhorse** mode:

- Do **not** invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain`
  is already active when this run starts, this explicit no-workhorse choice is the express instruction to stop it before
  continuing.
- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Sub-agents at the executing session's own model and effort are allowed whenever independent work can finish sooner
  without costing quality (using isolated worktrees or `jj` workspaces for concurrent writers and merging back, while
  you keep sole ownership of the `jjstack` stack and every PR).
- Launch native sub-agents where available, or use `$scode-harness-shellout` when a required model is not natively
  available.
- **Exempt required sub-agents:** The mandatory planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this
  file requires" — resume check, cold reads of Blocked questions and delivery reports, the step 11 whole-stack
  spec-compliance review, and the step 11 holistic user-facing text review on `gemini-4-neon` at `high` effort via
  Antigravity — plus the per-PR `gpt-6.3-astra` (`medium` reasoning effort) review gate demanded below are exempt from
  this delegation restriction and never routed through galaxy-brain.

## PR discipline

- Build a clean linear stack of draft PRs using the `jjstack` skill, with bookmarks named
  `plan/switcher-shortcuts-and-pane-copy/<nn>-<short-name>` (`01-...`, `02-...`, `03-...`).
- Base the stack on `main@origin` at step 6 of `plans/.agents/executing.md`, "Executing one plan" (or on this plan's own
  open `plan/switcher-shortcuts-and-pane-copy/*` PRs when resuming). Never rebase onto `main@origin` mid-stack or before
  delivery; the landing monitor owns the single serialized careful rebase at landing.
- Keep all PRs as drafts. Never mark a PR ready and never merge.
- Restructure an owning PR in place rather than stacking correction PRs on top (including open PRs built by an earlier
  run).
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", for every commit, PR title, and changelog
  fragment.

## Review gate

- **Per-PR code review (mandatory before finishing each PR):** Option 4 — delegate a review of each PR's diff to a
  **single fresh-context agent on `gpt-6.3-astra` at `medium` reasoning effort (no skill)** (launched natively if
  available at that exact model and reasoning effort, otherwise through `$scode-harness-shellout`; do not run a review
  swarm and do not embed shell launch commands). Give the reviewer the root of the checkout you are running in, the PR's
  commit range or bookmark, a named findings file in your scratch directory, and this complete charter:

  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most
  > severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
  > state.

  For any PR that adds or modifies tests or test fixtures, also supply `.agents/test-authoring.md` verbatim to the
  reviewer per `AGENTS.md`, "Tests and validation". Address every valid finding before moving on.
- **No per-PR spec-compliance review:** Per `plans/.agents/executing.md`, "Executing one plan", step 8, do **not** run a
  spec-compliance review per PR.
- **Whole-stack step 11 reviews:** Once the full stack satisfies the done criterion, run the single whole-stack
  spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", step 11 (from stack base to stack tip),
  and then run one holistic user-facing text review over `<stack-base>..<stack-tip>` on `gemini-4-neon` at `high` effort
  via Antigravity per `.agents/user-facing-text-review.md` (since this stack changes user-visible in-app wording).

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build/test workload, start the `scode-build-goal`
resource watchdog to monitor disk and memory for the rest of the run (never write a custom watchdog):

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Place the status file at `farhelm-plan-switcher-shortcuts-and-pane-copy-watchdog.json` in the parent
  directory of the executing checkout (derived at run time per `scode-build-goal`, "Placing the files" — **never**
  inside the `plan/switcher-shortcuts-and-pane-copy` record directory).
- **Watched paths and thresholds:** Pass `--path` to `sample` for the root of the executing checkout, the user's home
  directory, the system temporary directory, the directory holding the status file, your session scratch directory
  (`AGENTS.md`, "Agent scratch space"), and any worktree or build directory later created on another filesystem (restart
  the sampler with it added). Sample every 60 seconds using the default alert levels (a filesystem under 5 GiB free — or
  under a quarter of its size for one smaller than 20 GiB — or under 10% free while also under 20 GiB; memory, including
  any cgroup limit, under 10% available while also under 4 GiB).
- **Verification:** Before starting the real monitors in each session, prove the mechanism on throwaway status files in
  your scratch directory with `--interval 5`: confirm `--synthetic-alert` delivers `ALERT`, killing a sampler via the
  `pid` in its status file reports an exit, and `--stall-after 2` watched by an observer armed first delivers `STALE`
  within two intervals. Stop all throwaway runs afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout. Keep
  the two in step whenever either is re-armed or restarted (stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`). An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second as two
  separate runs via `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On an observer exit 10,
  acknowledge and arm a fresh observer; on `STALE`, stop the hung sampler via `wake-on-exit stop`, act on any alert in
  its `stdout.log`, arm a fresh sampler, and run `check`. (`codex exec` uses the fallback below.)
- **Acting on alerts and failures:** On `ALERT`, `WORSE`, or a failing `check`, pause new launches, reclaim owned
  worktrees or build caches, wait for or stop the likely culprit, and resume only once `check` passes (if nothing owned
  can free enough, log a blocker and keep launches paused). On `STALE`, `ERROR`, a monitor exit, or failed `check` on
  heartbeat or readability, pause launches until monitoring is restored (stop any hung sampler first so two never write
  the same status file; log a blocker if a restarted sampler immediately dies again or a source stays unreadable). Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback and lifecycle:** If the harness has neither notification mechanism or verification fails, log that, run
  `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries (never
  poll on a timer or lengthen the interval; missing `deno` pauses launches). Record monitor handles, status/watched
  paths, and delivery mechanism in `log.md`, and carry watchdog state in handoffs. On resume, if the status file's
  heartbeat is already fresh, stop the earlier session's monitors before starting yours and run `check` before the first
  launch. Stop owned monitors when the run closes.

## Decision logging and unattended fallback

- Log every consequential implementation decision in `log.md` with a scannable `DECISION` label and the alternatives
  considered.
- Follow `plans/AGENTS.md`, "Unattended means no questions": **never** ask the maintainer anything in conversation — not
  even an optional question, an offer of extra work, or a harness question prompt.
- Decide routine implementation forks within the agreed scope and log them as `DECISION`.
- If a decision only the maintainer can make arises (material scope expansion, weakened guarantee, omitted required
  behavior, or an unlisted spec rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need
  the maintainer"), push consistent work, write a cold-read-verified Blocked question, push records, run `queue block`,
  and close per `plans/.agents/executing.md`, "Executing one plan", step 10. Things to know and optional follow-ups go
  into the delivery report, never into a block or a conversation question.

## Done criterion

The goal is complete when:

1. A linear stack of open draft PRs (`plan/switcher-shortcuts-and-pane-copy/*`) collectively satisfies all acceptance
   criteria, manifest updates, and spec edits, with every PR passing its `gpt-6.3-astra` (`medium` reasoning effort)
   review gate and applicable validation checks.
2. All six resolved finding files under `efforts/user-experience-tweaks/` and their `INDEX.md` bullets (with updated TOC
   section counts) are removed in the PRs that fix them, and this plan's `TODO.md` entry is removed in PR 3.
3. Any `## Decisions` entry on this plan is satisfied.

(Whole-stack spec-compliance review, holistic user-facing text review, report writing, and delivery follow in step 11 of
`plans/.agents/executing.md`, "Executing one plan".)

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```
python3 -B scripts/spec-for \
  crates/gui/farhelm-gui/src/desktop/title_band.rs \
  crates/gui/farhelm-gui/src/desktop/tests.rs \
  crates/gui/farhelm-gui/src/session_list/quick_switcher.rs \
  crates/gui/farhelm-gui/src/launcher/search.rs \
  crates/gui/farhelm-gui/src/session_list/stop.rs \
  crates/gui/farhelm-gui/src/session_list/replace.rs \
  crates/gui/farhelm-gui/src/session_list/restart.rs \
  crates/gui/farhelm-gui/src/session_list/delete.rs \
  crates/gui/farhelm-gui/src/session_list/menu.rs \
  crates/gui/farhelm-gui/src/session_list/filters.rs \
  crates/gui/farhelm-gui/src/session_pane/header.rs \
  crates/gui/farhelm-gui/src/session_pane/card.rs \
  crates/gui/farhelm-gui/src/session_pane/unavailable.rs \
  crates/gui/farhelm-gui/src/settings.rs \
  crates/gui/farhelm-gui/src/settings/ntfy.rs \
  crates/gui/farhelm-gui/src/settings/choices.rs \
  crates/gui/farhelm-gui/src/hosts/identity/phase.rs \
  crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs

python3 -B scripts/spec-for --part desktop-chrome-and-ui
python3 -B scripts/spec-for --part templates-quick-launch
python3 -B scripts/spec-for --part launcher-composer
python3 -B scripts/spec-for --part session-creation
python3 -B scripts/spec-for --part sessions-lifecycle
python3 -B scripts/spec-for --part sessions-delete
python3 -B scripts/spec-for --part sessions-restart
python3 -B scripts/spec-for --part session-list
python3 -B scripts/spec-for --part session-status-row
python3 -B scripts/spec-for --part notifications-alerts
python3 -B scripts/spec-for --part settings-and-preferences
python3 -B scripts/spec-for --part session-view
python3 -B scripts/spec-for --part hosts-ui
python3 -B scripts/spec-for --part hosts-connection
```

### Must honor

- `INTERNALS.md` — `R-48XTJ` (derive waiting coverage from `LaunchHarness::BUILT_INS` and `waiting_alert_support`, and
  identify plain commands from `SessionLaunch` `launch_kind() == LaunchKind::Command && agent_type().is_none()` without
  ever comparing `agent_kind` or branching on individual harnesses or providers), `R-STXSN`, `R-F64VS`.
- `CONTRACT/global.md` — `R-0GZCQ` (keep concrete error states for unavailable templates and failed session reads),
  `R-KJ5VF` (keep plain-command wording aligned across row menu, header, recovery card, and lifecycle questions, and
  keep unavailable-card and Hosts-panel remedies aligned), `R-765KA`.
- `CONTRACT/security.md` — `R-07RYQ` (escape host names and full working directories in quick-switcher hover help
  through `HostText`).
- `CONTRACT/desktop-chrome-and-ui.md` — `R-ZF97Y`, `R-8DCBW` (Linux drawn title bar keeps zoom/maximize on double-click;
  Linux app rows keep no title-band behavior), `R-WTM2M`, `R-SXMET`, `R-5Z8ZW` (keep match highlights accurate on
  start-ellipsized paths), `R-3MAZA`, `R-S1SXV`, `R-DMFYA`, `R-4F4BY`, `R-08XQZ`, `R-4J7VJ` (new **Open Templates** and
  **Open Hosts** buttons carry descriptive hover text), `R-8SP9C` (untouched by this plan).
- `CONTRACT/templates-quick-launch.md` — `R-2F5EB`, `R-42F0M`, `R-MVFNJ` (Enter with no template chosen still does
  nothing; **Open Templates** link never becomes Enter's target), `R-CD1K3`.
- `CONTRACT/templates.md` — `R-95D6P` (no built-in templates), `R-5D77E`.
- `CONTRACT/launcher-composer.md` — `R-QXVGM` (empty-catalog `"No templates yet"` is ordinary text, while an unmatched
  query keeps warning styling).
- `CONTRACT/session-creation.md` — `R-Z3TQ4`, `R-RH97X`, `R-G0SAA`, `R-A5AER`, `R-TG9PR` (a command launch is an agent
  only when it declares an agent type; never claim an undeclared command has no conversation).
- `CONTRACT/sessions-lifecycle.md` — `R-B6ZV0`, `R-FHFW5`, `R-GAJC1`.
- `CONTRACT/sessions-delete.md` — `R-PAD9D` (the Delete question still names the main program via `program_word` with
  guards unchanged).
- `CONTRACT/sessions-restart.md` — `R-1B2H0` (shell Restart wording unchanged), `R-3XDE5`, `R-S249S` (Restart
  availability unchanged), `R-ZHVGQ` (when Restart asks, and what counts as work, stay unchanged).
- `CONTRACT/durability-and-upgrades.md` — `R-2DFP2` (the interrupted card keeps its cause, actions, and reasons; only a
  plain command's program word changes).
- `CONTRACT/destructive-consent.md` — `R-9BG71`, `R-T55JR`, `R-CR7XB` (Stop/Replace/Delete consent guards and
  preconditions stay unchanged when rewording plain commands), `R-A4QZ1` (shared background-jobs help sentence stays
  unchanged for every session), `R-SBZ3E` (override warnings after a refused single Delete stay unchanged).
- `CONTRACT/agent-cli-core.md` — `R-C5WEG`, `R-WEFWM` (approval cards keep `"the main program"` for a plain command).
- `CONTRACT/process-cleanup.md` — `R-XEDC6` (shared tmux warning stays in Stop help).
- `CONTRACT/harness-shells.md` — `R-SGY7M` (Bash and Zsh wording unchanged).
- `CONTRACT/settings-and-preferences.md` — `R-JTDBW` (Settings search continues excluding dynamically listed built-in
  agent names outside Agents and keeps waiting prompt synonyms on the ntfy waiting switch alone), `R-9BKQW` (existing
  **Open Host settings** button on editable SSH `IdentityMismatch` stays intact beside **Open Hosts**).
- `CONTRACT/notifications-alerts.md` — `R-5SAXR`, `R-EPBN2`, `R-E7RV8`, `R-5TEBF` (waiting detection capabilities and
  accepted gaps stay unchanged), `R-0880Z` (blocked-agent ntfy alerts stay under the separate **Agent is blocked**
  switch), `R-WDN9G`.
- `CONTRACT/session-status-row.md` — `R-ZXCRA` (a blocked session reads as waiting in the filter and rings the waiting
  sound), `R-KFV1D` (any agent can report itself blocked), `R-SEM24`.
- `CONTRACT/session-list.md` — `R-9MZAJ`, `R-13BRV`, `R-P9JZX`, `R-5XCGX`, `R-W4RZH` (clear-filter links, focus return
  to All, and truncated-listing behavior stay unchanged).
- `CONTRACT/session-view.md` — `R-46TP5`, `R-1DHJ0`, `R-ZW3YM`, `R-2ASCV`, `R-S63QS`, `R-CTR2H` (Restart's menu stays
  available for reading reasons).
- `CONTRACT/helm-connection.md` — `R-G9KB0`, `R-DT3YT` (guard the unavailable card's **Open Hosts** button with
  `ActionFrame::shown_before_press` so it acts on the frame that was shown).
- `CONTRACT/hosts-ui.md` — `R-TK8NV` (Hosts opens only on explicit user action, such as pressing **Open Hosts**),
  `R-Q4HRN`, `R-QSNZS`.
- `CONTRACT/hosts-connection.md` — `R-NEN0F` (identity advice by kind of host), `R-JWFRY` (no advice or **Open Hosts**
  button where no action is safe to advise), `R-QPEP8` (Take over stays in Hosts), `R-1DB87` (live SSH sign-in card
  keeps its sign-in control and clears **Open Hosts**), `R-SD8RV` (switcher hover uses the host's display name, alias
  included), `R-72Z0W`.
- `CONTRACT/environments-sandbox-sessions.md` — `R-4S0RT` (retry a failed deletion from Hosts), `R-E8CPJ` (opening a
  session-owned host in Hosts adds no rail icon or launch destination).
- `CONTRACT/keyboard-focus.md` — `R-R6TZG`, `R-DK175`, `R-RVVD7` (accessible names/roles on new empty-state notes,
  **Open Templates**, and **Open Hosts**, and focus stays home on the unavailable card).
- `crates/farhelm-helm/src/manager/CONTRACT.md` — `R-DRFP1` (offer only remedies and buttons the kind of host allows),
  `R-K156Q`, `R-6E0GJ`, `R-VHDXM`.
- `crates/farhelm-helm/src/session_list/CONTRACT.md` — `R-JM7BE` (a cut listing proves nothing about what is missing).
- `crates/farhelm-helm/src/environment/CONTRACT.md` — `R-C2J4H` (provider wording stays in `environment_ui.rs`).
- `crates/farhelm-helm/src/ui_channel/CONTRACT.md` — `R-W9HNJ` (template collection availability comes from the pushed
  snapshot metadata).
- `crates/gui/farhelm-gui/INTERNALS.md` — `R-44AXK`, `R-A9CWW`.
- `crates/gui/farhelm-gui/src/components/CONTRACT.md` — `R-95RYK`, `R-N9C6S`, `R-NJES0`, `R-MH2DV`.
- `crates/gui/farhelm-gui/src/layers/CONTRACT.md` — `R-VVCRW`.
- `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` — `R-66F7N`.
- `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` — `R-12H9H`, `R-5939G`, `R-HTBMC` (both Delete override warnings
  stay unchanged); `crates/gui/farhelm-gui/src/session_list/INTERNALS.md` — `R-GKGJR`.
- `crates/gui/farhelm-gui/src/templates/CONTRACT.md` — `R-ZXYFC`, `R-N5DJ6`, `R-RTA1T` (keep one shared
  `templates::rows` lookup and keep unavailable-templates error wording);
  `crates/gui/farhelm-gui/src/templates/INTERNALS.md` — `R-SETXJ`, `R-WN9TW`.
- `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` — `R-PJQMQ` (local no-supervisor card stays on its quit-and-reopen
  remedy with no **Open Hosts** button).
- `crates/gui/farhelm-gui/src/settings/ntfy/CONTRACT.md` — `R-84MEN`.

### Must change

All edits below are routine feature-level alignments that follow directly from the settled UX fixes; none meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" (no security-critical boundary change, no
fundamental cross-cutting principle change, and no genuine product ambiguity):

1. **`R-N25GD` (`CONTRACT/desktop-chrome-and-ui.md`) — PR 1** (follows directly from settled behavior)
   - Current summary:
     `On macOS the two top rows form a full-width title band: dragging its empty background moves the window and double-clicking zooms (background defined in detail).`
   - Current detail (first sentence):
     `Together the sidebar's app bar and the merged session row form the window's title band, which spans the whole width of the window and behaves like a classic title bar: pressing anywhere on its empty background and moving drags the window; double-clicking there zooms it, and repeating the gesture restores the prior frame; a single click without movement never zooms.`
   - Proposed summary:
     `On macOS the two top rows form a full-width title band: dragging its empty background moves the window and double-clicking follows macOS's title-bar double-click setting (background defined in detail).`
   - Proposed detail (first sentence):
     `Together the sidebar's app bar and the merged session row form the window's title band, which spans the whole width of the window and behaves like a classic title bar: pressing anywhere on its empty background and moving drags the window; double-clicking there follows macOS's title-bar double-click setting (zoom, fill, minimize, or do nothing); a single click without movement never acts.`

2. **`R-656ZK` (`crates/gui/farhelm-gui/src/desktop/CONTRACT.md`) — PR 1** (follows directly from settled behavior)
   - Current summary:
     ``On macOS the sidebar's and the session's top rows are the title band, where a drag moves the window and a double-click zooms it; text placed in a band row, and any control there not built on `Button`, must be wrapped in `claims_presses` to keep its presses.``
   - Proposed summary:
     ``On macOS the sidebar's and the session's top rows are the title band, where a drag moves the window and a double-click follows macOS's title-bar double-click setting; text placed in a band row, and any control there not built on `Button`, must be wrapped in `claims_presses` to keep its presses.``

3. **`R-KBCWJ` (`CONTRACT/desktop-chrome-and-ui.md`) — PR 1** (follows directly from settled behavior)
   - Current summary:
     `Quick switcher rows show the harness mark, title and host:path (home abbreviated), with the host's chosen mark, status glyph and activity age on the right. Hover help names the agent and gives the status details and last activity time.`
   - Current detail:
     `The host mark is the host's chosen mark. Hover help names the agent and gives the status details and last activity time.`
   - Proposed summary:
     `Quick switcher rows show the harness mark, title and host:path (home abbreviated, long paths cut at the start), with the host's chosen mark, status glyph and activity age on the right. Hover help names the agent, host, full directory, status details and last activity time.`
   - Proposed detail:
     `The host mark is the host's chosen mark. Long working directories truncate from the start so the trailing path stays visible. Hover help names the agent, host, full unabbreviated directory, status details and last activity time.`
     (Preserve `session-list-nav-switcher.md`'s landed `enforced_by` list and add the new start-ellipsis and hover-help
     tests.)

4. **`R-PZ31S` (`CONTRACT/launcher-composer.md`) — PR 1** (follows directly from settled behavior; apply additively if
   another plan already added to this list)
   - Current summary (parenthetical list):
     `(missing name, no match, pending list, folder or setup history not read, or repository owner/repo form)`
   - Current detail (first sentence):
     `The reason shows in the results area: a missing name, no matching choice, a pending model or template list, or the owner/repo form a repository needs.`
   - Proposed summary (parenthetical list):
     `(missing name, no match, pending list, empty template catalog, folder or setup history not read, or repository owner/repo form)`
   - Proposed detail (first sentence):
     `The reason shows in the results area: a missing name, no matching choice, a pending model or template list, an empty template catalog, or the owner/repo form a repository needs.`
     (Update `enforced_by` to include the new empty-catalog `tl:` test.)

5. **`R-WWYEG` (`CONTRACT/desktop-chrome-and-ui.md`) — PR 1** (follows directly from settled behavior)
   - Current summary:
     `A loading quick switcher says loading (not no matches) and Enter picks nothing until a reply arrives; a failed read says so.`
   - Proposed summary:
     `A loading quick switcher says loading (not no matches) and Enter picks nothing until a reply arrives; a failed read says so. When a complete listing has no sessions, or there are no templates, it says there are none yet. An empty template catalog also offers **Open Templates**, which Enter in the search field never presses.`
     (Update `enforced_by` to include the new empty-sessions, truncated-empty, empty-templates, and **Open Templates**
     tests.)

6. **`R-94YRK` (`CONTRACT/sessions-lifecycle.md`) — PR 2** (follows directly from settled behavior)
   - Current detail (second paragraph, last sentence):
     `A live Bash or Zsh shell warrants a question regardless of activity. Use "shell" instead of "agent" for it.`
   - Proposed detail:
     `A live Bash or Zsh shell warrants a question regardless of activity. Use "shell" instead of "agent" for it, and "command" for a command launch with no declared agent type.`

7. **`R-6PA0Z` (`CONTRACT/session-creation.md`) — PR 2** (follows directly from settled behavior)
   - Current summary: `Wording that also applies to Bash or Zsh names the shell or uses a program-neutral term.`
   - Current detail: `Such wording does not call a shell an agent or harness.`
   - Proposed summary:
     `Wording that also applies to Bash or Zsh names the shell or uses a program-neutral term. For a command launch with no declared agent type, the desktop app's own Stop, Delete, Replace and Restart wording on the session row, its menu, the header and the interrupted card, and that card's account of what ended, name the command or use a program-neutral term and mention no conversation; approval cards and warnings worded for every session are exceptions (detail).`
   - Proposed detail:
     `Such wording does not call a shell an agent or harness. For a command launch with no declared agent type, the desktop app's own Stop, Delete, Replace and Restart wording on the session row, its menu, the header and the interrupted card, and that card's account of what ended, name the command (never an agent) or use a program-neutral term, and mention no conversation. Approval cards follow R-C5WEG ("the main program"). Warnings worded for every session keep their words: the background-jobs sentence (R-A4QZ1) and Delete's override warnings when Farhelm can't verify what is running (R-HTBMC).`
     (Update `enforced_by` to include
     `test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::stop_and_delete_cards_describe_the_target_program` and
     the new `replace.rs`, `restart.rs`, `stop.rs`, `delete.rs`, `header_tests.rs`, and `card_tests.rs` tests.)

8. **`R-GDF5Z` (`CONTRACT/sessions-delete.md`) — PR 2** (follows directly from settled behavior; summary names no
   program and stays unchanged)
   - Current detail (first bullet):
     `- the row shows a spinner and what is happening in place of its title: stopping the agent or shell; stopping its terminal tabs when only those are alive; or deleting if both have ended;`
   - Proposed detail (first bullet):
     `- the row shows a spinner and what is happening in place of its title: stopping the agent, shell or command; stopping its terminal tabs when only those are alive; or deleting if both have ended;`

9. **`R-GY219` (`CONTRACT/notifications-alerts.md`) — PR 2** (follows directly from settled behavior)
   - Current title: `The waiting switch names what it covers`
   - Current summary:
     `The waiting switch says which agents it covers, worded from what Farhelm can read on each built-in agent's screen or learn from a directly integrated agent's protocol.`
   - Current detail:
     `The wording comes from what Farhelm can read on each built-in agent's screen, or learn from a directly integrated agent's protocol: questions and approvals for some, only the folder-trust question for others, none for the rest.`
   - Proposed title: `The waiting controls name what they cover`
   - Proposed summary:
     `The Session waiting sound and the ntfy waiting switch say which agents they cover, worded from what Farhelm can read on each built-in agent's screen or learn from a directly integrated agent's protocol. Each also says what happens when any agent reports that it is blocked.`
   - Proposed detail:
     `The wording comes from what Farhelm can read on each built-in agent's screen, or learn from a directly integrated agent's protocol: questions and approvals for some, only the folder-trust question for others, none for the rest. Both controls name the same agents. Any agent's report that it is blocked also rings the sound (R-ZXCRA). Its ntfy alert follows the separate **Agent is blocked** switch (R-0880Z). Each control's help says which applies.`
     (Keep `the_waiting_switch_names_the_agents_whose_waits_are_read` in `enforced_by` and add the new Session waiting
     sound test.)

10. **`R-S7722` (`CONTRACT/session-list.md`) — PR 2** (follows directly from settled behavior; apply additively on top
    of any landed host-identity wording change rather than overwriting it)
    - Current summary:
      `An empty filtered list names its filters (e.g. "No waiting sessions on [host mark] devbox.") using the rail's host identity.`
    - Current detail:
      `Examples: "No sessions on [host mark] devbox.", "No waiting sessions on [host mark] devbox." or "No waiting sessions." The host identity is the rail's, including aliases, Local and removed hosts.`
    - Proposed summary:
      `An empty filtered list names its filters (e.g. "No waiting sessions on [host mark] devbox.") using the rail's host identity; under Waiting, a complete listing also says which agents Farhelm detects automatically.`
    - Proposed detail:
      `Examples: "No sessions on [host mark] devbox.", "No waiting sessions on [host mark] devbox." or "No waiting sessions." The host identity is the rail's, including aliases, Local and removed hosts. Under Waiting, a quiet note below the sentence names the built-in agents whose waits Farhelm detects automatically and says that others appear here only when they report being blocked. A truncated listing keeps only its own message (R-W4RZH).`
      (Update `enforced_by` to include the new empty Waiting filter tests.)

11. **`R-08DR0` (`CONTRACT/session-view.md`) — PR 3** (follows directly from settled behavior; apply on top of
    `host-ssh-error-clarity.md` and `session-errors-and-retry.md`'s landed text rather than overwriting it)
    - Current summary (first sentence):
      `A session on an unreachable host shows one calm card with cause, remedy and diagnostics.`
    - Current detail (first sentence):
      `A session on an unreachable host shows one calm accent card naming the cause, with the applicable remedy and smaller diagnostics beneath it.`
    - Proposed summary (first sentence):
      `A session on an unreachable host shows one calm card with cause, remedy and diagnostics, and an **Open Hosts** button when the remedy names an action in that host's menu in Hosts that the card doesn't offer itself.`
    - Proposed detail (after the first sentence):
      `When the remedy names an action in that host's menu in **Hosts** that the card doesn't offer itself, **Open Hosts** opens Hosts at that host. A remedy that names no such action, or a host no longer listed, gets no **Open Hosts** button.`
      (Update `enforced_by` to include the new **Open Hosts** tests.)

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (wire / hello / stream / stored launch compatibility): **No** — GUI presentation and wording only; no wire
    message, protocol version, or stored launch shape changes.
  - `R-6D400` (terminal/agent host lifecycle, handover, replay): **No** — no changes to `terminal-host`, `agent-host`,
    or supervisor streaming.
  - `R-RDJKN` (outbound requests to `get.farhelm.io` / `farhelm.io` / feedback): **No** — no outbound network change.
  - `R-ZM4W8` (persisted state / restart survival / defaults): **No** — no schema, file format, preference default, or
    stored field changes.
  - `R-QMPWJ` (older sessions or resumed conversations): **No** — plain-command wording applies only to
    `SessionLaunch::Command` with no declared agent type; legacy sessions keep their existing wording and resume rules.
  - `R-C5698` (installer / updater / uninstall / release site): **No** — desktop GUI code only.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Wire/protocol/persisted format changes: **No**.
  - Restart survival / update compatibility: **No**.
  - Installer/updater/Mac bundle/release site: **No**.
  - Agent CLI surface / terminal output: **No**.
  - Outbound connections / credentials / trust decisions / destructive actions: **No** (Stop/Replace/Delete consent
    guards, preconditions, and shared warnings are unchanged; only plain-command labels change).
  - Per-harness or per-provider branches outside `AGENTS.md`, "Code rules": **No** — waiting coverage iterates
    `LaunchHarness::BUILT_INS` via `AgentKind::waiting_alert_support()`, and plain commands check
    `SessionLaunch::Command` with no declared agent type
    (`launch_kind() == LaunchKind::Command && agent_type().is_none()`) with zero harness-specific comparisons or arms
    (`R-48XTJ`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - **Open Templates** (from empty quick switcher) closes the switcher modal and opens the modal Templates dialog
    synchronously on the UI thread (no async overlap).
  - **Open Hosts** (from the unavailable card) switches the sidebar to Hosts and schedules `reveal_host` synchronously
    with `Mark::take(cx)` and `ActionFrame::shown_before_press(cx)` (`R-G9KB0`, no async round trip).
  - Double-clicking the macOS title band dispatches directly to AppKit via `window.titlebar_double_click()`.
  - No new asynchronous user operation is introduced.

### Execution-time spec review

Run the single whole-stack spec-compliance review once at step 11 of `plans/.agents/executing.md`, "Executing one plan",
covering `<stack-base>..<stack-tip>`, and handle any findings under `.agents/spec-compliance-review.md`, "Repeating a
review". Do not run per-PR spec-compliance reviews. If execution discovers an unlisted rule change that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", block rather than settling it unilaterally.

## Release note

No release note needed.
