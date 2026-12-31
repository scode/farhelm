+++
kind = "area"
scope = "Launcher layout and composer: Agent/Command tabs, shells group, search grammar (name:, host:, tl:, perms:...), Enter rules, vanished-choice rule, host picker keyboard behavior, custom-agent choice while loading"
+++

# The launcher and its composer

This part is what the launcher looks like and how its command field, search and keys behave while the user builds a
launch. Where a launch goes and what happens once it is submitted (folder defaults and checks, recent setups' history,
the pending launcher, navigation) is in the launcher-flow part; the agent options themselves (models, efforts,
permission modes, wrapper prefix, conversation selector) are in the launch-agent-options part; templates and quick
launch in the templates and templates-quick-launch parts; focus rules shared by every dialog in the keyboard-focus part.

## Summary

**Creating a session**

- R-RJXW9: Session creation is one action, not a wizard; the destination (existing directory or explicit managed
  checkout) is chosen independently of the agent.
- R-F485R: Project registration (metadata for a directory) is an optional convenience and never a prerequisite.
- R-RCSSY: New opens on the Agent launch kind with no agent type selected; Agent and Command are two tabs, each showing
  only its own fields, and switching keeps each tab's draft.
- R-7TR73: New normally preselects no harness or model.

**Layout of the form**

- R-9JKB8: The launcher's command field is the header's first control, with mark, mode placeholder, Close, Return hint
  and per-mode help. It names editable choices and the current action. Replace with and Restart with name the original
  session in that help and in the dialog's accessible title, or identify it by its folder and host when it has no title.
  Use its live title while listed, otherwise its title at opening. Only the visible title, or folder and host, may be
  shortened.
- R-89C82: The form is Destination card first, then underlined Agent/Command tabs; Agent chips show harness marks with a
  rule before Bash and Zsh.
- R-GRJYD: The Destination card has a Folder/Managed checkout switch and one address field with Host, path and Browse
  (layout in detail).
- R-ZHZ9W: More options folds the conversation selector and Wrapper prefix, shows set-value pills or "none set", and
  stays open while a field inside needs attention.
- R-A646P: Footer actions sit right: Cancel, quiet Reset and Save as template, then the main action with a Return key
  cap and an operation-and-target name. On the Agent tab a compact red label to the left of Cancel keeps YOLO and Custom
  permissions in view while the form scrolls, including YOLO selected or remembered before the first agent pick.
- R-E3V4R: Launcher Tab order is command field, Close, the field's messages, body, footer, then the messages below the
  footer (their controls, or the messages themselves when they hold none); New, Clone and Replace with open in the
  command field, Restart with on Cancel.
- R-169ME: Refusals, destructive warnings and the YOLO question stay next to the actions in a bounded scroll region so
  long content cannot displace them. While an inline question is open, the warning about the original session is pinned
  beside the actions, outside that region (R-6DWQA) (the save-as-template panel, its Escape order and hover help in
  detail).
- R-QXVGM: In the launcher, input refusals, request errors, and experimental-agent badges and callouts use yellow
  warning colors (except Experimental badges on accent-filled selected chips or highlighted rows, which use inverse
  contrast styling); loading messages and typing hints use ordinary text; permission danger stays red.

**The host picker**

- R-YYJ0Y: The launcher's host picker shows each ordinary host's mark and name in the list's existing order, including
  unavailable hosts labelled with their phase. In New and Clone the closed picker wraps a long name so its phase stays
  in view.
- R-D5KC3: The host picker is a single-choice keyboard list (arrows, Home and End browse, Enter or Space choose,
  typeahead, Escape closes unchanged); Enter on the closed field launches. Switching to another app and back leaves an
  open list and its highlight as they were.
- R-BN12N: The host picker is disabled for the whole launch round trip and is empty before hosts arrive.
- R-WZERZ: Session-owned environment hosts are omitted from ordinary destination choices.

**Recent setups and templates beside the form**

- R-7Y3X4: A side column shows up to three recent setups and all templates while the command field is empty; the row
  that filled the form stays marked across hand edits.
- R-X617Z: Down and Up move a keyboard highlight between the empty field and the side list; Enter applies a highlighted
  template; the list adds no Tab stops.
- R-NY78N: Replace with and Restart with show recent setups disabled with the reason.
- R-W091R: With text in the field, grouped results replace the column and the form dims but stays editable; narrow
  windows show results below the field.
- R-BW6CV: A highlighted recent setup's Custom permission flags and wrapper prefix wrap below the results in the
  terminal font, with no Tab stop; Page Up and Page Down in the command field scroll overflowing details without moving
  the highlight.

**Search grammar**

- R-T7A0N: Leading search labels (`name:`, `host:`, `harness:`, `model:`, `effort:`, `perms:`, `folder:`, `recent:`,
  `tl:`, `gh:`) filter case-insensitively; unknown labels and colons inside model IDs keep their ordinary meaning.
