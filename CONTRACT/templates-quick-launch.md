+++
kind = "area"
scope = "Keyboard launching from templates: quick launch and naming dialog, number keys, Cmd+X sequences, Cmd+J template list, their shortcuts"
+++

# Launching from templates by keyboard

How the user launches or applies launch templates without opening the launcher first: the ⚡ quick-launch mark and its
chord, number keys, typed sequences, the Cmd+J template list, and the naming dialog that follows a quick launch. What a
template is and how applying one works is the templates part; chords that never reach a terminal are also stated in the
terminal-core part.

## Summary

**The ⚡ mark and its chord**

- R-DZPF9: At most one saved template is marked ⚡; its list button shows a muted outline bolt unmarked and a filled
  amber bolt marked.
- R-KXXMT: The ⚡ mark is a nullable template name in the helm's shared preferences; clicking another bolt moves it,
  clicking the lit bolt clears it.
- R-W7W3F: To be marked or launched directly, agent templates (the default kind) need an agent, command templates a
  nonblank command, custom agents a registration ID. The same completeness test applies to a combined sequence. A
  complete sequence can still require New under R-KP0KP. A marked template that does not qualify can still be unmarked.
- R-6Q7WN: An agent may set or clear the ⚡ mark via `farhelm agent template create`/`edit` behind an approval card; the
  helm applies the Templates editor's eligibility rule.
- R-ERVXQ: Renaming the marked template moves the mark to the new name atomically with the rename. Deleting it clears
  the mark, and Undo never restores the mark.
- R-NRZS2: The shortcut reads the mark and templates fresh on each use, so agent or command-line changes take effect at
  once.
- R-G2G6C: Templates' hover and a separate quick-switcher row advertise the quick-launch chord and the marked template's
  name.
- R-QAPWR: Cmd+P (macOS) or Ctrl+Shift+P elsewhere starts the marked template directly when no dialog is open, without
  showing the launcher on success; a New form waiting for the user comes back instead (R-G2CDR).
- R-SNQ66: The quick-launch chord never reaches the terminal; visible dialogs other than the launcher keep the keyboard;
  a held chord acts once.
- R-K4BPH: With no usable ⚡ mark and no dialog open, the chord opens Templates with an explanation.
- R-4FH5Z: An incomplete marked template opens New with it applied and a prominent "needs more choices" banner; the same
  for incomplete Cmd+J or switcher picks.
- R-Y78T9: With only the launcher open, the chord applies the template to its draft and leaves Launch to the user;
  presses apply in order (refusals and busy states in detail).
- R-ESBSE: Applying by shortcut to the open launcher leaves focus and search text alone while the focused control
  survives; when the edits remove it, focus returns to the launcher's search unless the user moved on (R-8E0C9).

**What a quick launch does**

- R-JAC03: Every direct template launch (Cmd+J, a sequence outside the launcher, quick switcher, bolt or digit) uses
  New's admission path but starts from intrinsic defaults before its first template. Omitted placement means this
  machine and an omitted folder means the destination's home. No field comes from the open session, history or
  remembered choices, even on agent selection or when the draft opens in New. Use the agent's own default mode and no
  remembered prefix.
- R-ATB8Q: A quick launch's success selects the new session only if the user has not moved on (R-8E0C9) since dispatch
  or their last launcher answer.
- R-12PKE: A refused quick launch or YOLO question reveals New with the same draft, or a notice once moved on; nothing
  bypasses admission; no self-retry.

**Naming after a quick launch**

- R-6NG9A: **Name sessions on quick launch** is on by default, even when the helm never stored a choice; turning it off
  disables the quick-launch naming prompt.
- R-PRE6K: When New was never shown and success selects the session, the naming dialog opens, unless Name sessions on
  quick launch is off (applies to all quick paths).
- R-29D8Z: When the quick-launch naming dialog opens (R-PRE6K), it is the rename editor in naming mode, without holding
  up agent startup.
- R-GSGD4: The naming dialog is titled "Name new session", explains that the session has started, naming is optional,
  and Settings → Sessions ("Name sessions on quick launch") turns it off, and selects the created name; a title pushed
  before the user edits it replaces it, still selected if all of it was; unchanged Enter or Escape sends no rename; the
  terminal takes no input while it is open.
