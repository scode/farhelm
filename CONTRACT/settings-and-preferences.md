+++
kind = "hub"
scope = "Helm preferences: one shared preference row, no per-client copies, the roster of shared preferences, Settings dialog shell, search, save/close flow, GUI writes not undoing agent changes, failed-save reporting and the best-effort preference-save exceptions"
+++

# Settings and shared preferences

This part is the hub for the helm's shared preferences and the Settings dialog that edits them: which choices the helm
keeps for every client, how changes travel, what a GUI save may and may not overwrite, how a failed save is reported,
and the Settings dialog's shell, search, saving and closing. What each setting does belongs to its feature's part: a
default, validation or migration that changes one feature's behavior is that feature's rule as well. The always-read
error rule and its full list of best-effort exceptions are in the global part.

## Summary

**The shared preferences**

- R-QSAZ4: The helm keeps shared preferences for every client, among them web-link click ownership, the quick-launch
  template, naming and number keys, the confirmation opt-outs, frame coloring, download-opening types and automatic
  remote-host updates (list in detail).
- R-NYP2Z: The two host confirmation choices apply to every host and client of the helm; controls with a natural place
  in the main UI stay there.
- R-6R5W6: No client keeps its own copy of shared preferences: the helm pushes them on connect and change, and the
  window writes each change back.
- R-FF3JB: Per-client persistence is not wanted for shared preferences, including announcement and upgrade-highlight
  dismissals and rail expansion.
- R-A39SS: Preference changes, by an agent or the CLI included, reach the open window live; selection, template
  shortcuts and file opening read the current values.

**GUI writes and failed saves**

- R-EJJ1R: A GUI write must not undo a change an agent or the CLI made while that view was open; the display may lag
  until the next interaction (exceptions in detail).
- R-C4076: Saving a checkout folder or post-clone command (Use default included) sends the loaded value. The helm
  refuses a changed base. On any refusal, show the reason, retain typed text for correction and reload before editing or
  saving. Show a changed saved value alongside the draft and require an explicit choice before overwriting it.
- R-ZAXXN: By default a failed GUI save is reported, the attempted change discarded, and the next view or save starts
  from the helm's report (exceptions in detail).
- R-9VCZC: The GUI never retries or replays a failed save on its own.
- R-D9AFP: Failed saves of helm-side preferences (list order, last selection, compact layout, feedback contact) are
  logged, not surfaced; the choice lasts until the next helm read.
- R-WTXW1: Sidebar width, terminal text size and navigation rail expansion save best effort; if the latest save fails
  the control falls back to the saved value.
- R-GP73S: The voice shortcut and microphone choice save immediately. Like quick-launch naming, frame colors, link
  clicks, trust-hint visibility, host confirmations, idle auto-suspend and opt-out-on, they revert and show an adjacent
  error if the newest save fails. The recording and bottom-bar pickers use a window notice instead (exceptions in
  detail).
- R-MX3GK: An unsaved naming, frame color, link click, voice shortcut or microphone choice shows only in its own
  control; mounted terminals and later actions use the saved choice, also after a failed save.
- R-FN7TM: A superseded save result neither reports an error nor reverts a newer choice.
- R-P8E54: An unsaved trust-hint choice shows only in the control that made it: the Settings switch, or the hint whose
  Don't show again was pressed. Otherwise a mounted hint and a reopened Settings follow the saved choice, and reopening
  never inherits a failed choice or its alert.

**The Settings dialog**

- R-AP3N5: The rail's gear opens Settings, whose sidebar has General, Where sessions run, Agents and Custom agents
  groups (list in detail). App shows only with an active updater. The Codex (Farhelm) page marks the integration
  experimental, explains that Codex handles sign-in on the session host, links to the shared trust switch and warns that
  Codex can save trust even with the switch off. Claude (Farhelm) explains host setup and links to both switches on
  Claude Code.
- R-XAMK5: Allow Claude (Farhelm) starts off on each helm. In Settings and on first interactive use, including Restart
  after disabling, require explicit acceptance of the same account and subscription disclosure (terms, guidance link and
  save handling in detail). Start on Cancel and keep the question busy until the save answers. Show failures there. Keep
  the draft and continue only after a confirmed save for the same launch. Folder trust and YOLO stay separate. Imports,
  templates and agent requests never enable it. Turning it off prevents starts and resumes without disturbing running
  sessions.