- R-EYQVX: Launch-composer search matches harnesses, templates (`tl:`), harness-scoped models and efforts, permission
  words, host and name actions, folders and recent setups (list in detail). In an unlabelled search where all matching
  built-in agents match only in parentheses, rank editable folders ahead of those agents and fixed folders behind them.
  Rank recent setups ahead of those agents only if a usable setup matches beyond the parenthesized suffix of its agent
  name. Otherwise put the group behind them. Keep setup order. When that group wins, highlight the first usable match
  beyond the suffix. Show unavailable folder picks disabled.
- R-6HS4Y: On the Agent tab Guarded and YOLO can be chosen before a harness (an agent no longer offered counts as none,
  but a choice equal to its default is still cleared on the switch, and while its saved Custom words are shown neither
  is offered; detail); other permission actions appear only when the harness can represent them; the Command tab offers
  none.
- R-1EK0W: Bash and Zsh appear in a Shells group after the agent chips and in their own search group; typing `bash` or
  `zsh` preselects it, and typing `shell` or `terminal` offers both with Bash preselected (a custom agent or model with
  exactly that ID comes first); Enter picks it, a second Enter launches.
- R-5N5HH: An exact family word in launcher search preselects its latest model (first matching owning harness if none
  chosen). A word naming both an agent (registration ID for custom agents) and a family picks the agent when none is
  selected; a shell or an agent no longer offered counts as none.
- R-1BKS4: `name:foo` sets the whole value as the session name; `host:foo` filters hosts and offered new environments,
  and `host:local` picks the helm-local host even if aliased; its default label is `Local (this machine)`.
- R-CZ78B: Unmatched unlabelled search text offers one visible Set session name row; accepting it sets the name and
  clears the box without launching.
- R-EDRXC: Beyond R-CZ78B, unmatched text that starts with an unknown label also gets the name row, and search text
  never silently becomes the session name on submit.
- R-P3FVM: Beyond R-CZ78B, accepting a host search action also clears the search without launching.
- R-17G3N: Accepting a search result applies it and clears the box while keeping focus there, except Custom moves focus
  to its flags editor.
- R-PZ31S: Scoped queries with no results show a live reason (missing name, no match, a setting the chosen agent or tab
  lacks (detail), pending list, empty template catalog, folder or setup history not read, or repository owner/repo
  form); on the Agent tab, an unmatched effort or permission query with no offered row asks for a harness first when
  none is chosen, and an effort word waits for a model list its agent still needs (detail). On a failed or offline
  folder read suggest typing a path only when the folder can change.
- R-VPVPC: Invalid `gh:` input cannot launch a hidden existing directory.
- R-ZN25R: Host, installation, destination, title, title auto-numbering state, agent or observed configuration changes
  invalidate an undispatched checkout preview; late responses cannot restore it or steal focus.
- R-WRWWN: A search result from an arriving background update may take effect before the next frame (accepted).

**Enter, Escape and vanished choices**

- R-ZVB57: Enter on an empty search with no highlight launches only a complete, valid selection through the ordinary
  Launch path; refusals are shown beside Launch (details in detail).
- R-9TKH5: Spaces alone never launch; Escape or an outside click closes results without clearing the query; Enter on a
  closed nonempty query reopens it, and a separate Enter picks the highlight. Switching to another app and back leaves
  the results and the highlight as they were.
- R-WHFSN: If a highlighted or clicked choice disappeared, the field shows a fixed message, keeps the query and clears
  the highlight, and that Enter applies and launches nothing; a press on a search result, recent setup or template whose
  row is removed and redrawn before its release applies nothing and shows no message (detail).
- R-YPHS5: Enter on a choice button applies it then launches through the ordinary path (or shows the refusal). Selecting
  the inactive tab only switches tabs. After that switch or a tab change from search or permission Undo, wait for a
  fresh launch action after the tab appears, even at the same or lower risk or on a host that skips YOLO confirmation.
  Direct Enter on a highlighted recent keeps R-Q6GC6. Any agent choice (Enter, Space, click or model pick, including
  custom agents) that raises permissions above the displayed mode (R-5RZZ4), including YOLO after a shell, shows the new
  mode, keeps YOLO and Custom visible in the fixed footer (R-A646P), and waits for a fresh launch action after the new
  mode appears, even if the host skips YOLO confirmation. Dropping a waiting template launches nothing (R-4VP47). Custom
  instead focuses its flags editor (other controls in detail).
- R-9XP79: In the editable folder field, Enter picks an arrow-highlighted dropdown entry without launching; with none
  highlighted it launches.
- R-9RDJC: A held Enter never launches.

**Models and custom agents**

- R-BFTM7: A custom model id is typed into the model field and applied, without any whitespace around it, with Enter, on
  leaving the field, on a click outside it or by picking a template; it needs a chosen harness that can take it, and
  text not yet applied, refused text included, blocks the launch. Check a model already in the draft before Launch too.
- R-0S0W2: Both launcher tabs keep a saved custom agent choice visible while its registration list loads or a read
  fails, and can use a retained entry.