- R-57DWE: Only naming mode preselects the whole initial name and treats an unchanged submission as keeping the default
  without a request.
- R-Y88B9: In naming mode, Save, unchanged Enter, Escape and Cancel all return focus to the new session's terminal.
- R-PTJQY: No naming dialog for a launch that revealed New, or for a quick launch the user moved on from (it keeps its
  generated name).

**Number keys**

- R-Q0EMW: A template may hold one of ten shared number keys (1–9, 0); Cmd+digit (macOS) or Ctrl+Shift+digit (Linux)
  launches or applies it like the ⚡ chord.
- R-DBAH9: Outside the launcher an unbound number key opens Templates with a binding hint (in the open launcher it
  refuses there, R-QR5S8); incomplete templates, refusals and YOLO questions use quick launch's New fallback.
- R-DBRVK: Number chords: other visible modals keep the keyboard, held keys act once, and the chord never reaches the
  terminal.
- R-1SFYJ: Number shortcuts match the physical digit key regardless of the printed character; the numeric keypad is
  excluded from number shortcuts but stays inside an active sequence (R-APRGK).
- R-JPF35: Each template row's key button opens a menu (No shortcut, 1–9, 0) with descriptions naming occupants;
  choosing moves the key.
- R-W02KS: A template has at most one number key and each key at most one template.
- R-S53ZM: Any template can hold a number key, even a partial one; pressing it alone opens New with a banner explaining
  how to combine it.
- R-MMHY4: Key and bolt hover explain launching, uniqueness and the current choice; the bolt keeps its own eligibility
  rule.
- R-8J3MK: Number bindings are one whole-map shared preference replaced on write; a GUI save can undo a concurrent agent
  or CLI change (accepted gap in detail).
- R-1PGRT: Bound template names must be syntactically valid but need not exist at write time.
- R-NE523: Renaming a template keeps its key; deleting frees it through both delete paths; Undo never restores the key.
- R-9NHHZ: An agent may assign or clear a number key via the template verbs and approval card; assigning an occupied key
  moves it.

**Sequences**

- R-NJ651: Cmd+X (macOS) or Ctrl+Shift+X (Linux) starts a template sequence, except in a text field outside the launcher
  or with text selected in a launcher field (also inactive during either Restart setup save, other refusals in detail).
  It starts from intrinsic defaults outside the launcher and edits the visible draft inside. A waiting New form alone
  comes back instead (R-QAPWR). During a launch, preparation or host change the page shows a refusal and takes the keys
  through Enter or Escape.
- R-93XYS: In a sequence, the number and ⚡ chords queue templates, as does a bare number key unless it types into a
  word in progress; printable characters build a word that Space queues (list in detail).
- R-NRR41: Tab queues the full template name when the advisory catalog is available and the word uniquely identifies one
  (an exact match beats prefixes); otherwise Tab does nothing. At Enter a completed name matches only a template with
  exactly that name.
- R-4SWP9: With both `my project` and `myproject` stored, `my project` is reachable only by number key or the launcher;
  no quoting or cycling exists.
- R-P0EZP: Typed words resolve as case-sensitive exact, then unique case-insensitive exact, then unique case-insensitive
  prefix (Rust Unicode lowercase).
- R-G97KT: An unknown or ambiguous word refuses the whole sequence, naming it and any candidates; outside the launcher
  New opens with the error.
- R-HMNHB: An armed sequence, including a refused one, keeps typing and the ending Enter or Escape out of the session. A
  refusal never becomes a launch when the busy work finishes.
- R-KP0KP: Enter applies the queued templates in order. Outside the launcher they launch like quick launch unless
  R-2456G requires New and a fresh Launch. Show surviving automatic losses of model, effort or approval choices even
  when New never appears. Inside the launcher Enter applies to the draft without launching.
- R-KQ634: An unbound key in a sequence opens Templates with a hint at Enter outside the launcher, or shows a refusal
  below the command field inside it.
- R-KANNM: Outside the launcher a sequence refusal reveals New with the draft; an incomplete result opens New with a
  fixed banner (text in detail).
- R-BK6BT: Bindings refresh when the prefix starts and Enter uses the names shown in the pill; Enter with nothing queued
  cancels and opens nothing.
