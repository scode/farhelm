# Session launcher: internals

Rules for changing the launcher shell: the folder field and its default, the host picker, More options, the wrapper
prefix and custom flags, the initial prompt, the repository list, the footer, the Command tab's agent type, older models
in search, and what the shell's own files do for launch answers, permission escalation and Restart with. The rest of
launch dispatch, search, the model field and recent setups is in `launch/`, `search/`, `model/` and `recents/`. Most of
these are user-visible details below the product parts' level; the code under `crates/gui/farhelm-gui/src/launcher/`
documents the mechanisms. What the launcher must do for template dispatch (set the open-launcher slot each time it is
shown, R-0QTCA; mark a launcher started unseen and hand a quick-launched session to `templates::name_quick_launched`,
R-J3WHH; keep its own checks' authority over a prepared draft, R-AFV1Z) is stated in the templates INTERNALS.

## Summary

**Folder field and folder check**

- R-392EN: Automatic folder checks are serial: an edit never admits a second outstanding check, and the latest
  destination goes out when the current check answers. Refresh the folder after a refused Claude (Farhelm) create or
  replacement. Keep the last resolved path until the next successful lookup for that key. Discard outstanding replies on
  refresh and withhold checkout hints until rechecked. Require a fresh press after showing a changed target, including
  the first resolution for Replace with or an open YOLO question.
- R-K306Y: Automatic folder checks share the supervisor's two browse workers with manual Browse, so a hung mount can
  stall Browse on that host until it answers (known gap).
- R-V3TH6: The folder field's dropdown floats on the layer manager's non-focusing popover, so focus and every key stay
  in the field.
- R-4KRJE: No folder row is highlighted until an arrow key moves to one, so Enter with nothing highlighted launches the
  typed path.
- R-GTHSB: A recent folder suggestion stays bound to the installation whose history offered it.
- R-0ASCM: Folder labels escape peer text and are at most 36 characters, a leading ellipsis never cutting an escape; the
  full escaped path is the accessible name and hover help.
- R-0JG2N: New takes the open session's folder from the store with its installation, even when the sidebar's filter
  hides that session.
- R-3MP7K: For a fresh checkout the Folder line shows the accepted preview's path and stays read-only until an explicit
  existing-folder action; a failed preview shows an empty path with an error.

**Folder default**

- R-BE3BQ: A host's default folder is the `cwd` of its newest launch row with neither a GitHub repository nor a
  disposable environment target.
- R-6F4V1: An untouched folder is seeded once per opening or host change, from the first reply for that target available
  while the form shows the host's folder, not a new environment's home or a managed checkout; a later re-read never
  reseeds it.
- R-XH3G1: Launch waits for an untouched folder's default, except a Launch press that wakes a host uses the default
  shown at the press. A hidden launch waits for history on the current connection only if its default uses history
  (R-FB2G4).
- R-P46SB: An unreadable recent-setups reply makes the default folder `~`, and a hidden launch relying on that history
  then opens New with an explanation instead of launching.
- R-JDHR5: Whether the folder default is still waiting is part of the draft; a permission Undo restores it and it
  settles from the reply current then.

**Wrapper prefix, custom flags and More options**

- R-VZFNF: The wrapper prefix is a raw shell-style draft under More options; invalid text stays in the input and blocks
  launch or save rather than silently becoming no prefix.
- R-56NCB: Outside direct template application (R-JAC03), switching agent type loads that type's remembered prefix words
  (a custom agent's are its registration's). Clone, Replace with and recent setups use the prefix stored in their
  selection.
- R-6928T: Restart with keeps its own raw prefix input and updates its selection only after the text parses, so an
  invalid edit cannot be sent.
- R-9C8NF: The editable custom-flags text is kept separate from the parsed words, so malformed quotes stay repairable
  without submitting a different command.
- R-7EHPA: More options is view state: folding it keeps its text inputs and draft values.
- R-K8DSQ: The More options summary renders escaped values separately and shows the wrapper in the terminal face.
- R-MP85E: The request prerequisites drive More options' inline warnings, which reveal the affected field even while
  Launch shows an earlier refusal.
- R-VK3W5: After a correction the More options disclosure stays open until the user closes it.

**Host picker**

- R-FXEER: The host picker is a button with a list on the layer manager's non-focusing popover, so focus and every key
  stay on the button.
- R-88QMK: In the host picker, Up, Down, Home and End browse without committing, Enter or Space picks, Escape, a press
  outside or focus leaving (switching apps does not count, R-D5KC3) close without a choice, and Enter on the closed
  picker presses the main action under the choice controls' Enter rule (a held Enter never launches).
- R-VEBV5: Host picker typeahead matches a case-insensitive name prefix, restarts after a one-second pause and cycles on
  a repeated letter when no name starts with the longer prefix.
- R-1H5PE: Browsing the host picker never changes the draft; only a pick does, re-seeding a folder the user has not
  typed or picked.
- R-GHNGD: Picking the host already chosen re-seeds nothing, so it cannot re-seed a Clone's folder.

**Initial prompt**

- R-2KSKJ: The initial prompt is a separate optional draft field; the agent tab's template snapshot keeps it when the
  agent is unset or supported, and a request needs a selected supported agent.
- R-WZ9QD: Recent setups leave the prompt alone, Clone and Replace prefills clear it, templates keep an empty prompt
  edit distinct from absence, and permission Undo restores it.

**The repository list**

- R-MN0BY: The launcher reads the repository list once on opening and filters it locally; a failed read still permits
  manually entered owner/repo pairs.

**Footer and Command tab**

- R-84YN8: The launcher footer keeps its own bounded notices and names the launch target through the main action's
  accessible name.
- R-FSGZE: On a push, Settings close or subsequent account read, check the setup, empty recipe and refusal buttons last
  drawn, even if temporarily hidden under Settings. Name a safe fallback (R-9BKQW, R-RW94D) unless a template removed
  the control (R-ESBSE).
- R-0ECGQ: When a push takes away **Keep sessions running**, the launcher uses the same focus recovery as build rows
  (R-RW94D), naming **More options** on Agent or **Save as template** on Command (R-8A4M7).
- R-NTGC2: Of the built-in agent types, the Command tab's declared agent type offers only those a command launch may
  declare: no shell (R-8TXJ4) and no directly integrated agent (R-YHNGN); None, Custom and registered custom agents stay
  (R-XR5J9).

**Older models in search**

- R-KT8B8: Composer search lists older catalog matches under their own heading, still offers past-launch matches, and
  keeps headings out of the keyboard's option indices.

**Launch answers, permission escalation and Restart with**

- R-SK9D8: A launch answer acts only after its source warning is shown; YOLO carries that permission through setting
  writes or preview waits, hook-setup through its setting write.
- R-MC5FK: While the launcher's open YOLO question's host write is out, a template press changes nothing; once an edit
  retires the question, presses apply again, since a retired question's write launches nothing (the launcher itself
  stays held until the write settles, R-JGR7C, R-Y0FQK).