- R-6HFD1: Without the entry, Launch waits and says whether the list is loading or the read failed; a successful list
  read that omits the saved ID offers deletion advice.

## Rules

### R-RJXW9: One action, not a wizard

The user chooses an existing directory or explicitly requests a managed checkout; the agent choice is independent of
that destination.

enforced_by: review

### R-F485R: Project registration is optional

Registering a project (associating metadata with a directory) is never a prerequisite for creating a session.

enforced_by: review

### R-RCSSY: New opens on the Agent tab

New opens a dialog on the agent launch kind with no selected agent type.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::new_opens_on_the_agent_tab_with_focus_in_the_search_box,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_tabs_switch_fields_and_keep_each_draft

### R-7TR73: New preselects no harness or model

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::new_opens_on_the_agent_tab_with_focus_in_the_search_box, review

### R-9JKB8: The command field

The command field starts with the launcher mark and a placeholder naming its mode, with Close alongside it. While empty,
it shows what Return does. The placeholder, accessible name (including the results list) and hover help invite only
choices the mode can change. New and Clone launch. Replace with offers agent, model, effort, permission and session name
and replaces the session. Restart with offers model, effort and permission on Agent and none of these on Command. Its
Return hint says it restarts, or stops and restarts while the source is working (R-V600X). New and Clone also show
examples below it for picking an agent or host, choosing a repository or template, and naming the session. Replace with
and Restart with keep their mode explanation below the field and name the original session in it and in the dialog's
accessible title. Both use its live title while it is listed, else the title it had when the form opened, escaped as
host text (R-07RYQ, R-TRNS6). An untitled session is identified there by its folder and host instead, escaped the same
way. Leave out a host missing from the list. A long title, or folder and host, can be shortened on screen, but the
explanation stays visible and the accessible name keeps it whole.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::an_untitled_source_keeps_its_folder_and_host,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::an_untitled_source_omits_an_unlisted_host,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_long_folder_leaves_the_replacement_explanation_visible,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_long_title_leaves_the_mode_explanation_visible,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::the_command_field_shows_a_searchable_short_host_example,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::waiting_forms_follow_the_source_title_until_it_disappears,
review

### R-89C82: The form's order

The Destination card heads the form, followed by the Agent and Command tabs and their fields. The selected tab is
underlined. Labels sit above the fields with short notes where needed. The Agent tab shows the session list's harness
marks on its chips, with a rule (separator) before Bash and Zsh. Model, Effort and Permissions share a row when they
fit.

enforced_by: review

### R-GRJYD: The Destination card

The card's compact Folder or Managed checkout switch sits next to its heading. An ordinary folder uses one address field
with Host at its start, the path in the terminal font, and Browse at the right. Repository and checkout fields, or a new
environment's recipe and place, occupy the space beside Host when chosen. The optional session name sits beside the
address and drops below it when the form is narrow. Held values show as text.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_address_joins_host_folder_and_browse_and_the_menu_can_widen,
review

### R-ZHZ9W: More options

**More options** folds the conversation selector (when offered) and Wrapper prefix together at the bottom of the Agent
form. The folded row names the fields and shows a pill for each set value, with the wrapper prefix in the terminal font;
with both empty it says "none set". It opens, and stays open, while a field inside is required, refused or invalid.
After a correction the user can close it once no field needs attention.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_required_conversation_cannot_be_folded,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_checkout_reveals_the_folded_conversation_it_refuses, review

### R-A646P: The footer

The footer's actions sit on the right. Cancel comes first, then quiet Reset choices and Save as template where offered.
The main action comes last with a Return key cap. Its accessible name keeps the operation and target.

On the Agent tab, when launching would use YOLO or Custom permissions, show a compact red label in the fixed footer to
the left of Cancel, alongside any host wake status. Its text and accessible name are `Permissions: YOLO` or
`Permissions: Custom` (R-R6TZG). The label stays visible as the form scrolls and takes no keyboard focus. This includes
registered custom agents and YOLO selected or remembered before the first agent pick. Omit it for other permission
modes, plain shells and the Command tab.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_footer_keeps_launch_primary_and_reset_quiet,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::yolo_stays_in_view_when_the_permission_row_is_below_the_fold,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_permission_label_tracks_the_active_agent,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_permission_label_shares_the_footer_with_host_status,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_launch_action_names_its_target_without_a_footer_summary,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_footer_actions_follow_reading_order_and_wrap_to_the_command_field

### R-E3V4R: Tab order and starting focus

Tab visits the command field, Close, the command field's messages when present, the visible body controls, then the
footer actions. The messages below the footer come after the footer actions: their controls, or the message area itself
when it holds none, so that the keyboard can scroll it (R-A06TZ). More options is a Tab stop, with its editors following
it when expanded. New, Clone and Replace with open with focus in the command field; Restart with opens on Cancel.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::tab_reaches_a_refusals_button_after_the_footer,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_long_launch_failure_can_be_read_from_the_keyboard,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::tab_follows_the_launch_groups_when_all_placements_are_offered,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::clone_and_replace_with_start_focus_in_the_search_box,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::restart_with_starts_on_cancel_and_says_restart_error