- R-CST41: A non-modal amber pill shows queued chips and the word, or why the prefix was refused, takes no focus or
  pointer input, fades in, and sits centered on the main area (a little lower on the Mac while a session is open) or at
  its bottom over the launcher.
- R-RJXBB: While a word is typed, up to five matching names from the current template list show below the pill (exact
  first), follow template changes live, and never decide what Enter launches unless Tab completes one (R-NRR41).
- R-APRGK: A sequence has no timeout. Escape, a second prefix, a click, a window switch, a dialog or a deliberate
  unrelated shortcut cancels it. Keypad digits and unsupported editing keys stay in the bar. For a refused prefix see
  R-HMNHB.
- R-22S0V: Repeated held keys add nothing to a sequence and never launch again or start one, and the key that ends a
  sequence does nothing more until it is pressed again (exceptions in detail).

**The template list (Cmd+J)**

- R-2F5EB: Cmd+J (macOS) or Ctrl+Shift+J (Linux) opens a template-only list when no dialog is open, following the quick
  switcher's focus, Escape, loading and modal rules; a waiting New form comes back instead (R-QAPWR).
- R-42F0M: The template list shows quick-launch and number hints when empty, filters names like `tl:`, and marks rows
  with bolt, number chip and an "opens New" tag.
- R-2DQ0C: A template without the "opens New" tag can still need New when current launch inputs cannot be resolved.
- R-2ECM7: Enter starts the highlighted template, and a click starts the clicked row's template, through the fresh
  quick-launch path from intrinsic defaults (R-JAC03).
- R-PZRJ5: When the template list first chooses after opening or a query edit, a case-sensitive exact match for the
  trimmed query beats an earlier substring match. A later exact match cannot take the highlight or Enter from the chosen
  template.
- R-MVFNJ: With no match and no template chosen, Enter does nothing; a chosen template deleted while the list is open
  gives the missing-name error.
- R-EYW5X: A partial template picked from the list opens New with its choices applied.
- R-CD1K3: A pick uses the template currently holding that name (even if edited or recreated since the list opened); a
  name gone from the catalog shows a preparation error in New.
- R-4TAWW: The template list chord never reaches the terminal's program and does nothing while any modal is open or
  before preferences load (list in detail).

## Rules

### R-DZPF9: One ⚡ mark

The mark is the quick-launch mark, set in Templates. Both bolts are the same size.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_bolt_marks_and_clears_through_the_preferences, review

### R-KXXMT: Where the mark lives

The mark is independent of the template's fields. The editor says whether its saved template is marked.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_bolt_marks_and_clears_through_the_preferences,
test:crates/gui/farhelm-gui/src/templates/shortcuts_tests.rs::a_bolt_click_writes_what_the_drawn_bolt_meant,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::the_quick_launch_line_says_whether_the_template_holds_the_mark

### R-W7W3F: What may be marked or launched directly

A template with no launch kind is judged as an agent launch. Custom counts as a complete agent choice only with a
registration ID. The same completeness test applies to a combined sequence. A complete sequence can still require New
under R-KP0KP. A marked template that does not qualify can still be unmarked.

enforced_by: test:crates/gui/farhelm-gui/src/templates/shortcuts_tests.rs::only_a_launchable_template_may_be_marked,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::an_escalating_sequence_waits_for_a_fresh_launch,
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::an_ineligible_bolt_is_unavailable_unless_it_is_lit

### R-6Q7WN: An agent's mark writes

The helm and the Templates editor share one eligibility check.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::shortcut_edits_obey_the_template_and_binding_rules,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_shortcut_only_edit_and_listing

### R-ERVXQ: The mark through rename and delete

Renaming the marked template moves the mark to the new name in the same helm transaction as the rename. Deleting clears
the mark through the shared delete path.

enforced_by: test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_rename_with_both_shortcuts_sends_one_save,
test:crates/farhelm-helm/src/store.rs::rename_moves_the_mark_and_key_with_the_template,
test:crates/farhelm-helm/src/store.rs::quick_launch_mark_follows_template_deletion_not_undo

### R-NRZS2: Fresh reads on every use

enforced_by: review