- R-TBNWK: Escalation checks run on completed agent-switch transactions and template batches that switch agents or reset
  permissions to an agent's default (including cross-agent model/search picks and full template replays).
- R-T7TEN: Between harnesses compare effective permissions, except that an agent no longer offered counts with the
  permission the draft holds, or its own default while it holds none (detail); before the first harness only explicit
  choices trigger it.
- R-T0FGA: Switching to or from a shell makes no escalation comparison. A visible batch compares its starting and ending
  agents. A direct sequence uses R-5RZZ4, skipping shell comparison points (R-4XYRN).
- R-AVXBQ: Restart with identifies directly integrated agents by stream kind. Claude (Farhelm) requires a Resume offer
  and never takes an ID. For other direct agents the offer decides whether an ID is required. When it is, explain that
  Farhelm can't resume automatically and a failed restart may show the ID it tried. For Codex (Farhelm), even when the
  field is optional, require a saved root on this host in this folder and tell the user to stop any other session using
  it first.

## Rules

### R-392EN: Folder checks are serial

An edit leaves an admitted check running. Check an unchanged destination once unless a Claude (Farhelm) create or
replacement was refused. Then check again on reopening, since the same alias may now resolve elsewhere (R-FEC0R).
Discard outstanding replies. Until a new check succeeds, a retry still carries the last resolved path for this key, even
if the folder went missing. That path alone cannot confirm a checkout hint. Show a changed target before accepting a
press on it. For Replace with and for answers to an open YOLO question, show even the first resolution before accepting
the press. The launcher keys each check by `CheckKey` (folder and connection), arms a deadline 150 ms out
(`CHECK_AFTER`), and keeps an answer only while it still names the key it asked about
(`crates/gui/farhelm-gui/src/launcher/view/folder_check.rs`).

