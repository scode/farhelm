# Session launcher: internals

Rules for changing the launcher itself: its questions, the permission escalation notice, recent setups, the folder, host
and model fields, custom flags, More options, the command pane, the folder default, waking a host, the repository list
and refused creates. Most of these are user-visible details below the product parts' level; the code under
`crates/gui/farhelm-gui/src/launcher/` documents the mechanisms. What the launcher must do for template dispatch (set
the open-launcher slot each time it is shown, R-0QTCA; mark a launcher started unseen and hand a quick-launched session
to `templates::name_quick_launched`, R-J3WHH; keep its own checks' authority over a prepared draft, R-AFV1Z) is stated
in the templates INTERNALS.

## Summary

**Questions**

- R-ZZS4P: The hook-setup answer continues the launch only if the answered launch was available and its destination
  still matches; otherwise a successful save asks for a fresh press beside the launch button.
- R-ZS29Q: The hook-setup question's "Launch without" makes no settings write.
- R-0Y1C2: The launcher's Set up and launch confirmation uses the prompt's inline fallible answer to wait for the
  setting to save before starting the session.
- R-MN60Z: Settings and the launcher's first-pick question write the setting through the same route, and the launcher
  sends a launch that accepted setup only after a successful write.
- R-SK9D8: A launch answer can act only once its source warning has been shown; the YOLO answer carries that permission
  through a setting write or a preview wait, the hook-setup answer through its setting write.
- R-NGHY8: A hook-setup answer that continues while the checkout preview is still loading is refused until a fresh press
  after the preview is ready; the YOLO answer waits for the preview instead.

**Permission escalation notice**

- R-TBNWK: The escalation check runs on completed agent-switch transactions, including cross-agent model picks and
  search, and a template is compared after its full replay.
- R-T7TEN: Between harnesses the check compares effective permissions; before the first harness only an explicit
  permission choice can trigger it.
- R-T0FGA: Switching to or from a shell makes no escalation comparison.
- R-VBMRS: The one escalation notice keeps the complete pre-switch draft and raw editor ownership, never retry intent,
  connection evidence or cache contents.
- R-VWK8B: Undo invalidates browse and preview work in flight and retires the draft's ordinary create or replace
  authority.
- R-188T6: Notice generations fence queued Undo, dismiss and expiry; a new launcher opening or prefill clears the
  notice, so no other source's draft is restored.
- R-V6FWR: The banner shows for eight seconds counted only while neither hovered nor focused, and keeps counting while
  the window is inactive.
- R-HQQK0: When the notice's controls go away, focus returns through the launcher's existing focus helper.

**Recent setups**

- R-2J498: Recent setups group a complete selection by canonical destination and effective permission, so an omitted
  YOLO default and an explicit YOLO row are one setup.
- R-WJ053: Legacy launch rows without a canonical destination keep their own spelling as a distinct group.
- R-Z9J65: Recent setups sort by frequency, descending, the newest retained occurrence breaking ties.
- R-RSGN2: An omitted model or effort is part of a selection's identity, not a wildcard that merges explicit choices.

**Folder field and folder check**

- R-392EN: Automatic folder checks are serial: an edit never admits a second outstanding check, and the latest
  destination goes out when the current check answers.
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
- R-6F4V1: An untouched folder is seeded once per opening or host change, from the first reply for that target; a later
  re-read never reseeds it.
- R-XH3G1: Launch waits for an untouched folder's default, except a Launch press that wakes a host uses the default
  shown at the press; a hidden quick launch waits for history on the current connection.
- R-P46SB: An unreadable recent-setups reply makes the default folder `~`, and a hidden quick launch then opens New with
  an explanation instead of launching.
- R-JDHR5: Whether the folder default is still waiting is part of the draft; a permission Undo restores it and it
  settles from the reply current then.

**Model field**

- R-CE2QH: The model field is a bounded combobox over the selected harness's catalog that can reveal other harnesses'
  rows suffixed with their harness, and accepts a custom ID only after an explicit harness choice.
- R-95K17: Enter applies an arrow-highlighted model row over the typed text, so a half-typed filter never becomes a
  custom ID.
- R-JE7NV: Model rows are not tab stops: Arrow and Enter reach them through the input's active descendant, and Tab
  leaves the field.
- R-KT8B8: Composer search lists older catalog matches under their own heading, still offers past-launch matches, and
  keeps headings out of the keyboard's option indices.

**Wrapper prefix, custom flags and More options**

- R-VZFNF: The wrapper prefix is a raw shell-style draft under More options; invalid text stays in the input and blocks
  launch or save rather than silently becoming no prefix.
- R-56NCB: Switching agent type loads that type's remembered prefix words (a custom agent's are its registration's);
  Clone, Replace with and recent setups use the prefix stored in their selection.
- R-6928T: Restart with keeps its own raw prefix input and updates its selection only after the text parses, so an
  invalid edit cannot be sent.
- R-9C8NF: The editable custom-flags text is kept separate from the parsed words, so malformed quotes stay repairable
  without submitting a different command.
- R-7EHPA: More options is view state: folding it keeps its text inputs and draft values.
- R-K8DSQ: The More options summary renders escaped values separately and shows the wrapper in the terminal face.
- R-MP85E: The request prerequisites drive More options' inline warnings, which reveal the affected field even while
  Launch shows an earlier refusal.
- R-VK3W5: After a correction the More options disclosure stays open until the user closes it.

**Command field and pane**

- R-RJ347: The launcher's command field is the dialog frame's control heading; its rocket and Return hint share the
  input's focus outline and send clicks to its editor, and Close stays aligned to the input.
- R-S6TPM: Query notices and refusals have their own bounded scrolling area by the command field, visible at any form
  scroll position.
- R-SSYB3: At a wide size the launcher has two independently scrolling regions, the command pane painting the narrow
  popover's grouped search rows; narrow windows keep the popover.
- R-DTNEW: The pane's keyboard highlight follows the setup or template identity without taking focus from the editor,
  and picks resolve that identity again at dispatch.
- R-KSDXN: A stale-choice refusal clears the highlight and closes results with the query intact, so its warning shows
  below the field.
- R-N11WK: Tab, Escape and outside clicks first clear the highlight or close results before the dialog handles
  dismissal; repeats of an Escape that cleared the empty pane's highlight keep the form open.
- R-HVQ8T: Held-field reasons come from the same rules as template application, including the no-op treatment of equal
  held values.
- R-GCKJP: The form remembers the last applied template or setup across hand edits; Reset clears that mark and
  permission Undo restores the earlier one.
- R-84YN8: The launcher footer keeps its own bounded notices and names the launch target through the main action's
  accessible name.

**Command tab**

- R-NTGC2: Of the built-in agent types, the Command tab's declared agent type offers only those a command launch may
  declare: no shell (R-8TXJ4) and no directly integrated agent (R-YHNGN); None, Custom and registered custom agents stay
  (R-XR5J9).

**Restart with**

- R-AVXBQ: Restart with offers a directly integrated agent's launch, which has no resume command, by the launch's stream
  kind, and words its required conversation field by stream kind so it holds in every capture state the app cannot tell
  apart: no claim of a resume command or of a capture either way, a call for a launch whose agent can continue the
  conversation, and a pointer to the error of a start or Restart that could not continue a conversation for the ID.

**Host picker**

- R-FXEER: The host picker is a button with a list on the layer manager's non-focusing popover, so focus and every key
  stay on the button.
- R-88QMK: In the host picker, Up, Down, Home and End browse without committing, Enter or Space picks, Escape, a press
  outside or focus leaving close without a choice, and Enter on the closed picker presses the main action under the
  choice controls' Enter rule (a held Enter never launches).
- R-VEBV5: Host picker typeahead matches a case-insensitive name prefix, restarts after a one-second pause and cycles on
  a repeated letter.
- R-1H5PE: Browsing the host picker never changes the draft; only a pick does, re-seeding a folder the user has not
  typed or picked.
- R-GHNGD: Picking the host already chosen re-seeds nothing, so it cannot re-seed a Clone's folder.

**Initial prompt**

- R-2KSKJ: The initial prompt is a separate optional draft field; the agent tab's template snapshot keeps it when the
  agent is unset or supported, and a request needs a selected supported agent.
- R-WZ9QD: Recent setups leave the prompt alone, Clone and Replace prefills clear it, templates keep an empty prompt
  edit distinct from absence, and permission Undo restores it.

**Waking a host**

- R-0MWZD: Each window's launcher owns its wake: it sends the ordinary Resume under a deterministic request tag of its
  own, one per wake, and waits for pushed host state on the same installation before it sends the create.
- R-NADRT: A failed outcome under the launcher's own tag ends the wake at once with the helm's reason unless the host
  already connected; other tags' outcomes, and a ready one under its own, change nothing.
- R-4EK5D: The launcher retries only the busy marker, once a second within a shared 60-second budget that the accepted
  request and the provider's Resuming phase pause.

**The repository list**

- R-MN0BY: The launcher reads the repository list once on opening and filters it locally; a failed read still permits
  manually entered owner/repo pairs.

**Refused creates**

- R-QH0VN: Launchers drop a create identity on the definitely-unaccepted marker, so fixing a missing folder and pressing
  Launch again starts a fresh attempt; an uncertain or partly successful attempt is never treated as settled.

## Rules

### R-ZZS4P: When the hook-setup answer continues

enforced_by: test:view_tests.rs::hook_setup_success_continues_the_launch_once,
test:folder_default_tests.rs::hook_setup_reports_the_save_after_the_user_edits_the_destination

### R-ZS29Q: Launch without writes nothing

enforced_by: review

### R-0Y1C2: Set up and launch waits for the save

The fallible answer is the prompt's inline contract for an answer whose own write can fail.

enforced_by: test:view_tests.rs::hook_setup_launch_waits_for_consent_and_keeps_the_one_off_answer, review

### R-MN60Z: One setting route, written before launching

Beyond R-MDAXG (Set up and launch saves the setting before launching), the launcher and Settings use the same route, and
only a successful write lets the launch go.

enforced_by: test:view_tests.rs::hook_setup_success_continues_the_launch_once, review

### R-SK9D8: Answers act after their source warning

Each launch answer can act once its source warning has been shown. The YOLO answer carries that permission through a
setting write or a wait for the checkout preview: it waits for a loading preview and then submits
(`Launcher::submit_or_wait_for_preview` in `crates/gui/farhelm-gui/src/launcher/view/checkout.rs`). The hook-setup
answer carries it through its setting write, and a loading preview refuses it (R-NGHY8).

enforced_by: test:replace_with_tests.rs::a_hook_setup_answer_keeps_the_replace_warning_it_showed, review

### R-NGHY8: A loading preview refuses a continuation

A hook-setup answer that continues while a connected checkout's preview is still loading is refused, and the user must
press Launch again after the preview is ready (`continue_launch` in
`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs`). The YOLO answer is not refused this way; it waits for the
preview (R-SK9D8).

enforced_by: review

### R-TBNWK: When escalation is checked

A template's explicit permission is a deliberate choice, not an automatic fallback, so the comparison runs after the
template's full replay, not after each inner edit.

enforced_by: test:draft_tests.rs::a_cross_agent_model_pick_can_raise_the_banner,
test:escalation_tests.rs::a_cross_agent_model_pick_shows_the_escalation_banner, review

### R-T7TEN: What the escalation check compares

Beyond R-2456G (the banner on an automatic move to a more dangerous permission), effective permissions include passive
memory seeds; before the first harness a passive memory seed or a displayed default cannot trigger the notice.

enforced_by: test:draft_tests.rs::the_first_agent_escalates_only_a_deliberate_choice, review

### R-T0FGA: Shells skip escalation

Why: a shell has no permission mode.

enforced_by: review

### R-VBMRS: What the notice keeps

enforced_by: test:escalation_tests.rs::an_escalating_switch_shows_the_banner_and_undo_restores_the_draft, review

### R-VWK8B: Undo retires in-flight authority

enforced_by: review

### R-188T6: Notice generations

Undo also checks the live launcher opening generation, so a mounted Clone or Replace reseed cannot receive another
source's saved draft.

enforced_by: test:escalation_tests.rs::a_later_switch_clears_the_banner, review

### R-V6FWR: The banner's eight seconds

Beyond R-2456G (the banner, its timing and motion), the slide and the permission outline's fade are the component
layer's one-shot transitions keyed on the banner's generation, and the eight seconds are a ticker deadline
(`crates/gui/farhelm-gui/src/launcher/view/escalation.rs`).

enforced_by: test:escalation_tests.rs::the_banner_shows_eight_seconds_unless_hovered_or_focused, review

### R-HQQK0: Focus after the notice

The controls are Undo and dismiss; focus is returned, not dropped.

enforced_by: review

### R-2J498: How recent setups group

Ordinary recents and search-result recents use the same grouping.

enforced_by: test:recents_tests.rs::an_omitted_default_and_its_explicit_value_are_one_setup,
test:recents_tests.rs::aliases_group_by_canonical_folder

### R-WJ053: Legacy rows stay apart

No mutable folder projection is consulted and no aliases are guessed.

enforced_by: review

### R-Z9J65: Recent setup order

enforced_by: test:recents_tests.rs::frequency_then_recency_and_three_at_most

### R-RSGN2: Omitted model or effort is identity

An omitted model or effort stands for the saved harness default.

enforced_by: test:recents_tests.rs::default_and_explicit_models_and_two_folders_stay_apart

### R-392EN: Folder checks are serial

An admitted check is not cancelled by a later edit; an unchanged destination is checked once. The launcher keys each
check by `CheckKey` (folder and connection), arms a deadline 150 ms out (`CHECK_AFTER`), and keeps an answer only while
it still names the key it asked about (`crates/gui/farhelm-gui/src/launcher/view/folder_check.rs`).

enforced_by: test:folder_check_tests.rs::checks_are_serial_and_a_stale_answer_is_discarded,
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

enforced_by: test:draft_tests.rs::new_waits_for_its_folder_default_once

### R-XH3G1: Launch waits for the default

enforced_by: test:folder_default_tests.rs::new_waits_for_the_hosts_last_folder_and_starts_there,
test:folder_default_tests.rs::a_quick_launch_waits_out_of_sight_for_the_hosts_last_folder, review

### R-P46SB: An unreadable reply

enforced_by: test:folder_default_tests.rs::a_failed_history_read_settles_on_home,
test:folder_default_tests.rs::a_quick_launch_without_the_hosts_history_shows_new

### R-JDHR5: The waiting default is part of the draft

A permission Undo restores the whole draft from before the switch.

enforced_by: review

### R-CE2QH: The model combobox

Beyond R-98DHP (picking another harness's model switches harness; custom IDs need an explicit harness), the list is the
selected harness's catalog filtered by the typed text, and the full list suffixes each foreign row with its harness.

Why: this keeps known ownership visible while preserving the custom-model contract without a separate disclosure.

enforced_by: test:view_tests.rs::show_all_lists_every_agents_models_and_picking_one_switches_the_agent,
test:model_tests.rs::model_options_filter_and_keep_harness_defaults,
test:model_tests.rs::a_borrowed_catalog_is_offered_as_the_borrowers_own,
test:view_tests.rs::antigravity_acp_offers_antigravitys_models_as_its_own

### R-95K17: Enter takes the highlighted model

enforced_by: test:view_tests.rs::the_model_list_filters_and_enter_picks_the_highlighted_row,
test:model_tests.rs::model_enter_target_distinguishes_navigation_and_draft_semantics

### R-JE7NV: Model rows are not tab stops

Why: blur closes the list, so a tabbable row would unmount under the keyboard and drop focus out of the surrounding
dialog.

enforced_by: test:view_tests.rs::leaving_the_model_field_closes_its_list, review

### R-KT8B8: Older models in search

Headings use the existing suggestion-list label.

enforced_by: test:search_tests.rs::older_model_search_groups_known_rows_and_keeps_past_launches,
test:view_tests.rs::the_model_list_heading_keeps_older_rows_keyboard_selectable

### R-VZFNF: The wrapper prefix is a raw draft

`LauncherState` and template snapshots hold the parsed words.

enforced_by: test:view_tests.rs::a_wrapper_prefix_that_does_not_parse_is_said_at_once, review

### R-56NCB: Which prefix a switch loads

A switch between two custom agents loads their remembered words the same way by hand or by template.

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

### R-RJ347: The command field in the frame heading

Mode guidance can wrap beneath that row.

enforced_by: review

### R-S6TPM: Query notices have their own area

enforced_by: review

### R-SSYB3: The wide command pane

The wide layout is `DialogFrame` with two scrolling regions; the pane uses the search's default row and ordering, and
its empty state reads the ordinary history filter and template catalog. Narrow windows use the existing popover and
field anchor.

enforced_by: review

### R-DTNEW: The pane's highlight follows identity

enforced_by: test:recents_view_tests.rs::focus_follows_the_setup_when_the_rows_change,
test:search_view_tests.rs::a_custom_agent_rename_keeps_its_search_highlight, review

### R-KSDXN: A stale choice keeps the query

enforced_by: test:recents_view_tests.rs::clicking_a_withdrawn_empty_pane_recent_warns

### R-N11WK: Dismissal order in the command pane

enforced_by: test:search_view_tests.rs::a_held_escape_clears_the_template_highlight_without_closing_the_launcher,
test:search_view_tests.rs::a_held_escape_closes_inline_results_without_discarding_the_launcher, review

### R-HVQ8T: Held-field reasons

A held-field reason says why a held field cannot change.

enforced_by: test:search_view_tests.rs::restart_with_refuses_a_held_field_and_says_why, review

### R-GCKJP: The applied-template mark

The mark records an applied template with its edits, or the setup that filled the form.

enforced_by: review

### R-84YN8: The footer

enforced_by: test:view_tests.rs::the_launch_action_names_its_target_without_a_footer_summary, review

### R-NTGC2: The declared agent type offers only declarable types

For the built-in types, the list asks `LaunchHarness::declarable_by_command`, the same answer the create and template
refusals use.

Why: a create declaring any other type is refused, so offering one would only lead to a refusal after Launch.

enforced_by: test:view_tests.rs::the_commands_agent_type_offers_only_declarable_types

### R-AVXBQ: Restart with for a directly integrated agent

This is how the launcher delivers R-0B625's directly integrated half. The editor's baseline (`RestartBaseline::of`) and
the menu's greyed reason (`entry::restart_with_reason`) both ask `SessionLaunch::has_resume`, which answers for a
directly integrated agent by `AgentKind::stream_kind`. They ask the same question so the menu never offers an entry that
opens nothing, and neither names a harness (R-48XTJ).

The conversation field is required while the session's offer is not `resume`, the only thing the app knows about the
capture. For a terminal agent that means nothing resumable is captured. For a directly integrated agent it can mean,
among other states the app cannot tell apart, that nothing is captured yet (the agent never answered its first session
request), that the current run's agent can continue no conversation and so captures none, or that the session keeps a
conversation an earlier run captured which its current run cannot continue, whose ID the failed Restart's error names
(the supervisor's `direct_agent` R-A6JEC). While the current run can continue no conversation, the supervisor refuses a
Restart with the same launch, named or not (R-A6JEC; `service/core` R-8J5JV). So the field's explanation is chosen by
stream kind in `view/more_options.rs`. The directly integrated one is worded to be true in every state: Farhelm has no
conversation it can resume, the conversation entered needs a launch whose agent can continue it, and the error of a
start or Restart that could not continue a conversation names the ID to enter.

What the editor offers such a launch is the launcher's ordinary per-harness answer (R-V600X), so a Restart with cannot
send a choice the launcher would refuse; Antigravity (ACP) has no Custom permission.

enforced_by: test:restart_with_tests.rs::a_direct_agents_restart_with_requires_a_conversation_while_none_can_be_resumed,
test:restart_with_tests.rs::a_direct_agents_restart_with_needs_no_conversation_once_it_can_resume,
test:restart_with_tests.rs::a_direct_agents_restart_with_offers_the_launchers_own_choices,
test:restart_with_tests.rs::restart_with_names_why_it_is_not_offered,
test:draft_tests.rs::restart_with_is_offered_for_a_directly_integrated_launch

### R-FXEER: The host picker keeps focus

The picker is `crates/gui/farhelm-gui/src/launcher/view/host_picker.rs`, a single-choice list.

enforced_by: test:view_tests.rs::the_host_picker_browses_with_arrows_and_enter

### R-88QMK: Host picker keys

Beyond R-D5KC3 (the picker's keyboard list), a press outside or focus leaving also closes without a choice, and Enter on
the closed picker follows the choice controls' Enter rule.

enforced_by: test:view_tests.rs::the_host_picker_browses_with_arrows_and_enter,
test:launch_tests.rs::a_held_enter_on_the_closed_host_button_never_launches, review

### R-VEBV5: Host picker typeahead

Beyond R-D5KC3 (typeahead finds a name), the prefix match, the one-second restart and cycling.

enforced_by: review

### R-1H5PE: Browsing changes nothing

Beyond R-QNDMB (changing the host re-seeds an untouched folder), browsing alone never changes the draft.

enforced_by: test:draft_tests.rs::a_host_change_reseeds_only_an_untouched_folder, review

### R-GHNGD: Picking the same host

The code is `LaunchDraft::choose_host`.

enforced_by: review

### R-2KSKJ: The initial prompt field

Beyond R-EA1D2 (an initial prompt is sent once at creation and never stored), the prompt is its own draft field.

enforced_by: test:view_tests.rs::prompt_and_conversation_rows_follow_the_agents_capabilities,
test:request_tests.rs::a_prompt_the_agent_cannot_take_stays_out_of_the_body

### R-WZ9QD: What keeps or clears the prompt

Templates replay the shared application result.

enforced_by: test:draft_tests.rs::a_recent_setup_keeps_the_typed_prompt, review

### R-0MWZD: The launcher owns its wake

The tag is the process ID, the time the app minted its first tag and a counter, with no randomness.

Why: the helm keeps only the latest tagged outcome per host and grants nothing for a tag, so no randomness is needed.

enforced_by: test:wake_tests.rs::the_launchers_resume_carries_one_tag_per_wake,
test:wake_tests.rs::a_wake_uses_the_fresh_connection_and_the_unsuffixed_host_name, review

### R-NADRT: Wake outcomes under the launcher's tag

Beyond R-HPPWE (a failed own Resume returns the draft at once with the reason), the outcome is read from the hosts list,
and only the launcher's own tag counts.

enforced_by: test:wake_tests.rs::a_late_resume_failure_keeps_the_provider_diagnosis, review

### R-4EK5D: Retrying a busy host

Beyond R-6J06Y (the launch keeps retrying within one minute while another operation holds the host), only the busy
marker is retried, once a second.

enforced_by: test:wake_tests.rs::a_busy_wake_retries_then_fails_on_a_new_suspension, review

### R-MN0BY: One repository read per opening

The list is the helm's recent repositories (R-HZ6W7). The launcher reads it once when it opens and filters it locally in
Repository and `gh:` search, without another request. A failed read still permits a typed `owner/repo` pair to be
chosen.

enforced_by: test:checkout_tests.rs::repository_history_loads_on_open_and_enter_picks_a_filtered_match,
test:checkout_tests.rs::a_typed_pair_is_chosen_when_repository_history_fails,
test:checkout_tests.rs::gh_search_offers_recent_repositories_and_a_valid_typed_pair

### R-QH0VN: A create the helm proves unaccepted is settled

The marker is the helm's `create_unaccepted` (`HelmMarker::CreateUnaccepted`). The GUI sends no request keys (R-8BYNK),
so the identity the launcher drops is the attempt itself: a refusal carrying the marker reads as not launched, and the
next press of Launch, once the missing folder is repaired, sends a fresh create with the same draft. A refusal without
the marker is not treated as settled, so recovery after an uncertain or partly successful attempt is unchanged.

enforced_by: test:replace_with_tests.rs::replace_with_can_retry_the_unchanged_draft_after_a_folder_refusal,
test:launch_tests.rs::a_create_the_host_never_accepted_is_not_launched,
test:launch_tests.rs::a_timed_out_create_comes_back_without_not_launched