### R-169ME: Messages stay beside the actions

Refusals, destructive warnings and the inline YOLO question remain adjacent to the actions in a bounded scroll region.
While an inline question is open, the warning about the original session is pinned beside the actions, outside that
region (R-6DWQA). The save-as-template panel remains inline in the scrolling body, and Escape closes open search results
before closing that panel. Hover help shows the held host's name.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_late_tab_stays_in_view_beside_the_replace_answers,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_changed_replace_warning_reveals_the_footer_once,
review

### R-QXVGM: Message colors

An Experimental badge drawn on an accent-filled selected chip or highlighted row switches from amber to inverse contrast
styling so the label stays readable over the selection fill (R-X7A0R).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::empty_results_say_why_and_warn_only_on_a_miss,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::an_experimental_agent_is_badged_and_warned_right_under_the_agent_choices,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::the_note_gives_the_reason_when_build_status_cannot_be_read,
review

### R-YYJ0Y: What the host picker lists

For a suspended or stopped host, the phase is what tells the user that a press can wake it (R-MQ2SJ).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_host_list_offers_every_host_with_its_phase_and_a_click_picks_one,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::new_wraps_the_host_picker_to_show_the_phase,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::clone_wraps_the_host_picker_to_show_the_phase

### R-D5KC3: Host picker keys

Typeahead finds a name, and Escape closes the list without changing the destination. Enter on the closed field launches
with the shown target.

Switching apps by itself changes nothing, though updates while away keep their usual effect. Coming back to another
control closes the list.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::switching_apps_preserves_the_host_choice_only_on_return_to_host,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_host_picker_browses_with_arrows_and_enter,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::typeahead_finds_a_host_and_escape_cancels,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::home_end_up_and_space_in_the_host_list

### R-BN12N: When the host picker is disabled or empty

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_host_button_is_empty_before_hosts_arrive,
review

### R-WZERZ: No session-owned hosts

Session-owned environment hosts are the disposable hosts that belong to one session.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::session_owned_hosts_are_not_offered

### R-7Y3X4: The side column

The column scrolls separately beside the form. The row that filled the form remains marked, and the form names its
source, across hand edits. Reset clears the mark, another fill sets it, and permission Undo restores the previous mark.
The marked row is drawn on the same accent selection fill as a highlighted one, so an Experimental badge on it takes the
inverse contrast styling too (R-QXVGM, R-X7A0R).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::the_empty_field_can_apply_a_template_and_reset_its_source,
review

### R-X617Z: Keyboard in the side column

Down from the empty command field moves a keyboard highlight into the list. Up from its first row returns Enter to the
field's Launch action. A mouse pick returns focus to the command field.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::up_from_the_first_recent_restores_the_forms_enter,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::a_click_fills_and_enter_launches,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::tab_follows_the_launch_groups_when_all_placements_are_offered

### R-NY78N: Recent setups under Replace with and Restart with

Why: each setup sets the destination those modes hold.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::replace_and_restart_show_recent_setups_disabled

### R-W091R: Results take over the column

Escape or clicking outside the results hides them and keeps the query. When the window is too narrow to fit both sides,
the column is hidden and typed results appear below the field; `recent:` and `tl:` reach setups and templates there.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::the_inline_search_reflows_and_a_form_click_still_edits,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::escape_closes_the_results_and_keeps_the_query, review

### R-BW6CV: A recent setup's Custom flags and wrapper prefix

When a highlighted recent setup carries Custom permission flags, a wrapper prefix, or both, those words wrap below the
scrolling results in either layout, with no Tab stop. When they exceed that space, Page Up and Page Down in the command
field scroll them without moving the highlight.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::wide_recents_show_custom_flags_before_enter,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::wide_recent_flag_overflow_pages_without_moving_the_choice,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::narrow_recent_flag_overflow_pages_without_moving_the_choice,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::wide_recents_show_long_wrapper_prefixes_before_enter,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::narrow_recent_search_shows_long_wrapper_prefixes_before_enter

### R-T7A0N: Search labels

Unlabelled search keeps ordinary matching. Each leading label offers or filters its own actions.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::only_known_labels_before_the_first_colon_scope_a_query,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::unknown_labels_and_command_words_only_name_the_session

### R-EYQVX: What search matches

The launch-composer search matches harnesses, launch templates (`tl:name`), models scoped by the chosen harness, effort
words offered by that harness and model plus `effort:default`, bare `yolo` and `guarded` plus the `perms:` choices for
those modes, custom and supported approval modes, host and name actions, folders and recent setups. In an unlabelled
search where all matching built-in agents match only in parentheses, rank editable folders ahead of those agents and
fixed folders behind them. Rank recent setups ahead of those agents only if a usable setup matches beyond the
parenthesized suffix of its agent name. Otherwise put the group behind them. Keep setup order. When that group wins,
highlight the first usable match beyond the suffix. Show unavailable folder picks disabled. Registered custom agents and
shells have groups of their own and do not count here. `harness:` queries are unaffected.