### R-G2G6C: Where the chord is advertised

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_button_help_names_the_chord_and_the_marked_template,
test:crates/gui/farhelm-gui/src/templates/rows_tests.rs::the_quick_launch_row_names_the_mark_and_launches_or_opens_templates

### R-QAPWR: The quick-launch chord

A held chord starts only once. While a New form waits for the user, whether or not its notice still shows, this chord,
the number keys, the sequence prefix, the template list chord and a template pick in the quick switcher bring that form
back with its draft and error, and apply no template.

enforced_by: test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::the_chord_launches_the_marked_template_unseen,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_press_brings_back_a_waiting_new_form,
test:crates/gui/farhelm-gui/src/actions_tests.rs::the_launch_chords_run_once_per_press_from_a_terminal

### R-SNQ66: Who keeps the chord

Other visible dialogs are modals other than the launcher; the chord does nothing to them.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::the_chord_and_number_keys_do_nothing_under_another_dialog,
test:crates/gui/farhelm-gui/src/actions_tests.rs::the_launch_chords_run_once_per_press_from_a_terminal

### R-K4BPH: No usable mark

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_missing_or_unusable_mark_opens_templates_with_its_hint

### R-4FH5Z: An incomplete marked template

An edited marked template that does not supply what its active launch kind needs opens New with it applied and a
prominent banner saying it needs more choices before it can launch. The banner for an incomplete Cmd+J or quick-switcher
pick does not recommend the sequence prefix.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::an_incomplete_mark_opens_new_with_its_choices_and_banner,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::the_incomplete_banner_follows_the_origin

### R-Y78T9: The chord in an open launcher

This applies while the session launcher is the only visible dialog. A refusal applies nothing from that press's
templates and does not discard a later press; model text typed before the press is still applied first (R-BFTM7). A
missing mark or failed read shows its refusal where `tl:` does, without opening Templates. While saving a template or
either Restart setup preference (R-5BEXS), consume the chord without changing the draft. On the page it is consumed
without changing any draft while a launch the launcher sent is pending, a quick launch is prepared out of sight or a
host change is in flight (R-QC80N), and a New form that waits for the user comes back instead, without the template
(R-QAPWR). A waiting form opened from its notice meanwhile (R-G2CDR) still takes it.

enforced_by: test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::presses_apply_to_the_open_launcher_in_order,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_missing_mark_or_failed_read_refuses_in_the_launcher,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_press_brings_back_a_waiting_new_form,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_press_after_a_shortcut_refusal_shows_its_own_reason,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_template_press_first_settles_a_typed_model,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::the_template_chord_changes_a_waiting_form_while_a_launch_is_out,
review

### R-ESBSE: Focus when a shortcut applies a template

Applying a template by shortcut to an open launcher leaves focus and the search text alone while the focused control
survives the edits. When the edits remove the focused control (a launcher question the template clears, say), focus
returns to the launcher's search, so typing continues there, unless the user pressed a key or clicked first (R-8E0C9);
it never leaves the launcher.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_shortcut_clearing_the_yolo_question_keeps_focus_and_selection,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_shortcut_removing_the_focused_control_moves_focus_to_the_search,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_permission_option_keeps_focus_while_the_warning_comes_and_goes,
review

### R-JAC03: Where a direct quick launch goes

In the quick switcher this means the Quick launch row. A pick in the templates section opens ordinary New for editing
(R-NBMCM).

Even beside a remote, sandbox or container session, the draft initially targets the helm's own machine. Apply the
templates in order (R-CM2KA, R-GGHZ4). If a template changes hosts and none supplies a folder, use the new host's home.
If New has to open, show that same draft without applying ordinary New's defaults. The destination's usual checks,
including YOLO confirmation, still apply.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::every_direct_shortcut_ignores_previous_launch_choices,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_quick_launch_without_a_folder_starts_at_home,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::an_incomplete_shortcut_still_starts_at_home, review

### R-ATB8Q: Whether success selects the session

This follows the launch-completion rules of the keyboard-focus part.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::presses_during_a_preparation_wait_and_its_result_respects_the_moved_on_rule,
review

### R-12PKE: Refusals reveal New

The revealed New shows the same draft with its error or confirmation; once the user has moved on, it is offered in a
notice (the keyboard-focus part).