enforced_by: test:view_tests.rs::claude_retry_checks_the_same_alias_again,
test:view_tests.rs::claude_reconnect_retires_a_press_on_the_resolved_folder,
test:replace_with_tests.rs::claude_replace_waits_for_the_resolved_folder,
test:view/latest.rs::refresh_retires_the_read_but_keeps_the_target,
test:folder_check_tests.rs::checks_are_serial_and_a_stale_answer_is_discarded,
test:view/latest.rs::an_answer_for_a_stale_key_is_dropped

### R-K306Y: Shared browse workers

enforced_by: review

### R-V3TH6: The folder dropdown floats

The dropdown (`crates/gui/farhelm-gui/src/launcher/view/folder_list.rs`) offers the chosen host's recent folders and two
resets, floating under the field rather than sitting in the dialog's flow.

Why: an in-flow list removed as the field lost focus resized the dialog between press and release, moving Launch away
before its click.

enforced_by: test:folder_list_tests.rs::a_press_on_launch_uses_the_typed_folder_with_its_list_open,
test:folder_list_tests.rs::focusing_the_folder_lists_recent_folders_and_resets

### R-4KRJE: No folder row starts highlighted

Beyond R-9XP79 (Enter picks a highlighted entry, or launches with none), no row starts highlighted.

enforced_by: test:folder_list_tests.rs::enter_takes_a_highlighted_row_and_otherwise_launches

### R-GTHSB: Recent folders keep their installation