A built-in agent also matches its full product name (`claude code`, `muse code`), and both shells match `shell` and
`terminal`, only when the query is the whole word or phrase, in any case. Matching a fragment would put a shell ahead of
a folder, model or effort the letters were meant for. An exact agent label, custom-agent registration ID or model ID is
preselected before a product-name or shell alias. Saved folders and recent setups also match their path with the home
folder written as `~`. Under `recent:`, every whitespace-separated word of the query must match something the setup
saves or its row shows, in any order: destination (stored or `~`-abbreviated), host with its phase or placement/recipe,
agent (label, product name, `shell` for Bash and Zsh, or custom-agent ID and current display name), wrapper prefix,
retired container marker, and — for non-shell setups (R-8TXJ4) — model, effort and effective permission (including a
default permission). Unlabelled text matches setups only by destination, agent and model, so effort and permission words
keep their own rows. Search compares the stored text, never its escaped form.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::model_rows_follow_the_chosen_agent,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::effort_rows_follow_the_agent_and_its_model,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::templates_are_offered_only_under_tl,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::recent_setups_match_their_place_agent_and_model,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::recent_words_describe_one_setup_in_any_order,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::recent_shells_match_only_their_visible_shell_words,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::an_environment_setup_names_its_own_placement,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::whole_aliases_yield_to_exact_ids,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::alias_fragments_do_not_preempt_other_choices,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::suffix_only_setups_yield_to_agents_with_either_folder_policy,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::the_first_usable_match_beyond_the_suffix_wins_without_reordering_history,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::enter_on_farhelm_only_changes_projects_for_a_match_beyond_the_suffix,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::an_agent_found_only_in_parentheses_ranks_below_folders_and_setups,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::fixed_folder_prefers_the_first_usable_matching_setup,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::unavailable_history_ranks_after_parenthetical_agents,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::fixing_the_folder_keeps_other_search_priorities,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_retired_setup_keeps_its_place_but_never_takes_the_default_in_a_new_environment,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_held_destination_puts_agents_before_folders_and_setups,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::new_environments_disable_folder_results_wide_and_narrow,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::agents_that_match_by_name_keep_the_group_in_its_place, review

### R-6HS4Y: Permission actions by tab

On the Agent tab, Guarded and YOLO can be chosen before a harness by their bare words or `perms:` choices. An agent that
Farhelm no longer offers counts as no harness here and in R-PZ31S, except that while its saved Custom words are shown
(R-P2C21) neither is offered and the search asks for a harness first. A choice equal to such an agent's default is still
cleared when the user switches (R-8RFZD), such as YOLO with old Cursor or Guarded with old Grok. A shell does not count
as none: it takes no permission or effort (R-8TXJ4).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::bare_yolo_and_guarded_work_before_a_harness_on_the_agent_tab_only,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::permission_rows_follow_the_agents_capabilities,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::choice_words_treat_a_retired_agent_as_none_but_not_a_shell,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::saved_custom_flags_of_a_retired_agent_hold_back_permission_words,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::yolo_from_search_leaves_a_retired_agents_custom_flags_shown,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_permission_equal_to_a_retired_agents_default_is_dropped_on_the_switch

### R-1EK0W: The Shells group

enforced_by: test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::whole_aliases_yield_to_exact_ids,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::exact_bash_word_picks_and_launches_without_agent_options,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::exact_zsh_word_picks_and_launches_without_agent_options,
review

### R-5N5HH: Family words in search

When a word names both an agent and a model family, such as `grok`, typing it alone chooses that agent if none is
selected, even while models are loading. For custom agents the exact word is the registration ID. The display name is
searchable (R-DG1QC) but has no such priority. With an agent selected, the word searches for models on that agent. A
chosen shell, or a chosen agent that Farhelm no longer offers, counts as no agent here, for this and every other agent
or model word. `model:grok` explicitly searches for the model family. An experimental variant that borrows another
harness's catalog does not own its families: with no agent chosen, `neon` preselects Antigravity (TUI)'s model, never
Antigravity (Farhelm)'s (R-98DHP).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::exact_family_words_preselect_current_models_without_reordering,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::bare_grok_can_choose_its_agent_before_the_catalog_arrives,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::a_registered_agent_id_and_a_family_word_share_the_bare_shortcut,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::neon_prefers_antigravity_tui_until_its_farhelm_variant_is_chosen,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::agent_and_model_words_work_over_a_retired_agent_or_a_shell

### R-1BKS4: `name:` and `host:`

The new environments are the Host picker's (R-W2PMD), found by the names it shows and listed after the hosts. Taking one
does what picking it there does.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::name_and_host_labels_offer_only_their_own_rows,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::host_search_appends_the_offered_environments,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::host_search_picks_a_new_environment,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_withdrawn_environment_preserves_the_query,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::replace_refuses_a_new_environment_from_search, review