enforced_by: test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_refused_yolo_quick_launch_asks,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_draft_the_launcher_refuses_is_shown_with_its_reason,
review

### R-6NG9A: Name sessions on quick launch

The switch is in Settings' **Sessions** section, beside **Skip session confirmations**.

enforced_by: test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::naming_is_off_when_its_preference_is, review

### R-PRE6K: When the naming dialog opens

Beyond R-6NG9A: the naming dialog opens over the session while its agent is already starting. It applies to the bolt
shortcut, number shortcuts, composed sequences, the quick-switcher row and the Cmd+J template list, even when a template
supplied the name.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::an_unseen_quick_launch_opens_naming_and_a_typed_name_renames,
review

### R-29D8Z: Naming reuses the rename editor

enforced_by:
test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::an_unseen_quick_launch_opens_naming_and_a_typed_name_renames,
review

### R-GSGD4: The naming dialog

The dialog is titled "Name new session". A line in its header says that the session has started, that naming it is
optional and that **Name sessions on quick launch** in Settings → Sessions turns the prompt off (R-6NG9A). The line is
there as soon as the dialog opens, even before the session's row arrives. Closing the dialog never stops the session.

The actual created name is focused and fully selected. If something else renames the session before the user edits the
field, the field shows the new title, fully selected if the old one still was. A changed name uses ordinary rename.
Closing returns to the new terminal.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::unchanged_enter_and_escape_keep_the_created_name,
test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::the_created_name_stays_selected_through_pushes_of_its_row,
test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::a_pushed_title_is_not_selected_once_the_caret_moved,
test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::quick_launch_explains_naming_before_and_after_the_session_row_arrives,
review

### R-57DWE: What only naming mode does

Ordinary list rename keeps its existing submission and focus-return behavior.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::unchanged_enter_and_escape_keep_the_created_name,
test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::a_byte_identical_save_keeps_the_name_and_a_one_character_change_renames

### R-Y88B9: Naming returns to the terminal

enforced_by: test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::cancel_and_close_return_to_the_new_terminal,
review

### R-PTJQY: When there is no naming dialog

A launch that revealed New gets none even if a later submission succeeds. A quick launch the user moved on from can be
renamed from its row.

enforced_by: test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::a_launch_that_revealed_new_is_not_named,
test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::a_quick_launch_the_user_moved_on_from_is_not_named

### R-Q0EMW: Number keys

The keys are independent of ⚡ and stored in the helm's shared preferences (R-8J3MK). A number key starts its template
through the same direct launch path as quick launch, and applies it to an open session launcher draft under the same
focus, ordering and refusal rules as the ⚡ chord. It reads bindings and templates fresh each time.

enforced_by: test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_number_key_launches_its_template_unseen,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::number_keys_apply_to_the_open_launcher

### R-DBAH9: Unbound and incomplete number keys

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::an_unbound_number_key_opens_templates_with_its_hint,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_number_keys_yolo_refusal_reveals_the_ordinary_question_over_its_draft

### R-DBRVK: Who keeps a number chord

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_held_number_key_acts_once_and_held_terminal_chords_repeat,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::the_chord_and_number_keys_do_nothing_under_another_dialog,
test:crates/gui/farhelm-gui/src/actions_tests.rs::every_physical_shortcut_runs_from_a_focused_terminal_and_never_reaches_it

### R-1SFYJ: Physical digit keys

Inside a sequence, ignore keypad digits even when they print the same character as a main-row key.

enforced_by: test:crates/gui/farhelm-gui/src/actions_tests.rs::the_position_decides_whatever_the_layout_prints,
test:crates/gui/farhelm-gui/src/actions_tests.rs::keypad_digits_and_extra_modifiers_do_not_match,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::unexpected_keys_keep_typing_and_the_terminator_out_of_the_program

### R-JPF35: The key menu

Every option has a description, and occupied keys name their template there. Accessible command names remain "No
shortcut" or the key chord; who holds the key and what choosing it does are in the accessible description, not in the
name.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_key_menu_offers_every_key_and_moves_the_chosen_one,
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_key_menu_names_the_templates_own_key_as_this_template,
review

### R-W02KS: Bindings are one-to-one