Beyond R-EJQPF (a folder from a host's history stays bound to its installation), this covers suggestions in the folder
dropdown.

enforced_by: test:folder_default_tests.rs::a_recent_folder_from_the_folder_list_refuses_launch_on_a_retargeted_host,
test:folder_default_tests.rs::a_recent_folder_click_after_a_retarget_keeps_the_offering_installation,
test:draft_tests.rs::a_history_folder_stays_on_its_installation

### R-0ASCM: Folder labels

enforced_by: test:folder_list_tests.rs::labels_keep_the_end_without_splitting_an_escape,
test:folder_list_tests.rs::a_folder_heading_keeps_focus_and_a_cut_row_shows_its_full_path

### R-0JG2N: New beside an open session

The code is `crates/gui/farhelm-gui/src/launcher/entry.rs`.

enforced_by: test:folder_default_tests.rs::new_beside_an_open_session_waits_for_nothing, review

### R-3MP7K: The checkout Folder line

The draft's editable `cwd` seed is never presented as a fresh-checkout path, neither before the preview is accepted nor
after a preview fails.

enforced_by: test:checkout_tests.rs::a_refused_preview_says_why_and_shows_no_path, review

### R-BE3BQ: The host's default folder

The default comes from the same recent-setups reply the launcher reads for the target.

enforced_by: test:recents_tests.rs::the_remembered_folder_is_the_newest_plain_folder_launch

### R-6F4V1: The default seeds once

A later re-read happens after a reconnect, for example.

enforced_by: test:draft_tests.rs::new_waits_for_its_folder_default_once,
test:folder_default_tests.rs::a_default_behind_a_new_container_is_decided_on_the_way_back,
test:folder_default_tests.rs::a_default_behind_a_managed_checkout_is_decided_on_the_way_back

### R-XH3G1: Launch waits for the default

The open-session and history defaults (R-0JG2N, R-BE3BQ, R-6F4V1) apply to ordinary New. A direct template launch starts
with `~` already settled, even when it opens in New.

enforced_by: test:folder_default_tests.rs::new_waits_for_the_hosts_last_folder_and_starts_there,
test:folder_default_tests.rs::a_quick_launch_waits_out_of_sight_for_the_hosts_last_folder, review

### R-P46SB: An unreadable reply

enforced_by: test:folder_default_tests.rs::a_failed_history_read_settles_on_home,
test:folder_default_tests.rs::a_quick_launch_without_the_hosts_history_shows_new

### R-JDHR5: The waiting default is part of the draft

A permission Undo restores the whole draft from before the switch.

enforced_by: review

### R-VZFNF: The wrapper prefix is a raw draft

`LauncherState` and template snapshots hold the parsed words.

enforced_by: test:view_tests.rs::a_wrapper_prefix_that_does_not_parse_is_said_at_once, review

### R-56NCB: Which prefix a switch loads

In an open launcher, a switch between two custom agents loads their remembered words the same way by hand or by
template. During a direct template launch the prefix stays as composed so far (R-KQFHG).

enforced_by: test:draft_tests.rs::an_agent_switch_loads_its_remembered_wrapper,
test:draft_tests.rs::each_custom_agent_loads_its_own_remembered_wrapper, review

### R-6928T: Restart with's prefix input

enforced_by: review

### R-9C8NF: Custom flags stay as typed

The Custom flags editor keeps its raw text in the draft (`permission_flags` in
`crates/gui/farhelm-gui/src/launcher/draft.rs`), apart from the words it parses to, so text with an unclosed quote stays
in the editor to be repaired. Such text does not parse, so Launch refuses it rather than sending other words.

enforced_by: test:custom_flags_tests.rs::same_agent_choices_keep_unclosed_flags_as_typed,
test:request_tests.rs::refusals_name_the_first_thing_to_fix

### R-7EHPA: More options is view state

enforced_by: review

### R-K8DSQ: The More options summary

enforced_by: review

### R-MP85E: Prerequisites drive the inline warnings

enforced_by: review

### R-VK3W5: The disclosure stays open after a correction

Why: it keeps the field available for continued editing.

enforced_by: review

### R-FXEER: The host picker keeps focus

The picker is `crates/gui/farhelm-gui/src/launcher/view/host_picker.rs`, a single-choice list.

enforced_by: test:view_tests.rs::the_host_picker_browses_with_arrows_and_enter

### R-88QMK: Host picker keys

Beyond R-D5KC3 (the picker's keyboard list), a press outside or focus leaving also closes without a choice, and Enter on
the closed picker follows the choice controls' Enter rule.

enforced_by: test:view_tests.rs::switching_apps_preserves_the_host_choice_only_on_return_to_host,
test:view_tests.rs::the_host_picker_browses_with_arrows_and_enter,
test:launch_tests.rs::a_held_enter_on_the_closed_host_button_never_launches, review

### R-VEBV5: Host picker typeahead

Host names use the same prefix matcher as choice dropdowns (R-DB88V). The picker includes unavailable hosts in the
search (R-D5KC3).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::host_typeahead_prefers_a_doubled_prefix,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::host_typeahead_cycles_when_no_name_starts_with_both_letters,
review

### R-1H5PE: Browsing changes nothing

Beyond R-QNDMB (changing the host re-seeds an untouched folder), browsing alone never changes the draft.

enforced_by: test:draft_tests.rs::a_host_change_reseeds_only_an_untouched_folder, review

### R-GHNGD: Picking the same host

The code is `LaunchDraft::choose_host`.

enforced_by: review

### R-2KSKJ: The initial prompt field

The initial prompt has its own draft field, separate from the submitted copy (R-EA1D2, R-P62NG).

enforced_by: test:view_tests.rs::prompt_and_conversation_rows_follow_the_agents_capabilities,
test:request_tests.rs::a_prompt_the_agent_cannot_take_stays_out_of_the_body

### R-WZ9QD: What keeps or clears the prompt

Templates replay the shared application result.

enforced_by: test:draft_tests.rs::a_recent_setup_keeps_the_typed_prompt, review

### R-MN0BY: One repository read per opening

The list is the helm's recent repositories (R-HZ6W7). The launcher reads it once when it opens and filters it locally in
Repository and `gh:` search, without another request. A failed read still permits a typed `owner/repo` pair to be
chosen.

enforced_by: test:checkout_tests.rs::repository_history_loads_on_open_and_enter_picks_a_filtered_match,
test:checkout_tests.rs::a_typed_pair_is_chosen_when_repository_history_fails,
test:checkout_tests.rs::gh_search_offers_recent_repositories_and_a_valid_typed_pair

### R-84YN8: The footer

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_launch_action_names_its_target_without_a_footer_summary,
review

### R-FSGZE: Losing a Settings button

Only render records whether it drew `open_setup`, the empty recipe link or `open_fix`. The empty recipe link shares the
snapshot section's focus handle. Show at most one of those two links in the Destination card. While covered, remember a
button even if an import temporarily hides it before the push that fixes the problem. A push and `settings_closed` can
run before the next frame draws the fallback, so both check the same record. The answer to `placement::reread_account`
checks again. A template applied since the button was drawn owns recovery for the controls it removed (R-ESBSE).

Prefer the snapshot section's Settings button where the provider offers that section (keep it for the return), and
Cancel elsewhere. Use `focus::recover_in_layer_to` with the update's mark while the launcher is topmost and
`layers::return_instead_to` while covered (R-RW94D). Neither moves focus off a surviving control.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::first_recipe_returns_to_safe_control,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_recipe_fix_under_settings_keeps_enter_off_launch,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_refusals_button_opens_the_setting_it_names,
test:crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs::the_setup_button_leads_to_settings_and_gives_focus_back,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::turning_resumption_back_on_from_the_refusal_readies_restart_with,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restoring_a_commands_agent_under_settings_returns_to_cancel,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::a_push_does_not_replace_a_templates_focus_choice

### R-0ECGQ: Losing Keep sessions running

Only rendering records the host whose button was drawn. The first update that removes the button names the fallback,
even if a refusal stays on screen. An unrelated push before the next frame must leave any newer focus choice alone. If a
template applies in the same frame and keeps the container host, it can't have removed the warning. The safe control on
the resulting tab takes precedence over the search field (R-ESBSE). The same holds if the push already removed the
button before the template changed hosts. A template waiting for the catalog can also switch tabs while a dialog covers
the launcher. Update the return preference then too, since the old tab's control may no longer be drawn.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::the_lingering_button_leaves_focus_in_the_launcher_when_it_goes,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::a_lingering_button_on_command_returns_to_save_as_template,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::a_template_keeping_the_lingering_host_keeps_enter_off_search

### R-NTGC2: The declared agent type offers only declarable types

For the built-in types, the list asks `LaunchHarness::declarable_by_command`, the same answer the create and template
refusals use.

Why: a create declaring any other type is refused, so offering one would only lead to a refusal after Launch.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_commands_agent_type_offers_only_declarable_types

### R-KT8B8: Older models in search

Headings use the existing suggestion-list label.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::older_model_search_groups_known_rows_and_keeps_past_launches,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_model_list_heading_keeps_older_rows_keyboard_selectable

### R-SK9D8: Answers act after their source warning

Each launch answer can act once its source warning has been shown. The YOLO answer carries that permission through a
setting write or a wait for the checkout preview: it waits for a loading preview and then submits
(`Launcher::submit_or_wait_for_preview` in `crates/gui/farhelm-gui/src/launcher/view/checkout.rs`). The hook-setup
answer carries it through its setting write, and a loading preview refuses it (R-NGHY8).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hook_setup_answer_keeps_the_replace_warning_it_showed,
review

### R-MC5FK: No template press during the YOLO host write

The hold on template presses follows the open question, not the write: an edit that retires the question also retires
the only launch the write could send, so a template applied afterwards cannot race it.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::the_launcher_holds_still_while_stop_asking_is_out,
review

### R-TBNWK: When escalation is checked

An explicitly named permission mode set by the template that makes the switch or reset is a deliberate choice (whereas a
`permissions: null` reset to default can itself trigger escalation), not an automatic fallback, so the comparison runs
after that template's full replay, not after each inner edit. For several templates applied together, R-4XYRN says which
drafts are compared and R-5RZZ4 which permission counts as chosen directly.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::a_cross_agent_model_pick_can_raise_the_banner,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::a_cross_agent_model_pick_shows_the_escalation_banner,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::the_last_reset_compares_with_the_start_of_the_batch,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_reset_warns_even_in_restart_with, review

### R-T7TEN: What the escalation check compares

Beyond R-2456G (the banner on an automatic move to a more dangerous permission), effective permissions include passive
memory seeds; before the first harness a passive memory seed or a displayed default cannot trigger the notice. An agent
no longer offered cannot be launched, so its side of the comparison is the permission the draft holds, which search can
set to one that agent never offered (R-6HS4Y), or that agent's own default while the draft holds none.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::the_first_agent_escalates_only_a_deliberate_choice,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::guarded_picked_over_a_retired_agent_still_warns_on_the_switch,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::a_retired_agents_own_default_warns_on_the_switch, review

### R-T0FGA: Shells skip escalation

A shell has no permission mode. For a batch in a visible launcher compare only the agents before the batch and after its
last switch or default-permission reset (R-4XYRN). In a direct sequence a shell between agents leaves the earlier
agents' permissions in the comparison (R-5RZZ4).

enforced_by: test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_shell_in_the_middle_does_not_hide_a_reset,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::direct_sequence_compares_every_earlier_agent, review

### R-AVXBQ: Restart with for a directly integrated agent

This is how the launcher delivers R-0B625's directly integrated half. The editor's baseline (`RestartBaseline::of`) and
the menu's greyed reason (`entry::restart_with_reason`) both ask `SessionLaunch::has_resume`, which answers for a
directly integrated agent by `AgentKind::stream_kind`. They ask the same question so the menu never offers an entry that
opens nothing, and neither names a harness (R-48XTJ).

For Claude (Farhelm), offer Restart with only on `resume` and omit the conversation field. For agents that accept a
named conversation, require the field on any other offer, even when the app shows an unsaved conversation ID (R-1DHJ0).
For a terminal agent an offer other than `resume` means nothing resumable is captured. For a directly integrated agent
it can mean, among other states the offer cannot tell apart, that nothing is captured yet (the agent never answered its
first session request), that the current run's agent can continue no conversation and so captures none, or that the
session keeps a conversation an earlier run captured which its current run cannot continue. For agents that accept a
named conversation, the failed Restart's error names the conversation it tried to open, which can differ from the one
the session kept (the supervisor's `direct_agent` R-A6JEC).

The conversation entered needs a launch whose agent can continue it. While the current run can continue no conversation,
the supervisor refuses a Restart with the same launch, named or not (R-A6JEC, `service/core` R-8J5JV). The explanation
in `crates/gui/farhelm-gui/src/launcher/view/more_options.rs` must hold in every capture state. When an ID is required,
say that Farhelm can't resume automatically and that a continuation error may name the ID that attempt used.

For Codex (Farhelm), explain the restriction beside the field even when it is optional. The ID must name a root
conversation Farhelm saved for this agent on this host in this folder. Tell the user to stop any other session using it
first. An ID in a failure message alone doesn't establish that Farhelm saved the conversation.

What the editor offers such a launch is the launcher's ordinary per-harness answer (R-V600X), so a Restart with cannot
send a choice the launcher would refuse; Antigravity (Farhelm) has no Custom permission.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::claude_restart_with_requires_capture_and_never_asks_for_an_id,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_restart_with_requires_a_conversation_while_none_can_be_resumed,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_restart_with_needs_no_conversation_once_it_can_resume,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_restart_with_offers_the_launchers_own_choices,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_names_why_it_is_not_offered,
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::restart_with_is_offered_for_a_directly_integrated_launch,
review