### R-CZ78B: Set session name

enforced_by: test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::unmatched_text_and_enter_name_the_session,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::only_unmatched_unlabelled_text_falls_back_to_a_name

### R-EDRXC: Text never silently becomes a name

Beyond R-CZ78B: when no ordinary result matches, text that starts with an unknown label is unlabelled text and offers
the same visible name action. Search text never silently becomes the session name on submit.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::unknown_labels_and_command_words_only_name_the_session,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::only_unmatched_unlabelled_text_falls_back_to_a_name

### R-P3FVM: Host actions do not launch

Beyond R-CZ78B (the name action), accepting a host search action also clears the search box without launching.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::host_and_folder_rows_set_the_destination,
review

### R-17G3N: Accepting a result

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_word_and_enter_choose_it_and_empty_the_box,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::custom_from_search_moves_focus_to_its_flags

### R-PZ31S: Why a scoped query found nothing

The reason shows in the results area: a missing name, no matching choice, a pending model or template list, an empty
template catalog, or the owner/repo form a repository needs. A `folder:` or `recent:` query says that nothing matches
only when no history it searches is still unread: the chosen host's, and for recent setups also the launches into new
environments. Otherwise it says that the history is loading, could not be loaded, or cannot be searched because the host
is not connected. On a failed or offline folder read suggest typing a path only when the folder can change. With no host
chosen, or with a new environment as the destination and the host chosen before not connected, there is no host history
to wait for. Unknown model ids belong in the model field, which the reason names only where the form shows one. On the
Agent tab, an unmatched effort or permission word, or an `effort:` or `perms:` query with no offered row, asks for a
harness first when none is chosen (R-6HS4Y says when an agent no longer offered counts as none). With a built-in agent
chosen there that offers efforts, an effort word or `effort:` query with no offered row says, until the model list is
read, that the efforts are loading or could not be loaded. Such a word offers no session name meanwhile (R-CZ78B).

When the chosen agent or tab lacks the setting, the reason says so, even while the model list loads: `model:` over an
agent that takes no model, `effort:` over an agent or shell that takes none, `perms:` over a shell, and `effort:` on the
Command tab. On the Command tab `perms:` points to that tab's own YOLO choice. `model:` over a shell, over an agent no
longer offered, or on the Command tab says that no model matches, since it searches every agent's models (R-5N5HH).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::empty_results_say_why_and_warn_only_on_a_miss,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::a_fixed_folder_suppresses_only_the_path_advice,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::an_empty_template_catalog_is_not_a_search_miss,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::choice_words_before_a_harness_say_to_choose_one,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_scoped_miss_says_why_and_enter_changes_nothing,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::choice_words_treat_a_retired_agent_as_none_but_not_a_shell,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::a_model_miss_names_the_model_field_only_where_there_is_one,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::empty_scopes_explain_unavailable_settings,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::effort_words_wait_for_the_model_list,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::only_an_awaited_effort_word_is_held_back_from_the_name_row,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::an_unread_history_is_not_a_miss,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_history_search_says_loading_until_the_answer_arrives,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_failed_history_read_is_said_where_it_was_searched,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_disconnected_host_is_named_only_as_the_destination,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_typed_path_replaces_a_folder_search_on_a_disconnected_host

### R-VPVPC: Invalid `gh:` input

A hidden existing directory is, for example, a folder chosen earlier.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_gh_query_holds_launch_until_a_repository_is_chosen

### R-ZN25R: What invalidates a checkout preview

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::checkout_previews_do_not_survive_a_destination_round_trip,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_matching_template_base_rechecks_a_taken_exact_name,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_base_restored_before_redraw_gets_its_own_preview,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_base_restored_after_a_folder_detour_gets_its_own_preview,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_fixed_name_mid_batch_starts_a_fresh_preview_for_the_same_base,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_base_matching_an_exhausted_candidate_gets_a_new_preview,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_taken_exact_name_reply_before_redraw_cannot_advance_a_new_base,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::what_a_preview_answers_for_asks_again_and_late_answers_never_apply

### R-WRWWN: Background updates and the next frame

A result from an arriving background update may take effect before the next frame is drawn, as R-5NHH8 allows for any
action taken before the screen updates.

enforced_by: review

### R-ZVB57: Enter on an empty search

With no row highlighted, Enter on an empty field launches only a complete, valid selection through the ordinary Launch
path. An incomplete attempt says why beside Launch, as does a refused Launch press, and the greyed-out button's hover
names what is missing. Enter when the launcher itself has focus uses that same Launch path and refusal. Request refusals
appear there too, within the initial dialog viewport.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::enter_on_an_empty_box_presses_launch_and_spaces_do_not,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::only_a_fresh_enter_on_an_empty_box_launches,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_refused_press_says_why_beside_the_main_action, review

### R-9TKH5: Spaces, Escape and closed results