enforced_by:
test:crates/gui/farhelm-gui/src/templates/shortcuts_tests.rs::choosing_a_key_moves_it_and_frees_the_old_one,
test:crates/farhelm-helm/src/store.rs::rename_frees_a_stale_key_on_the_destination

### R-S53ZM: Partial templates on number keys

Only the combined setup must be launchable. Pressing such a key alone opens New with the template applied and a
prominent alert banner below the launcher actions, explaining that the template cannot launch on its own and how to
combine it with the sequence prefix. The banner goes about six seconds after application finishes, or when the user
starts editing.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_partial_number_key_opens_new_with_the_prefix_banner_for_six_seconds

### R-MMHY4: Key and bolt hover help

A partial template's key hover explains composition. Number keys do not relax the bolt's eligibility rule (R-W7W3F).

enforced_by: test:crates/gui/farhelm-gui/src/templates/shortcuts_tests.rs::hover_help_names_the_behavior_and_the_choice,
test:crates/gui/farhelm-gui/src/templates/shortcuts_tests.rs::only_a_launchable_template_may_be_marked

### R-8J3MK: Bindings are written whole

A GUI save re-reads the bindings first. R-TSDZ2 records the accepted overwrite, which the maintainer confirmed on
2026-10-21.

Accepted gap: a GUI save can still undo an agent's or the command line's binding change that lands between that read and
its write.

enforced_by: review

### R-1PGRT: Bound names need not exist

enforced_by: test:crates/farhelm-helm/src/preferences.rs::template_shortcuts_validate_replace_and_clear, review

### R-NE523: Keys through rename and delete

The two delete paths are the Templates dialog and the agent or command line.

enforced_by: test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_rename_with_both_shortcuts_sends_one_save,
test:crates/farhelm-helm/src/store.rs::rename_moves_the_mark_and_key_with_the_template,
test:crates/farhelm-helm/src/store.rs::template_shortcuts_follow_both_delete_paths_not_undo

### R-9NHHZ: An agent's number-key writes

This works as in the Templates editor; a key can still belong to a partial template.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::shortcut_edits_obey_the_template_and_binding_rules, review

### R-NJ651: The sequence prefix

Sequences outside the launcher start from intrinsic defaults (R-JAC03). In the launcher they edit the visible draft
(R-KP0KP). The single-chord shortcuts still work on their own. Text fields outside the session launcher keep their
normal Cut or text-direction key. In the launcher's own text fields the prefix starts a sequence only when no text is
selected; with a selection it keeps that normal Cut or text-direction key. A focused terminal counts as the terminal,
not as a text field, and accepts the prefix; a directly integrated agent's prompt editor is a text field and keeps its
key. The prefix arms nothing while a dialog other than the launcher holds the keyboard or while Save as template's panel
is open (R-B589R) or either Restart setup preference is saving (R-5BEXS). On the page while a quick launch is being
prepared, a launch the launcher sent is pending or a host change is under way, the pill explains the refusal and keeps
the keys through Enter or Escape (R-HMNHB). When only a New form waits for the user, the prefix brings it back and arms
nothing (R-66PF9).

enforced_by: test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::a_text_field_keeps_the_prefix,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_prefix_from_a_terminal_arms_a_sequence_that_takes_every_key,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::a_block_whose_first_line_is_empty_keeps_the_prefix_from_running

### R-93XYS: Sequence input

Bare physical number keys or their usual template chord queue templates in order; the ordinary ⚡ chord queues the
marked template. Printable characters, Shift for capitals included, build a word. Space, with or without Shift, queues
that word; an empty Space does nothing. A bare physical number key that types a character adds it to a word in progress;
with no word in progress it queues that number. A digit typed with Shift alone can start a word on layouts that type
digits that way. A number or ⚡ chord first queues any unfinished word, then its bound template. Backspace removes the
last character of the unfinished word, never a queued entry. Enter first queues any unfinished word.

enforced_by: test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::keys_queue_entries_in_typing_order,
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::a_bare_digit_extends_a_word_with_its_printed_character,
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::an_empty_space_queues_nothing,
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::backspace_edits_only_the_unfinished_word_by_scalar

### R-NRR41: Tab completes a name