- R-N04HD: Settings section icons sit on blue, teal or orchid tiles by group; the selected row uses the solid selection
  fill; page headings stay above the scroll (heading contents and Notifications' sub-headings in detail).
- R-4YYYY: Settings keeps one height capped by the window, fixed header, footer and search; at 620px wide or less it
  shows the section or the list, with **‹ Settings** back.
- R-7GS15: The gear always opens the Sessions section and focuses its first switch, even at phone width; trust hints
  open the agent's page at its trust switch.
- R-9BKQW: The messages listed in detail have a button (a menu entry in the Restart menu) that opens Settings or Host
  settings at the control that addresses them, or on its page when that control is not there. It changes no setting, and
  the dialog underneath keeps its draft. When Settings closes, the launcher and Add host bring those messages up to date
  (limits in detail). If a pushed change while Settings is open, closing it or the subsequent account read removes a
  launcher Settings button that holds focus or would receive it back, focus goes to Open Settings → Recipes in New
  sandbox and Cancel elsewhere. For a deleted custom agent whose ID can be registered again, Restart with… fills in the
  required ID on an empty Add custom agent form without marking it edited, overwriting a draft or checking **Supports
  session resumption**. Focus starts on **Display name**. Typing a name keeps the ID. Clearing the form also counts as
  no edit. Other messages may name a setting in words only.
- R-JAXZF: When Settings closes, focus returns to where it was before Settings opened (R-DK175), if that is still
  available.

**Search**

- R-JTDBW: Settings **Search** finds settings by section, label, help text or synonyms, excluding dynamically listed
  built-in agent names outside Agents. The waiting switch's prompt synonyms follow built-in capabilities and match only
  at word starts, including after a hyphen. While active, the list shows matching sections under group headings with
  counts.
- R-BD379: Cmd+F (Mac) or Ctrl+F (Linux) moves focus to Settings search, except where a Linux text field uses Ctrl+F to
  move its caret.
- R-2KR14: A click or Enter on a search result opens it and reveals its control or group. A help entry, a group or list
  that starts its page, or a control that is unavailable at that moment shows the top of its section (focus, an open
  credential editor, result cards and marking in detail).
- R-X1F3D: Escape in the Settings search field clears the query before it closes the dialog.

**Saving and closing**

- R-EV4ZQ: Settings keeps unsaved fields, outcome lines and pending saves across section switches, dots each edited
  field and section, and keeps its footer visible; section buttons follow the platform's normal Tab rules.
- R-2743Q: Switches outside forms, the Voice shortcut and microphone choice and the Hosts idle auto-suspend picker save
  at once (presets, default and exact custom durations in detail). A click on a switch that saves at once, here or in a
  host's settings, does nothing if its value changed by itself after the press began. Forms have one footer Save and
  Discard on pages with unsaved changes (the recipe and credential editors' actions too). Checkouts saves folder then
  command. In Settings and Host settings, only the switch and its short label are click targets for an immediate switch
  change. The explanation stays selectable and copyable without changing the setting, including during a save. During a
  page or closing Save, eligible Save buttons in the credential, recipe and custom agent editors stay busy and cannot
  start a separate save.
- R-NR1D5: Closing Settings first waits for an outstanding save (the check before a Tensorlake key's save included),
  Test, Clear (a host's **Clear cache** aside) or Delete. A refusal keeps it open, and any input meanwhile cancels the
  close (exceptions in detail). During a configuration transfer (R-5YFKT), a request to close Settings does nothing.
- R-NS0X3: Closing Settings with unsaved changes asks once (again only if Discard had to wait for work, in detail),
  naming the affected forms, with **Keep editing**, **Discard** and **Save** (page shown in detail). A refused Save
  nobody has seen can take precedence. Either it or an unseen credential delivery report (R-JTP60) can keep Settings
  open on clean Close or after Discard (detail, including a recipe being deleted).
- R-MBG7X: A saving close sends saves one at a time. The first failure, an unseen credential delivery report from this
  or an earlier save (R-JTP60), two different unsaved Tensorlake keys, a Tensorlake key whose save has to ask first
  (R-QAZZH), or an earlier refused Save nobody has seen (R-NS0X3) keep Settings open. Whenever a saving close stops,
  show the affected page directly if the user waited. After the user moved on, preserve page, search, focus and text and
  show what failed even during search (precedence and other stops in detail). Editor saves cannot run ahead of the close
  (R-2743Q, R-H6N07).
- R-7HPJ6: Settings close answers and page Saves apply only to the drafts present when they started; one with nothing
  left to save when its turn comes is skipped, and new or changed drafts stay in Settings for a fresh action.
- R-56SP9: If a dialog or menu opened from Settings, an unanswered Tensorlake key question, an inline Delete
  confirmation or pending Delete in the Tensorlake or Containers leftover lists, or a **Clear cache** started since
  Settings opened and still running, is active when closing saves finish, Settings stays open (a form's own footer
  Delete confirmation doesn't count, R-T2QB1).
- R-T2QB1: A form's own unanswered Delete confirmation in its pinned footer never holds Settings open (R-56SP9): a close
  that saves that form takes it away.
- R-V4FJX: Treat the helm as a low-latency, reliable remote for Settings: add no asynchronous flows or dialog-outliving
  notices to let someone move on early.
- R-32JTB: Waiting for a helm round trip after Save or similar before Settings closes or an editor is left is accepted,
  not a defect.

**Export & import**

- R-5YFKT: Settings → Export & import saves this helm's configuration to a file and replaces it from one, to move to
  another machine. Explain that export omits remote session organization. Before import warn that remote group
  memberships, pins and their order, mutes, read marks and recent remote folders go away even for hosts that come back.
  Credentials require an unencrypted opt-in and ordinary SSH host outbound tunnels a separate opt-in (defaults, locking
  and warnings in detail). Only same-version imports are guaranteed, and an import whose outcome is unknown is reported
  as one that may have replaced the configuration. Refuse either transfer with a reason while work a close waits for or
  a closing Save is running. From the press through the native panel, work, import question and outcome, keep Export &
  import modal. Block all other Settings input, including queued input and closing, without replay. Show progress.
  Cancelling the picker keeps the prior result. Starting a new check clears the old Import result. Export leaves drafts
  alone. Show terminal failures, including uncertainty after closing the import question, until acknowledged with OK.
  Keep definite replacement refusals in the question (R-D49ES). Return to the same page with each card's own result in
  view when it changes. Keep long messages readable by scrolling. Restore focus under R-DK175 and R-EN4P4. Reset and
  covered or interrupted imports follow R-YBFYG and R-818J3. If import succeeds or may have replaced the configuration,
  clear earlier messages from settled recipe operations in Settings and New sandbox, even if Settings has closed.
  Cancellation and definite refusal leave those messages alone. A destination or file chosen after Settings has gone
  exports or imports nothing, and a notice says so.
- R-818J3: An import is refused while a Settings save, Test, Clear or Delete a close waits for, a leftover list's Delete
  question or Delete, a recipe Delete not yet answered, a **Clear cache** started since Settings opened and still
  running, an unanswered Tensorlake key question, a launch or a host-registry change is in flight. If another question,
  dialog or menu covers the transfer when the file is chosen, import nothing and post a notice. A launch is refused
  while an import is out. During inspection, moving on (R-8E0C9) prevents the question opening and the page says so. A
  path that is not valid UTF-8 is refused before sending, and a blocker that needs a deletion, or this machine's own
  host never having connected to this Farhelm or having an unresolved identity conflict (R-CC2S1), withholds the
  confirming answer.

## Rules

### R-QSAZ4: The roster of shared preferences

Besides the session list's order, last selection, visits and compact-row choice (the session-list part), the shared helm
preferences carry: terminal web-link click ownership; the quick-launch template name and number-key bindings; the
session-confirmation opt-out; the quick-launch naming choice; terminal-frame coloring; the desktop download-opening
types; automatic remote-host updates; and whether host setup or host removal confirmation should be skipped after an
explicit permanent answer. The idle auto-suspend timeout for billed environments is shared too. Appearance, sidebar
width, terminal text size, rail expansion, the sound switches, Announcements and upgrade-highlight dismissals are shared
helm preferences too (their own parts). Voice dictation shares its shortcut, preamble and pinned microphone through the
helm. Only the shortcut and preamble travel in a configuration export (R-CC2S1). The list is not exhaustive: a feature
part that makes a choice a helm preference adds it.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::each_switch_saves_its_own_preference_field_under_the_preferences_key,
review

### R-NYP2Z: Helm-wide host confirmation choices

The two host confirmation choices (skip host setup confirmation, skip host removal confirmation) apply to every host and
client of this helm. Existing controls that have a natural place in the main UI stay there rather than moving into
Settings.

enforced_by: review

### R-6R5W6: No per-client copies

The helm pushes its preferences to the window when it connects and whenever they change, and the window writes one on
change, so a window opens in the same order and on the same session after a reconnect as before it.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/tests.rs::rows_follow_the_pushed_order_and_the_selection_follows_its_session,
review

### R-FF3JB: No per-client persistence

Per-client persistence means a desktop state file, or anything that lets two clients remember different answers. It is
not wanted for these shared preferences, including Announcements and upgrade-highlight dismissals and the host rail's
expansion.

enforced_by: review

### R-A39SS: Changes reach the open window live

A change to these preferences, by an agent or the command line included, reaches the open window as it happens.
Automatic session selection chooses from the visits as the helm last pushed them, template shortcuts read their bindings
on each invocation, and the desktop helm reads the current file-opening list for each hover and open request.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::an_open_dialog_follows_a_change_made_elsewhere_with_its_help,
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::the_template_rows_follow_the_pushed_preferences_while_open_and_at_each_opening,
review

### R-EJJ1R: GUI writes never undo agent or CLI changes

The command line and the agent skill are a fully supported surface alongside the GUI, also while a GUI is open, so a GUI
write must not undo a change an agent or the command line made while that view was open. The view's display may lag
until the next interaction.

Exceptions: GUI saves of launch templates and of number-key bindings are last-write-wins (R-TSDZ2); and an explicit
confirmed configuration import, which replaces all portable configuration (R-5YFKT).

enforced_by: review

### R-C4076: Checkout settings saves are guarded

A save of a checkout folder or the post-clone command carries the stored value the editor loaded; this includes Use
default on a host's folder. The helm refuses the save if that field has changed. On any refusal, keep the typed draft
and reason through the reload and any read failure. Editing and saving resume only after a successful read. Show any
changed stored value beside the draft. A general Save cannot authorize replacing that value until the user has
explicitly chosen to keep the edit against it.

enforced_by: test:crates/farhelm-helm/src/checkout_config.rs::a_stale_global_folder_save_cannot_overwrite_a_cli_edit,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_stale_post_clone_save_waits_for_a_fresh_base_before_editing_again,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_refused_use_default_keeps_a_typed_override,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_refused_use_default_without_typing_follows_the_saved_override

### R-ZAXXN: The default for a failed GUI save

By default, the GUI reports a failed save, discards the attempted change, and starts the next view or save from what the
helm reports.

Exceptions: best-effort saves (R-D9AFP, R-WTXW1 and the others the global part lists) are not reported; where a draft
stays editable, as in the Templates editor and Credentials, the user can correct it and save again.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_save_restores_the_stored_value_and_shows_the_error_beside_the_switch,
review

### R-9VCZC: No automatic retry

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::a_refused_write_keeps_the_stored_order_and_shows_nothing,
review

### R-D9AFP: Best-effort helm-side preferences

Saving the helm-side preference for list order, last selection, compact layout, or the feedback contact is best effort:
a failure is logged but not surfaced. A helm that lost the preference falls back to the defaults. When the save fails,
the choice stays in effect only until the next read from the helm and is never resent. This is an exception to R-ZAXXN.

Why: losing next-launch convenience must not turn a choice that already took effect into a failed current operation.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::a_refused_write_keeps_the_stored_order_and_shows_nothing,
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::a_refused_compact_write_keeps_the_stored_density_and_shows_nothing,
review

### R-WTXW1: Best-effort layout preferences

enforced_by: test:crates/gui/farhelm-gui/src/sidebar/tests.rs::a_refused_write_shows_what_the_helm_stores,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_refused_text_size_falls_back_to_the_stored_one,
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::a_refused_expansion_leaves_the_rail_as_stored_and_shows_nothing

### R-GP73S: Failed saves that revert and say so

When the newest save fails, these settings put back the saved choice and show an adjacent error: quick-launch naming,
terminal-frame colors, terminal link-click behavior, trust-hint visibility, the host setup and removal confirmation
choices, idle auto-suspend, turning the session-confirmation opt-out on, the voice shortcut and the microphone choice.

Changing the voice shortcut or choosing a microphone saves immediately. Settings shows the error under the control. The
session's bottom bar and recording pill keep the previous input on failure and show the reason in a dismissible window
notice. The picker closes on selection and the recording may have ended before the reply arrives. The preamble is a
separate form (R-2743Q).

Exceptions: a trust hint's Don't show again save that fails after its session has left the screen is best effort and
surfaces no error (R-CJ2QS). A host dialog's permanent answer has no switch beside it to show the error, so its failed
save shows in Hosts, or while Hosts is closed in a window notice that opens the setting (R-9BKQW) and goes once that
choice is on.

Why: for the host confirmation choices and opt-out-on there is no optimistic copy, so a failed save never took effect,
and silence would hide why the switch snapped back.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_save_restores_the_stored_value_and_shows_the_error_beside_the_switch,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_link_choice_shows_the_stored_choice_and_a_failure_line,
test:crates/gui/farhelm-gui/src/settings/tests.rs::idle_auto_suspend_refusal_reveals_the_restored_custom_duration,
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::an_unsaved_dont_ask_again_posts_a_notice_that_opens_its_setting,
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::the_unsaved_dont_ask_again_notice_goes_once_the_choice_is_on,
test:crates/gui/farhelm-gui/src/hosts/remove/tests.rs::an_unsaved_dont_ask_again_for_removal_posts_a_notice, review

### R-MX3GK: An unsaved choice applies nowhere else

For quick-launch naming, terminal-frame colors, terminal link clicks, the voice shortcut and the microphone choice, only
the control the user changed may show the new choice before it is saved (R-GP73S). Mounted terminals and later actions
use the helm's saved choice throughout, so they can never use one whose save failed. Where another rule says that such a
choice applies at once, it means as soon as it is saved, in every open terminal. In particular, all three microphone
pickers agree on the helm's saved choice once a save has failed (R-KJ5VF).

enforced_by: review

### R-FN7TM: Superseded save results are silent

When a newer choice has been made since a save was sent, that older save's result (success or failure) neither reports
an error nor reverts the newer choice.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/status/tests.rs::a_newer_choice_in_settings_or_elsewhere_retires_the_failed_save,
review

### R-P8E54: An unsaved trust-hint choice

A mounted hint never follows the pending choice of a Settings switch, only the saved one. Its own **Don't show again**
hides it while that save is out, and a refused save brings it back (R-0G3BT). Reopening Settings while a trust-hint save
is pending does not keep a choice alive that then fails, or inherit the closed dialog's alert.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::the_band_follows_only_the_stored_dismissal, review

### R-AP3N5: The Settings sections

The gear at the foot of the host rail opens a settings dialog. Its left sidebar groups **Sessions**, **Appearance**,
**Terminal**, **Voice**, **Notifications**, **Credentials**, **Export & import** and **App** under **General**. App
appears only in a desktop app whose updater is active. **Where sessions run** holds **Hosts**, **Checkouts**,
**Containers**, **Recipes** and **Tensorlake**. **Agents** has a page for every launch agent, and an agent without
controls has a page that says so. Bash and Zsh are shell choices, not agent pages. **Custom agents** has a page for each
registered custom agent and **+ Add custom agent**.

The **Codex (Farhelm)** page marks the integration experimental and explains that Codex handles sign-in on the session
host. It links to the shared folder trust switch under **Codex** and warns about automatic trust even with that switch
off (R-83YSA, R-C8CGS).

The searchable **Claude (Farhelm)** page explains what to install on the session host and links to **Allow Claude
(Farhelm)** and folder trust under **Claude Code**.

Why: an agent without controls still has a page so users looking for that agent can find it and know they have reached
the right place.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::the_dialog_lists_only_the_sections_this_build_has,
test:crates/gui/farhelm-gui/src/settings/tests.rs::codex_direct_links_to_the_one_folder_trust_switch,
test:crates/gui/farhelm-gui/src/settings/tests.rs::claude_direct_requires_explicit_account_consent,
test:crates/gui/farhelm-gui/src/settings/tests.rs::app_is_listed_under_general_while_the_desktop_updater_runs, review

### R-XAMK5: Allow Claude (Farhelm)

Settings → Agents → Claude Code and the first interactive launch show the same question. It explains that the official
Agent SDK runs the installed Claude Code with the session host's account settings, that charges may apply and that the
user accepts responsibility for any risk under Anthropic's subscription terms. It links to Anthropic's guidance. Opening
the link leaves the question open.

Keep the question busy during the save. A preference update alone cannot continue a launch. Show a failed save in the
question and leave retry to the user. A changed draft or destination requires a new press even if the setting was saved.
The stored choice belongs to this helm (R-PD0XZ).

If the user turned Claude (Farhelm) off, ask again on an interactive Restart before stopping anything. Skip session
confirmations cannot enable the SDK. After saving, recheck the session, host, launch and current preference. The answer
grants no additional permission to stop work. Bulk and unattended operations cannot enable Claude.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::claude_direct_requires_explicit_account_consent,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::claude_restart_keeps_running_when_enabling_fails,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::claude_restart_checks_the_saved_choice_before_stopping,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::claude_restart_does_not_follow_a_changed_session,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::claude_consent_continues_the_original_launch_once,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::claude_consent_counts_input_during_the_save,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::claude_consent_does_not_follow_a_replaced_host, review

### R-N04HD: The Settings sidebar and page heading

The selected row's solid selection fill comes with a white-tinted tile. The selected page's heading stays above its
scrollable content and shows its icon, name, description and scope. Notifications keeps **Sounds** and **ntfy alerts**
sub-headings.

enforced_by: review

### R-4YYYY: The Settings layout

The dialog keeps one height across sections, capped by the window. The header, footer and search field stay in place
while the page and the section list scroll independently. At 620px wide and below, the dialog shows either the selected
section or the list, and **‹ Settings** returns to the list.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_frame_keeps_one_size_across_sections_capped_by_the_window,
test:crates/gui/farhelm-gui/src/settings/tests.rs::long_settings_navigation_scrolls_without_moving_search_or_page,
review

### R-7GS15: Where Settings opens

Trust hints focus the agent's trust switch when it is available.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_gear_opens_settings_at_sessions_with_focus_on_its_first_switch,
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_trust_hint_entry_point_focuses_its_agents_switch_once_known,
review

### R-9BKQW: Buttons that open the setting a message names

The messages include the launcher's guidance and refusal when the catalog has no compatible recipe, both opening the top
of Recipes. They also include the launcher's refusal after Launch for a missing Tensorlake API key or SSH key, or for a
recipe whose sandbox size is invalid, whose disk is too small for its snapshot or whose setup details are unavailable;
Restart with's refusal after Restart for a custom agent that was deleted (unless Farhelm can't register its ID again) or
no longer supports resumption; New sandbox's setup line, while a key is missing (R-DHHS2); Add host's line about a
missing Tensorlake API key (R-Y8MF7); a changed host identity, where the SSH destination can be edited; a failed What's
new opt-out; and a failed "don't ask again" for host setup or removal, when it is reported in a window notice. In the
Restart menu, only lost resumption has the entry (R-3TSBX).

For a deleted registration, the button opens **Add custom agent** with focus on **Display name**. It fills in the
session's required ID only on an empty form, preserving any existing draft. Typing a display name leaves that ID alone.
Opening the page saves nothing and leaves **Supports session resumption** unchecked. The supplied ID alone counts as no
edit, as does clearing the form. Neither shows an edited dot or prompts on close.

The refusal about unavailable setup details goes away without a recheck, and the next Launch gives it again if it still
holds; a launcher waiting behind its notice keeps it (R-G2CDR). Other settings keep their own rules: the checkout folder
is reread only while its setup is needed (R-S17GV), and turning on sandbox creation without asking is never granted to a
launcher that is already open (R-H5QV0). While Add host asks for a Tensorlake API key, it reads the account again when
Settings closes, so a key saved there brings up its sandbox form without another click (R-Y8MF7).

If the launcher's setup line, empty recipe guidance or refusal alert loses its Settings button while it has focus or
focus would return to it, use **Open Settings → Recipes** in New sandbox (R-X40DV) and **Cancel** elsewhere. This
applies to changes pushed while Settings is open, including during a saving close, to the close itself and to the
account read that follows. Another Enter must never land on **Build snapshot** or **Launch**. A click that left focus
elsewhere still returns there (R-DK175), and the read leaves focus where the user moved it (R-8E0C9).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::first_recipe_returns_to_safe_control,
test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_refused_opt_out_offers_its_setting,
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::an_unsaved_dont_ask_again_posts_a_notice_that_opens_its_setting,
test:crates/gui/farhelm-gui/src/hosts/remove/tests.rs::an_unsaved_dont_ask_again_for_removal_posts_a_notice,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_refusals_button_opens_the_setting_it_names,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_recipe_fix_under_settings_keeps_enter_off_launch,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_late_account_fix_leaves_focus_in_the_command,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_refusal_no_setting_fixes_has_no_button,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_ssh_key_button_gets_focus_once_the_account_answers,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::closing_settings_drops_the_refusal_about_missing_setup_details,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_launcher_behind_its_notice_keeps_the_refusal_through_settings,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_setup_lines_button_lands_on_a_missing_key_only,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::closing_settings_opened_from_add_host_returns_focus_where_it_was_in_add_host,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::without_a_key_the_body_opens_settings_and_reads_the_account_again_when_it_closes,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::turning_resumption_back_on_from_the_refusal_readies_restart_with,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_deleted_agents_refusal_leads_to_add_custom_agent,
test:crates/gui/farhelm-gui/src/hosts/remedies/tests.rs::a_changed_identitys_remedy_opens_host_settings,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_changed_identitys_card_opens_host_settings, review

### R-JAXZF: Focus after Settings closes

Settings opens, for example, from the gear or the Settings button in a hook hint; focus returns to that button only when
it held focus before the opening (R-DK175).

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::escape_and_both_close_controls_return_focus_to_where_it_was_before_settings_opened,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::closing_settings_opened_from_add_host_returns_focus_where_it_was_in_add_host,
review

### R-JTDBW: Settings search

The **Search** field sits above the section list. Outside **Agents**, search skips built-in agent names in lists
generated for settings such as the waiting alert and Blocked agents under **Notifications**. Those lists can't put
Notifications ahead of an agent's own page in a name search. Ordinary substring matches still count ("Pi" in "Topic").

The waiting switch indexes synonyms for the prompts Farhelm can detect across the built-in agents (questions, approvals,
folder-trust prompts). For these synonyms alone, a match must start a word, including after a hyphen. "folder-tr" and
"trust" match "folder-trust", but "omp" doesn't match "prompts". Results follow section order, so a search for "trust"
or "folder trust" finds the waiting alert under **Notifications** before the trust settings under **Agents**.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::settings_search_narrows_sections_and_reports_their_match_counts,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::voice_search_targets_each_control,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::waiting_search_finds_the_supported_prompts,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::waiting_prompt_prefixes_keep_omp_out_of_the_waiting_results,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::folder_trust_finds_the_waiting_alert_before_agent_settings,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::agent_names_find_the_agents_own_settings_first,
test:crates/gui/farhelm-gui/src/settings/ntfy.rs::waiting_terms_follow_the_available_capabilities

### R-BD379: The search shortcut

enforced_by:
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::the_search_shortcut_reaches_the_field_from_dialog_fallback_focus,
test:crates/gui/farhelm-gui/src/settings/tests.rs::ctrl_f_keeps_focus_in_a_settings_field_at_its_end

### R-2KR14: Opening a search result

The results are grouped in cards by section, with matching words emphasized and the current result marked with the
selection fill.

A result for a control moves focus to it. Some results are for a group: **Grace period**, **Priority**, **Quiet hours
priority**, **Containers not on this helm** and **Cached repositories**. Those scroll the group into view and leave
focus in the search field. A credential list moves focus to its **Add**.

Choosing a Credentials result while a credential editor is open shows the overview and keeps the draft. **Resume editing
credential** sits at the top to go back to it. Because the open editor makes **Add** unavailable, choosing a credential
list then shows the top of the overview with focus in the search field.

A help entry, and a group or page-level list drawn first on its page (**Sounds**, **Color theme**, the **Terminal** link
choice, **Recipes** and **Container hosts**), show the top of the section with focus in the search field. So does a
control that is unavailable or still loading (including **Sandboxes not on this helm** without a saved Tensorlake key).
If that control becomes available before the user does anything else (R-8E0C9), it then takes focus.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::search_reveals_notification_groups_without_leaving_search,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::search_reveals_empty_lists,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::search_reveals_credentials_without_losing_the_editor,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::tensorlake_search_waits_for_the_account,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::tensorlake_search_uses_copy_but_skips_unavailable_refresh,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::command_search_focuses_the_command,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::search_skips_hidden_sections_and_enters_the_selected_switch,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::idle_auto_suspend_search_reveals_the_picker,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::a_top_result_reveals_the_start_of_the_current_scrolled_page,
review

### R-X1F3D: Escape in search

enforced_by:
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::escape_restores_the_prior_section_and_close_controls_close

### R-EV4ZQ: Section switches keep work

Section buttons follow the platform's normal Tab rules.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::switching_sections_keeps_a_pending_save_and_a_failure_line,
test:crates/gui/farhelm-gui/src/settings/tests.rs::an_unsaved_draft_survives_a_section_switch_and_goes_with_the_dialog,
review

### R-2743Q: How Settings saves

The idle auto-suspend picker in **Hosts** saves immediately. It offers **Off**, **15 minutes**, **30 minutes**, **1
hour**, **2 hours** and **4 hours**. It shows the default of **30 minutes** when unset and the exact number of minutes
for a custom duration saved through the API.

On **Voice**, the shortcut and microphone choice save immediately (R-GP73S). The preamble saves with the footer's Save.
The recipe and credential editors place their own actions in the footer as well. For Checkouts, the same Save writes the
changed folder and command in order.

While a page or closing Save runs, the credential, recipe and custom agent editors keep an eligible footer Save busy and
ignore presses. A Save already disabled for another reason stays disabled. The recipe leave question has its own
disabled answer (R-H6N07).

A click on a switch that saves at once is ignored if the switch changed by itself after the mouse button went down. The
next click acts on the value the switch then shows. Keys and a screen reader's press work as usual. This covers a host's
permission and Tailscale switches too (R-G8CKR), so letting go of the button never grants a permission the user was
removing.

In Settings and Host settings, only the switch and its short label are click targets for an immediate switch change. The
explanation stays selectable and copyable without changing the setting, including during a save.

enforced_by: test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::credential_save_waits_for_a_page_save,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::recipe_save_and_leave_wait_for_a_page_save,
test:crates/gui/farhelm-gui/src/settings/tests.rs::custom_agent_save_waits_for_a_page_save,
test:crates/gui/farhelm-gui/src/settings/tests.rs::each_switch_saves_its_own_preference_field_under_the_preferences_key,
test:crates/gui/farhelm-gui/src/settings/tests.rs::idle_auto_suspend_saves_only_minutes_and_blocks_import_and_close,
test:crates/gui/farhelm-gui/src/settings/tests.rs::one_checkout_save_writes_both_changed_fields_in_order,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_click_held_while_a_choice_changes_saves_nothing,
test:crates/gui/farhelm-gui/src/settings/tests.rs::copying_switch_help_keeps_focus_and_cancels_a_waiting_close,
test:crates/gui/farhelm-gui/src/settings/tests.rs::previewing_a_setting_plays_only_the_chosen_sound,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_held_click_cannot_undo_space_on_the_app_switch,
test:crates/gui/farhelm-gui/src/settings/tests.rs::copying_tunnel_help_neither_asks_nor_revokes_consent,
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::copying_the_billing_explanation_does_not_skip_confirmation,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::copying_tailscale_help_leaves_the_route_and_focus_alone,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::copying_tailscale_help_after_selecting_the_destination,
test:crates/gui/farhelm-gui/src/settings/tests.rs::copying_checkout_help_after_selecting_the_command,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::selecting_help_releases_both_directions_of_a_block_selection,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::selecting_permission_help_cancels_a_waiting_close_without_toggling,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_click_held_while_a_permission_changes_grants_nothing, review

### R-NR1D5: Closing waits for outstanding work

Closing, from Escape or either Close control, first waits for a save (the check before a Tensorlake key's save
included), Test, Clear or Delete still out, a switch's save included. During a configuration transfer (R-5YFKT), a
request to close Settings does nothing. Recipe builds and deletes, leftover cleanup, clearing a host's cached
repositories, Create SSH key and turning on lingering for a container host (R-8A4M7) carry on by themselves and do not
hold it. A refusal among the awaited operations keeps Settings open on its page, and any input in the meantime cancels
that close.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::escape_waits_for_a_switch_save_then_closes,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::clear_cache_refuses_import_but_allows_close,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_switch_save_keeps_a_waiting_close_open_on_its_page,
test:crates/gui/farhelm-gui/src/settings/tests.rs::input_after_a_waiting_close_cancels_it,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_export_leaves_drafts_and_ignores_close,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_import_keeps_settings_modal_through_replacement,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::a_close_waits_for_the_check_and_stops_at_its_question,
review

### R-NS0X3: The unsaved-changes question

After any outstanding work (R-NR1D5), closing with unsaved changes asks once. If a Save from a page or the close
question failed after the user moved on, left no unsaved edit and its page hasn't been on screen since, show that page
with its error first. The next close goes on as usual once the page has been shown.

The question names the affected forms, each custom agent draft by its own name. When the affected forms are on one page,
that page is shown behind the question. Otherwise the shown page stays. If work that holds a close starts under the
question, **Discard** waits for it and asks again after success (R-NR1D5). A reload can match a refused checkout edit
while the question is open (R-8YPQ2). If that failure is still unseen on Discard, with no work out and no new or changed
draft (R-7HPJ6), discard the listed edits and stay open on the failure unless a delivery report comes first.

An unseen credential delivery report yields to unsaved edits, including a refused custom agent draft. Once no edits
remain, Close shows the top of Credentials once. On Discard with no work out and no new or changed draft, discard the
listed edits first and show that overview ahead of any unseen refusal that now has no draft. That refusal stays marked
for the next Close.

While a recipe's Delete is out, the question leaves out that recipe's unsaved edits. If the Delete fails after Settings
has closed, they are gone. Accepted, because the user has just agreed to delete the whole recipe.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_close_question_names_each_custom_agent_draft_and_stays_put,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_matching_reload_under_the_close_question_preserves_the_unseen_failure,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_close_shows_an_unseen_refusal_before_it_closes_or_asks,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_closing_save_leaves_search_hiding_its_page,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::two_drafts_on_credentials_show_that_page_behind_the_close_question,
test:crates/gui/farhelm-gui/src/settings/tests.rs::discard_waits_for_an_independent_preference_save_and_asks_again,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::discard_drops_only_listed_drafts_before_showing_a_checkout_refusal,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::discarding_a_refused_add_reveals_missed_hosts,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::unseen_delivery_survives_a_section_switch_until_escape,
test:crates/gui/farhelm-gui/src/settings/tests.rs::discard_retires_a_closing_save_failure_before_showing_a_checkout_refusal,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::discard_drops_a_listed_recipe_and_its_delete_question,
test:crates/gui/farhelm-gui/src/settings/tests.rs::discard_restores_a_saved_agent_and_keeps_its_delete_question,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::discard_leaves_a_recipe_being_deleted_alone_after_a_checkout_refusal,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_close_while_the_delete_is_out_closes_at_once

### R-MBG7X: A close that saves

A close that saves sends the saves one at a time. The first failure stops the saves and keeps Settings open. Show the
failed form with its error. If an earlier save missed hosts, the later failure still comes first. Drawing Credentials
between replies leaves the report marked for a later close. Two different unsaved Tensorlake keys leave Settings open on
Credentials with a message to save the desired key first. A Tensorlake key whose save has to ask first keeps Settings
open on its page with that question. An earlier refused Save that left no unsaved edit (R-NS0X3), if nobody has seen it,
keeps Settings open once the saves are done, and they stand. Show that failure unless something else keeps Settings open
first (including R-56SP9), in which case a later close shows it.

Once no failure, key conflict or question, changed draft, newer dialog or other work (R-56SP9) stops the close, an
unseen delivery report keeps Settings open ahead of an earlier refusal with no draft. Show the top of Credentials once
if the user waited. Otherwise identify the report in place.

Throughout the sequence, eligible editor Save buttons stay busy and the recipe leave question disables Save. Otherwise
an editor could save before its turn and the close could miss a delivery warning or repeat a refused request.

All these page changes apply only if the user waited. For every reason a saving close stops, including a changed draft
or a form busy with Test or Clear, judge moving on from the question's Save or the latest Close or Escape asking again
(R-8E0C9). If the user moved on, leave their page, search, focus and text alone (R-V4P1S). Keep the result on its own
page and identify the problem and page in Settings even during search. An unseen refusal that left no edit waits for a
later close.

The close does not resume by itself. If the Tensorlake key question is already open when the user chooses **Save** on
closing, Settings stays open on it. **Discard** drops the typed key and the question with it.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_close_save_does_not_send_a_token_typed_after_the_question,
test:crates/gui/farhelm-gui/src/settings/tests.rs::close_save_stops_at_the_first_failure_and_shows_that_page,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_matching_reload_under_the_close_question_preserves_the_unseen_failure,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_closing_save_leaves_typing_in_checkouts,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_closing_save_leaves_search_hiding_its_page,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_click_without_a_focus_change_still_counts_during_a_closing_save,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_second_close_renews_the_request_to_see_a_refusal,
test:crates/gui/farhelm-gui/src/settings/tests.rs::close_save_leaves_unlisted_forms_and_later_versions_unsaved,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_closing_save_leaves_a_test_running_in_notifications,
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::a_key_clear_blocks_the_closing_save_without_interrupting_search,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_successful_closing_save_can_close_after_a_click,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::missed_hosts_do_not_interrupt_search,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::fixing_a_refused_add_preserves_unseen_delivery,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::discarding_a_refused_add_reveals_missed_hosts,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::a_later_key_question_leaves_focus_in_search,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::missed_hosts_take_precedence_over_an_unseen_checkout_refusal,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::discard_drops_the_key_question_before_showing_a_checkout_refusal,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::missed_hosts_reported_while_closing_keep_settings_on_the_overview,
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::closing_with_two_different_key_drafts_never_chooses_one,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::a_closing_save_stops_at_the_key_question

### R-7HPJ6: Answers apply to the drafts they started with

The close answers apply to the drafts listed when the question opened, and a page Save to the drafts it started with. A
listed draft the user discards before its turn is not sent and stops nothing: the other drafts are still saved, and a
closing Save then closes Settings unless something else keeps it open. A checkout edit whose stored value was read again
after a refusal (R-C4076) counts as changed, even if neither the text nor the stored value differs.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::close_save_leaves_unlisted_forms_and_later_versions_unsaved,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_draft_discarded_during_a_closing_save_is_skipped_and_the_close_goes_on

### R-56SP9: A newer dialog keeps Settings open

An unanswered Tensorlake key question, an open inline Delete confirmation or a pending leftover Delete in the Tensorlake
or Containers leftover lists, or a **Clear cache** started since Settings opened and still running, keeps Settings open
when a closing save finishes so that no question is dismissed unanswered and any in-dialog failure stays visible.
Ordinary Escape or Close still does not wait for leftover cleanup or a **Clear cache** (R-NR1D5). The user closes
Settings again after finishing with the newer action.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_completed_close_save_keeps_the_newer_tunnel_question,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::clear_cache_started_during_a_closing_save_keeps_settings_open,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_close_save_does_not_close_over_work_started_while_it_ran,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_closing_save_keeps_settings_open_under_a_sandbox_delete_question,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_closing_save_keeps_settings_open_while_a_leftover_delete_is_out,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_closing_save_keeps_settings_open_under_a_question_left_on_another_page,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::an_ordinary_close_and_a_discard_do_not_wait_for_a_leftover_delete,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::a_closing_save_stops_at_the_key_question,
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::a_closing_save_preserves_a_clear_question_over_an_empty_field

### R-T2QB1: A form's own Delete confirmation does not hold Settings open

Beyond R-2805S (a save chosen for that form takes the unanswered confirmation away): a form's own Delete confirmation in
its pinned footer does not count as a dialog awaiting input under R-56SP9, so it never keeps Settings open after a
closing save.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_close_save_takes_an_unanswered_delete_question_away,
review

### R-V4FJX: The helm is a nearby remote for Settings

For Settings edits and saves, the helm is presumed a low-latency, ordinarily reliable remote. Do not add asynchronous
flows to Settings editing to account for a helm far away, or notices that outlive the dialog, just so someone can move
on before a helm round trip settles.

enforced_by: review

### R-32JTB: Waiting for a round trip is accepted

Making someone wait for that round trip after Save or a similar action, before Settings closes or an editor is left, is
accepted, not a defect.

enforced_by: review

### R-5YFKT: Export & import

**Export configuration…** saves the file R-CC2S1 describes through the Save panel. Saved credentials go in only when
**Include credentials (unencrypted)** is checked; it starts unchecked each time Settings opens, and while checked a
danger banner says the file is not encrypted, what it holds, and to delete it after the move. If Settings has gone by
the time the user chooses a destination or a file in the Save or Open panel (as on a reset), nothing is exported or
imported and a notice says so. Cancelling the panel says nothing. The page warns that only same-version imports are
guaranteed. The export help explains that the file leaves out session groups, pins and their order, mutes, read marks
and recent folders, including those on remote hosts.

Beside the credentials choice, **Include SSH host outbound tunnels** starts unchecked each time Settings opens. Explain
that once the imported SSH hosts connect, they can reach those local services on the new machine. The explanation is
accessible (R-R6TZG) and Settings search finds the option (R-JTDBW). Export uses both choices as shown when clicked
(R-DT3YT), and both opt-in checkboxes are disabled while a Save or Open panel, an export, an inspection, or an import is
active on the page.

**Import configuration…** has the helm inspect a file from the Open panel and asks first (R-D49ES), starting on Cancel
(R-4PAGG). The question warns that even importing this machine's own export loses remote sessions' group memberships,
pins and pin order, mutes, read marks and the list of recent remote folders. Its confirming answer is **Replace
configuration**, or, when another version wrote the file, **Import anyway** under a blunt warning. A confirmed import
replaces the configuration as R-CC2S1 says (blockers and Take over included) and resets desktop localhost tunnel
consent, closing those tunnels (R-Z0J91). Once an import may have replaced it, the question closes and other pages read
it again, dropping the drafts it named; when the helm's answer leaves it unknown whether the import committed (a lost
connection, a server error), the page says the configuration may have been replaced, never that nothing was imported.

Refuse either transfer with a reason while work a close waits for or a closing Save is running. From the press through
the native panel, work, import question and outcome, keep Export & import modal. Block all other Settings input,
including queued input and closing, without replay. Show progress. Cancelling the picker keeps the prior result.
Starting a new check clears the old Import result. Export leaves drafts alone.

Show terminal failures, including uncertainty after closing the import question, until acknowledged with OK. Keep
definite replacement refusals in the question (R-D49ES). Return to the same page with each card's own result in view
when it changes. When a result and button won't fit, show the result, or its top if even that won't fit. Keep long
messages readable by scrolling. Restore focus under R-DK175 and R-EN4P4. Reset and covered or interrupted imports follow
R-YBFYG and R-818J3. If import succeeds or may have replaced the configuration, clear earlier messages from settled
recipe operations in Settings and New sandbox, even if Settings has closed. Cancellation and definite refusal leave
those messages alone. An uncertain import can therefore hide a useful error. Retrying the recipe operation can show it
again.

Why: moving to a new laptop otherwise means redoing every host, template, recipe and agent by hand.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::export_asks_where_to_save_and_sends_the_credentials_choice,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_queued_recipe_delete_refuses_import_after_reopening_settings,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::possible_replacement_forgets_only_settled_recipe_results,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::abandoning_an_import_keeps_the_recipe_refusal,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_import_clears_the_always_update_failure_after_settings_is_gone,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::export_and_import_explain_what_remote_sessions_lose,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::both_transfers_refuse_while_a_save_is_out,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::transfers_block_settings_from_the_press_until_the_panel_returns,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_export_leaves_drafts_and_ignores_close,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_import_keeps_settings_modal_through_replacement,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_failed_export_waits_for_a_fresh_ok,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_long_export_failure_scrolls_before_ok,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_refused_import_keeps_the_question_open_with_the_helms_reason,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::each_card_keeps_its_own_result,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::cancelling_the_file_picker_keeps_the_import_result,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_long_export_path_is_revealed_without_its_button,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_long_import_refusal_is_visible_after_cancel,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_refusal_before_any_change_keeps_drafts_and_records_the_reason,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_same_version_import_starts_on_cancel_and_sends_the_inspected_digest,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_version_mismatch_warns_bluntly_and_only_its_answer_accepts_the_mismatch,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_import_that_may_have_replaced_the_configuration_says_so_and_closes_the_question,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::the_credentials_checkbox_starts_unchecked_each_time_settings_opens,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::ssh_tunnel_export_requires_a_presented_opt_in,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::the_tunnel_checkbox_starts_unchecked_each_time_settings_opens,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::the_export_opt_ins_are_locked_from_the_save_panel_until_the_export_ends,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::the_export_opt_ins_are_locked_while_an_import_file_is_picked_and_inspected,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_opt_in_clicked_before_the_export_press_is_drawn_does_not_change,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_opt_in_unchecked_right_before_export_shows_what_the_export_carries,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_choice_made_after_a_reset_does_nothing_and_says_so,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_old_panels_answer_leaves_a_new_opening_of_settings_alone,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_transfer_that_goes_ahead_takes_down_an_old_panels_notice,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::the_notices_about_a_dropped_transfer_are_spoken, review

### R-818J3: What refuses a configuration import

**Import configuration…** and the question's confirming answer refuse, with the reason, while a Settings save, Test,
Clear or Delete that a close of Settings waits for (R-NR1D5), a launch or a host-registry change is in flight (R-0762X);
while an import is out, the launcher refuses a launch in turn. An unanswered Tensorlake key question, an inline Delete
question open in the Containers or Tensorlake leftover list, a Delete it started that is still out, or a **Clear cache**
started since Settings opened that is still running, refuses them too, since the import drops those pages and would
dismiss the question unanswered or lose the outcome (R-2805S, R-56SP9). If another question, dialog or menu covers the
transfer when the file is chosen, import nothing and post a notice. A file or destination path that is not valid UTF-8
is refused before sending. If the user moves on during the inspection, no question opens and the page says so (R-51X61).
A recipe Delete that has not been answered also refuses **Import configuration…** and the confirming answer, even if
Settings was closed and reopened since it started. It could still be waiting behind other requests and would then delete
an imported recipe of the same name. A recipe build, or a Delete still cleaning up after its answer, does not refuse the
press. The helm's inspection names it as work to wait for (R-TV26A). Two kinds of blocker withhold the confirming answer
(R-D49ES). A sandbox, a container, or a recipe's built images or unfinished work has to be deleted, which the open
question leaves no way to do. This machine's own host never having connected to this Farhelm, or having an unresolved
identity conflict (R-CC2S1), may need Take over or another step in Hosts. It clears once that host connects or its new
identity is adopted, also while the question is open, but the open question does not see that, so the user chooses the
file again.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::an_import_is_refused_at_the_answer_and_at_the_press_while_other_work_is_out,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_queued_recipe_delete_refuses_import_after_reopening_settings,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::clear_cache_refuses_import_but_allows_close,
test:crates/gui/farhelm-gui/src/settings/tests.rs::idle_auto_suspend_saves_only_minutes_and_blocks_import_and_close,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::an_import_is_refused_while_a_leftover_delete_question_is_open,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_path_that_is_not_utf8_is_refused_before_anything_is_sent,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_blocker_the_user_must_clear_withholds_the_confirming_answer,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_is_refused_while_this_machine_is_a_duplicate_of_an_ssh_host,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_failed_retry_keeps_an_import_blocked_after_a_local_mismatch,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_skewed_retry_keeps_an_import_blocked_after_a_local_mismatch,
test:crates/farhelm-helm/src/config_routes_tests.rs::adopting_the_local_identity_allows_an_import_before_reconnection,
test:crates/farhelm-helm/src/config_routes_tests.rs::reviving_the_local_actor_keeps_an_import_blocked_after_a_mismatch,
test:crates/farhelm-helm/src/manager.rs::a_retry_after_failed_setup_sends_the_newly_recorded_identity,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_skewed_local_identity_does_not_block_import,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::moving_on_while_the_file_is_checked_opens_no_question,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_chosen_file_the_helm_refuses_says_so_in_view,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_long_import_refusal_is_visible_after_cancel,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_file_chosen_under_an_approval_cards_dialog_imports_nothing,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::an_import_waits_for_the_key_question,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::clear_holds_the_other_form_and_import_until_cancelled,
review