Spaces alone ask for a search or an empty box. Escape or a click outside search closes its rows or message without
clearing the query. Enter on a nonempty query with the results area closed first reopens it; a separate Enter picks the
highlighted result from the current choices, or leaves the explanation in place when there is none.

Switching to another app is not leaving the search box. Open results, the picked row and a highlighted recent setup or
template stay, subject to normal updates while away (R-WHFSN). Coming back to another control closes them.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::switching_apps_keeps_the_search_pick_in_both_layouts,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::switching_apps_keeps_the_empty_search_highlight,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::enter_on_an_empty_box_presses_launch_and_spaces_do_not,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::escape_closes_the_results_and_keeps_the_query,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::the_inline_search_reflows_and_a_form_click_still_edits

### R-WHFSN: A vanished choice

If an explicitly highlighted choice disappears before Enter, or a clicked row has already disappeared, the field shows
"That option is no longer available. Pick another from the list.", keeps the query and clears the highlight. That Enter
applies no choice and launches nothing. The same rule applies to the empty field's recent setups and templates. A press
on a search result or on the empty field's recent setup or template whose row is removed and redrawn before the release
clicks no row (R-G9KB0: its target is no longer in view): it applies and launches nothing, shows no message, and never
reaches the row drawn in its place.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::clicking_a_withdrawn_host_result_preserves_the_query,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_press_whose_template_is_removed_before_release_applies_nothing,
test:crates/gui/farhelm-gui/src/launcher/environment_recents_tests.rs::a_press_whose_recent_setup_is_replaced_before_release_applies_nothing,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::enter_on_a_withdrawn_typed_host_does_not_take_the_default,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::enter_on_a_withdrawn_empty_pane_template_cannot_launch,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::enter_on_a_withdrawn_empty_pane_recent_cannot_launch

### R-YPHS5: Enter on the form's controls

The choice buttons are the launch-kind tab, harness, effort and permissions. Enter on one applies that choice and then
normally launches through the ordinary Launch path, or shows its refusal beside Launch. When Enter, Space, a navigation
key or a click selects the inactive Agent or Command tab, ignore Enter and Launch clicks until the new tab appears on
screen (R-TS3VJ). The same wait applies when taking a search result or using Undo on the permission warning changes the
active tab, whether or not permissions increase. Ignore a launch click begun before presentation even if released
afterward. Enter on a highlighted recent in the empty field follows R-Q6GC6. Enter on the selected tab keeps the
ordinary rule.

When an agent choice raises permissions to a higher danger group (R-5RZZ4), wait for a fresh Enter or Launch click after
the new mode appears on screen. This covers built-in and custom agents chosen by Enter, Space or click, and model picks
that switch agents or reveal the Agent tab. It applies even on the first choice, without a banner or a host question.
Compare against Guarded after a shell, before the first pick or when leaving Command, unless YOLO is already displayed
on the active tab. Keep YOLO and Custom visible in the Agent tab's fixed footer (R-A646P) without scrolling the focused
agent chip out of view. The frame showing that label must appear before a fresh action can launch after a permission
increase. Enter on the YOLO segment itself still selects it and launches in one press. Choosing Custom permissions
instead selects the mode and focuses its required flags editor. When the choice drops a template still waiting for the
model list, that Enter launches nothing and the launcher says that the template was not applied (R-4VP47). Enter on the
closed host picker, agent-type or effort dropdown, YOLO radios, or Resume checkbox launches with the values shown,
without changing them; those native controls keep their Space and arrow behavior. Action buttons keep their normal
press. The search box, model field, YOLO confirmation and save-as-template panel keep their own Enter rules.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_on_a_harness_chip_chooses_it_and_presses_launch,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_shows_the_higher_permission_before_launch,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::agent_picks_wait_for_yolo_before_enter_or_launch,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::search_waits_for_the_agent_tab_at_equal_risk,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::custom_search_waits_for_the_agent_tab,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::undo_waits_for_the_restored_tab,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::replacing_a_session_waits_for_the_selected_agents_permissions,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_model_pick_waits_for_yolo_to_be_shown,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::revealing_the_agent_tab_waits_for_presentation,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::guarded_after_approve_waits_for_presentation,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_launches_explicit_or_already_visible_yolo,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_reveals_the_inactive_agent_tab_before_launch,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_reveals_the_inactive_command_tab_before_replace,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_on_the_first_agent_waits_for_yolo_without_a_banner,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_launches_another_guarded_agent_immediately,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_hidden_remembered_mode_does_not_delay_guarded,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_after_a_shell_switch_starts_a_fresh_conversation,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::custom_opens_its_flags_editor_and_enter_there_only_chooses,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_on_the_commands_agent_type_and_resume_presses_launch,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::enter_on_a_choice_that_drops_a_template_launches_nothing,
review

### R-9XP79: Enter in the folder field

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::enter_takes_a_highlighted_row_and_otherwise_launches

### R-9RDJC: A held Enter

A held Enter is an auto-repeating one.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_held_enter_in_a_field_never_launches,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_held_enter_on_the_closed_host_button_never_launches,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::only_a_fresh_enter_on_an_empty_box_launches