Tab also does nothing while the advisory catalog (R-RJXBB) is loading or unavailable, or when the word is empty, unknown
or ambiguous. Tab can queue an existing name containing spaces as one entry. If no template has exactly the completed
name at Enter, the whole sequence is refused and no other template stands in for it.

enforced_by: test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::tab_needs_known_names_and_a_word,
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::tab_completes_only_a_unique_match,
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::a_completed_name_is_exact_at_enter

### R-4SWP9: Names a sequence cannot type

This is an accepted gap.

enforced_by: review

### R-P0EZP: How typed words resolve

Words resolve against the current templates.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::words_match_exact_then_lowercase_exact_then_prefix

### R-G97KT: Unknown and ambiguous words

A word's refusal wins over an unbound number key in the same sequence. In the launcher the refusal appears below the
command field without changing the draft.

enforced_by: test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::a_word_refusal_wins_over_any_key_refusal,
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::the_candidate_cap_never_limits_ambiguity,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sequence_in_the_launcher_applies_or_refuses_there

### R-HMNHB: An armed sequence takes typing

A refusal at the prefix only listens for Enter or Escape. It consumes every other key without editing, cancelling or
passing it on, even after the launcher becomes free. The usual non-key cancellations still apply (R-APRGK).

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_busy_prefix_keeps_the_name_and_terminator_out_of_the_terminal,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_prefix_from_a_terminal_arms_a_sequence_that_takes_every_key

### R-KP0KP: What Enter does

Apply the stacking rules in R-GGHZ4. A direct launch goes through the same defaults, validation and admission as quick
launch. If R-2456G requires a warning, show it in New and wait for a fresh Launch before submitting. Show any model,
effort or approval choices the sequence dropped automatically and never restored or explicitly replaced or cleared, even
when New never appears. In the session launcher each completed sequence is one refusal unit, and the pill says "apply"
instead of "launch".

enforced_by:
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::enter_applies_in_order_through_the_captured_bindings,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sequences_enter_launches_unseen,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::an_escalating_sequence_waits_for_a_fresh_launch,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::an_unseen_sequence_reports_the_lost_model,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sequence_in_the_launcher_applies_or_refuses_there, review

### R-KQ634: An unbound key in a sequence

Inside the launcher the draft does not change.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::enter_with_an_unbound_key_opens_templates_with_its_hint,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sequence_in_the_launcher_applies_or_refuses_there

### R-KANNM: Sequence refusals outside the launcher

A refusal names its template. The incomplete-result banner reads "This sequence is missing required fields. Fill them in
above to launch.", whether one or several templates were queued, and follows the number-key banner's expiry and
dismissal rules (R-S53ZM). A YOLO question uses the same fallback as a refusal.

enforced_by: test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sequence_that_cannot_launch_opens_new,
review

### R-BK6BT: Bindings and the pill

Enter captures the bound names currently shown in the pill.

enforced_by: test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::bindings_are_copied_when_the_prefix_starts,
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::enter_queues_the_word_and_an_empty_sequence_is_nothing

### R-CST41: The sequence pill

A non-modal amber status pill shows queued entries as chips and the word in progress. It is centered over the main area;
while a session is open it sits 9 pixels lower in the Mac window, which in the usual layout puts it at the terminal's
center (lines above the terminal, such as a long notice or the stale band, leave it a little above the terminal's
center). Its hint names typing, Tab, Enter and Escape. For a refused prefix (R-HMNHB) the pill shows only the reason and
that Enter or Escape dismisses it. Neither the pill nor the candidate list takes focus or pointer input. Under the
launcher the prefix arms the launcher's form of the sequence, whose pill says "apply" and stays at the bottom of the
main area so it does not cover the launcher. The pill is larger, with a soft amber halo, and never loops. It fades in
over 200 ms at full size, without scaling, and has no entrance motion under reduced motion.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_prefix_with_no_session_open_centers_the_pill_on_the_main_area,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_launcher_form_says_apply_and_sits_at_the_bottom,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_pill_shows_chips_the_word_and_its_candidates,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_pill_fades_in_once_per_sequence, review

### R-RJXBB: The pill's candidates

While a word is in progress, a list below the pill shows at most five matching template names, exact matches before
prefixes and catalog order within each tier; non-matches are absent. The names come from the app's current template list
each time the pill draws, so a template added or renamed while the pill is up shows at once; while the helm reports the
templates unavailable there are no candidates and Tab does nothing. Candidates are advisory: they never gate Enter or
decide what Enter launches. Only a name completed with Tab is fixed (R-NRR41).

enforced_by: test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_pill_shows_chips_the_word_and_its_candidates,
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::matching_names_are_ordered_by_tier_then_catalog, review

### R-APRGK: What cancels a sequence

For a refused prefix R-HMNHB governs the keys. Otherwise Escape cancels and is consumed. A second prefix does the same.
A click, switching windows or opening a dialog cancels. Only a deliberate unrelated shortcut such as Ctrl+C cancels and
reaches its normal target. Ignore unexpected keys, including keypad digits, arrows, Shift+Backspace and Shift+Enter. The
sequence keeps the next keystrokes through Enter or Escape. Meta, Control and Shift on their own do not cancel.

enforced_by: test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::escape_cancels_and_never_reaches_the_program,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::unexpected_keys_keep_typing_and_the_terminator_out_of_the_program,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::a_cancelling_key_that_passes_on_keeps_its_repeats,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::a_press_or_the_window_going_inactive_cancels,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::a_dialog_keeps_the_keyboard_from_the_prefix_and_an_armed_sequence,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::modifiers_alone_and_held_repeats_change_nothing

### R-22S0V: Held keys repeat nothing

A held prefix starts at most one sequence, from its first press. In a launcher text field, a prefix still held after it
cut the selection starts none. The Enter, Escape or second prefix that ends a sequence goes nowhere while it stays down,
whatever has focus afterwards and even if its modifiers come up first. A new press counts at once, and a click ends the
guard (R-TJPYT). A key that cancels a sequence and passes on (R-APRGK) keeps its repeats where it went.

enforced_by: test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::modifiers_alone_and_held_repeats_change_nothing,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::a_key_held_after_it_ends_a_sequence_goes_nowhere,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::a_key_held_after_it_ends_a_sequence_leaves_new_session_alone,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::a_cancelling_key_that_passes_on_keeps_its_repeats,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sequences_enter_launches_unseen,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sequences_held_enter_leaves_the_naming_editor_open,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::by_the_mac_rule_a_held_cut_never_runs_the_handler,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::by_the_linux_rule_a_held_chord_runs_the_handler_once

### R-2F5EB: The template list

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::the_chord_opens_the_template_list_from_a_terminal,
review

### R-42F0M: Template list rows

Typing filters without a prefix. The rows show the same marks, names and summaries as the quick switcher's template
rows, with a bolt for the quick-launch template and a key chip for any assigned number shortcut. The "opens New" tag
marks a template whose saved choices are incomplete.

enforced_by: review

### R-2DQ0C: Templates that still need New

Even a template whose saved choices are complete can need New.

enforced_by: review

### R-2ECM7: Starting from the list

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::a_click_starts_the_clicked_template_and_leaves_the_hosts_panel,
review

### R-PZRJ5: Exact names win the highlight

Arrowing to another row changes that choice. The first results after a wait count as a fresh choice if no template has
yet been chosen for this query.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::a_pushed_exact_name_waits_for_an_edit,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::editing_after_a_push_selects_the_exact_name,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::an_exact_name_is_started_over_an_earlier_match_until_the_arrows_move

### R-MVFNJ: Enter with nothing to start

The missing-name error is R-CD1K3's preparation error in New.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::with_no_match_enter_does_nothing_and_escape_or_a_press_outside_closes,
review

### R-EYW5X: Partial templates open New

A partial template is one whose saved choices are incomplete; it is not launched.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::a_partial_template_opens_new_with_its_choices_applied

### R-CD1K3: A pick is by name

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::a_pick_uses_the_template_as_the_store_holds_it_now

### R-4TAWW: When the template list chord does nothing

Beyond R-QHKAV (accepted list chords never reach the terminal's program): the chord does nothing while any modal is
open, including New, Clone, Replace with and hidden quick-launch preparation, or before preferences finish loading.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::the_chord_does_nothing_during_a_hidden_preparation,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::the_chord_opens_the_template_list_from_a_terminal,
review