### R-BFTM7: Custom model ids

This holds in New, Clone, Replace with and Restart with, wherever the model field is shown. Leaving the field resolves
typed text as Enter does, except that a highlight on the row that switches the list counts as none. A click outside the
field and its list that leaves focus in the field, on the launcher's empty space (R-K8WN2) or on a control that takes no
focus from a click, as on a Mac, resolves it the same way, whether the list is open or closed. Enter still applies text
kept this way, with the list open or closed. Picking a template, by shortcut included, first resolves the text the same
way, even if the field keeps focus and even if the template is then refused or has to wait.

Whitespace around the typed text counts for nothing, whether the text filters the list, names a family or a catalog
model, becomes a custom ID or passes to a custom agent chosen later. Text that is only whitespace counts as nothing
typed. An ID is refused under the field, in plain words, when it holds whitespace or a control character, starts with
`-`, is longer than 256 bytes, is one of Farhelm's launch placeholders, or names a provider the chosen agent type cannot
take (R-DZD9X). A model the draft already holds, from a template for example, gets the same check before Launch.

Text that cannot be applied stays with its reason, also when the user returns to the field. It is tried again when a
harness is chosen, also by a click that left focus in the field, and when the model list arrives, though while the user
is in the field an arriving list changes only the reason, never the text (R-RBT5F). On the Command tab neither tries it:
the text waits until the user comes back to the Agent tab. Text refused because its highlighted row left the list is not
tried again until the user types, moves the highlight or presses Enter (R-WHFSN).

With nothing typed, leaving chooses nothing, even with a row highlighted, and drops any reason still shown there. Escape
that closes the list, Enter in the emptied field, and Reset choices, discard the text and its reason; with the list
already closed, Escape closes the launcher as usual (R-X7RG1). A later choice of a model by any control, even of the
model already chosen, or of an agent type that offers none, replaces them. So does an Undo that changes the agent or the
model, and a later choice of another agent when the text's highlighted row had left the list. A registered custom agent
chosen later, by hand or by a template that names no model, takes that text as its own model, unless the text was
refused because its highlighted row left the list.

Switching to another app is not leaving the field: the text, its reason and the list stay as they were.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_on_typed_text_applies_a_custom_id_or_says_who_owns_it,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_custom_id_with_no_agent_says_to_choose_one,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::launch_uses_the_model_typed_in_the_field,
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::model_enter_target_distinguishes_navigation_and_draft_semantics,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_spaced_family_word_filters_and_highlights_its_model,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::spaces_alone_keep_the_chosen_model,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::invalid_text_waits_for_an_agent_then_blocks_launch,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_provider_refusal_clears_when_the_agent_accepts_it,
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::a_saved_model_gets_the_same_check_before_catalog_ownership,
test:crates/farhelm-proto/src/launch.rs::builtin_model_ids_reject_bad_arguments_before_catalog_lookup,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::leaving_picks_the_highlighted_row_only_after_typing,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_filter_whose_row_left_the_list_is_never_launched,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_model_without_an_agent_waits_for_one,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::on_macos_choosing_the_agent_applies_the_waiting_model,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::clicking_back_to_refused_text_opens_its_list,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::the_model_list_arriving_leaves_the_command_tab_alone,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::typing_again_replaces_the_model_shown,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_family_word_is_applied_when_the_model_list_arrives,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::the_model_list_arriving_changes_no_text_being_typed,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_model_discarded_with_escape_is_not_launched,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_model_picked_by_search_replaces_refused_text,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_custom_agent_takes_the_typed_model,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::kept_text_does_not_block_a_launch_without_a_model_field,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_uses_the_model_typed_in_the_field,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::leaving_the_model_field_restarts_with_the_typed_model,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_template_press_first_settles_a_typed_model,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_templates_custom_agent_takes_a_typed_model,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_vanished_rows_message_goes_once_the_empty_field_is_done_with,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::another_agent_drops_a_vanished_rows_filter,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::settling_the_model_elsewhere_takes_the_message_away,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::undo_takes_the_message_of_text_typed_since_away,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::the_list_arriving_says_only_what_enter_would_do,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::enter_applies_kept_text_with_the_list_closed,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_goes_out_once_a_refused_model_is_settled_elsewhere,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::another_app_and_back_leaves_the_field_as_it_was,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::coming_back_to_another_control_leaves_the_field

### R-0S0W2: A saved custom agent while its list loads

A retained entry is one the launcher read earlier.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::both_launcher_tabs_keep_missing_custom_choices_while_loading,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::both_launcher_tabs_keep_missing_custom_choices_after_a_failed_read,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::failed_custom_registration_refresh_keeps_entries_usable

### R-6HFD1: A saved custom agent with no entry

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::loading_custom_registration_stays_visible_beside_a_host_refusal,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::both_launcher_tabs_explain_confirmed_custom_deletion,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::clicking_a_withdrawn_custom_registration_explains_the_failed_read
