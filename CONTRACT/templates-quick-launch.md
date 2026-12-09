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
- R-W7W3F: Eligibility to be marked or launched directly: agent templates need an agent, command templates a nonblank
  command, custom agents a registration ID.
- R-6Q7WN: An agent may set or clear the ⚡ mark via `farhelm agent template create`/`edit` behind an approval card; the
  helm applies the Templates editor's eligibility rule.
- R-ERVXQ: Renaming the marked template repoints the mark first; deleting it clears the mark, and Undo never restores
  the mark.
- R-NRZS2: The shortcut reads the mark and templates fresh on each use, so agent or command-line changes take effect at
  once.
- R-G2G6C: Templates' hover and a separate quick-switcher row advertise the quick-launch chord and the marked template's
  name.
- R-QAPWR: Cmd+P (macOS) or Ctrl+Shift+P elsewhere starts the marked template directly when no dialog is open, without
  showing the launcher on success.
- R-SNQ66: The quick-launch chord never reaches the terminal; visible dialogs other than the launcher keep the keyboard;
  a held chord acts once.
- R-K4BPH: With no usable ⚡ mark and no dialog open, the chord opens Templates with an explanation.
- R-4FH5Z: An incomplete marked template opens New with it applied and a prominent "needs more choices" banner; the same
  for incomplete Cmd+J or switcher picks.
- R-Y78T9: With only the launcher open, the chord applies the template to its draft and leaves Launch to the user;
  presses apply in order (refusals and busy states in detail).
- R-ESBSE: Applying by shortcut to the open launcher leaves focus and search text alone while the focused control
  survives; where focus goes when the edits remove it is undecided (open question).

**What a quick launch does**

- R-JAC03: A direct quick launch uses New's launch path; placement defaults to the open session's original ordinary host
  if listed, else this machine.
- R-ATB8Q: A quick launch's success selects the new session only if the user pressed no key or pointer button since
  dispatch or their last launcher answer.
- R-12PKE: A refused quick launch or YOLO question reveals New with the same draft, or a notice once moved on; nothing
  bypasses admission; no self-retry.

**Naming after a quick launch**

- R-6NG9A: **Name sessions on quick launch** is on by default, even when the helm never stored a choice; turning it off
  disables the quick-launch naming prompt.
- R-PRE6K: When New was never shown and success selects the session, the naming dialog opens, unless Name sessions on
  quick launch is off (applies to all quick paths).
- R-29D8Z: When the quick-launch naming dialog opens (R-PRE6K), it is the rename editor in naming mode, without holding
  up agent startup.
- R-GSGD4: The naming dialog selects the created name; unchanged Enter or Escape sends no rename; the terminal takes no
  input while it is open.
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
  excluded.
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
  or with text selected in a launcher field (refusals in detail).
- R-93XYS: In a sequence, the number and ⚡ chords queue templates, as does a bare number key unless it types into a
  word in progress; printable characters build a word that Space queues (list in detail).
- R-NRR41: Tab queues the full template name when the advisory catalog is available and the word uniquely identifies one
  (an exact match beats prefixes); otherwise Tab does nothing.
- R-4SWP9: With both `my project` and `myproject` stored, `my project` is reachable only by number key or the launcher;
  no quoting or cycling exists.
- R-P0EZP: Typed words resolve as case-sensitive exact, then unique case-insensitive exact, then unique case-insensitive
  prefix (Rust Unicode lowercase).
- R-G97KT: An unknown or ambiguous word refuses the whole sequence, naming it and any candidates; outside the launcher
  New opens with the error.
- R-HMNHB: While a sequence is armed, typed characters never reach the terminal's program.
- R-KP0KP: Enter applies the queued templates in order and launches like quick launch; inside the launcher it applies to
  the draft without launching.
- R-KQ634: An unbound key in a sequence opens Templates with a hint at Enter outside the launcher, or shows a refusal
  below the command field inside it.
- R-KANNM: Outside the launcher a sequence refusal reveals New with the draft; an incomplete result opens New with a
  fixed banner (text in detail).
- R-BK6BT: Bindings refresh when the prefix starts and Enter uses the names shown in the pill; Enter with nothing queued
  cancels and opens nothing.
- R-CST41: A non-modal amber pill shows queued chips and the word, takes no focus or pointer input, and sits at the main
  area's bottom over the launcher; its place beside an open session and its entrance motion are undecided (open
  question).
- R-RJXBB: While a word is typed, up to five matching names show below the pill (exact first) and never decide what
  Enter launches; where they read the names is undecided (open question).
- R-APRGK: A sequence has no timeout; Escape, a click, a window switch, a dialog or any non-sequence key cancels it
  (lone modifiers do not).
- R-22S0V: Repeated held keys add nothing to a sequence and never launch again.

**The template list (Cmd+J)**

- R-2F5EB: Cmd+J (macOS) or Ctrl+Shift+J (Linux) opens a template-only list when no dialog is open, following the quick
  switcher's focus, Escape, loading and modal rules.
- R-42F0M: The template list shows quick-launch and number hints when empty, filters names like `tl:`, and marks rows
  with bolt, number chip and an "opens New" tag.
- R-2DQ0C: A template without the "opens New" tag can still need New when current launch inputs cannot be resolved.
- R-2ECM7: Enter starts the highlighted template, and a click starts the clicked row's template, through the fresh
  quick-launch path.
- R-PZRJ5: A template name exactly equal to the trimmed query (case-sensitive) is highlighted over an earlier substring
  match, and Enter starts it.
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
registration ID. The same rule decides whether a template or a combined sequence can launch directly. A marked template
that does not qualify can still be unmarked.

enforced_by: test:crates/gui/farhelm-gui/src/templates/shortcuts_tests.rs::only_a_launchable_template_may_be_marked,
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::an_ineligible_bolt_is_unavailable_unless_it_is_lit

### R-6Q7WN: An agent's mark writes

The helm and the Templates editor share one eligibility check.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::shortcut_edits_obey_the_template_and_binding_rules,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_shortcut_only_edit_and_listing

### R-ERVXQ: The mark through rename and delete

The rename repoints the mark before deleting the old name; deleting clears the mark through the shared delete path.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_rename_saves_moves_the_mark_and_key_then_deletes_the_old_name,
test:crates/farhelm-helm/src/store.rs::quick_launch_mark_follows_template_deletion_not_undo

### R-NRZS2: Fresh reads on every use

enforced_by: review

### R-G2G6C: Where the chord is advertised

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_button_help_names_the_chord_and_the_marked_template,
test:crates/gui/farhelm-gui/src/templates/rows_tests.rs::the_quick_launch_row_names_the_mark_and_launches_or_opens_templates

### R-QAPWR: The quick-launch chord

A held chord starts only once.

enforced_by: test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::the_chord_launches_the_marked_template_unseen,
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

This applies while the session launcher is the only visible dialog. A refusal changes nothing from that press and does
not discard a later press. A missing mark or failed read shows its refusal where `tl:` does, without opening Templates.
During a launch or while saving a template, the chord is consumed without changing the draft. A hidden quick-launch
launcher consumes the chord without applying it.

enforced_by: test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::presses_apply_to_the_open_launcher_in_order,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_missing_mark_or_failed_read_refuses_in_the_launcher,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_press_after_a_shortcut_refusal_shows_its_own_reason,
review

### R-ESBSE: Focus when a shortcut applies a template

Common ground: applying a template by shortcut to an open launcher leaves focus and the search text alone while the
focused control survives the edits.

open-question: P0130.4 says applying by shortcut "leaves focus and search text alone, unless its edits remove the
focused control, when focus returns to the launcher's search"; I0860.5 says "a control the edits remove hands focus on
through the focus coordinator, not yet to the search". Today the code leaves a removed control's focus to the focus
coordinator's recovery, which does not return it to the launcher's search. Where does focus go? The other side is
R-VYHXV. Old precedence, not a resolution: under I0001.2 (now R-STXSN) the product spec governs observable behavior,
which favours P0130.4's side (focus returns to the launcher's search).

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_shortcut_clearing_the_yolo_question_keeps_focus_and_selection,
review

### R-JAC03: Where a direct quick launch goes

It uses New's ordinary launch path and working-directory default for the destination host. Placement defaults to the
open session's original host if it is still listed and that host is ordinary; otherwise to this machine, including
beside a sandbox or container session. The template can override placement and the other fields it supplies.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_quick_launch_without_a_folder_starts_in_the_hosts_last_folder,
review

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

The actual created name is focused and fully selected. A changed name uses ordinary rename. Closing returns to the new
terminal.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::unchanged_enter_and_escape_keep_the_created_name,
test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::the_created_name_stays_selected_through_pushes_of_its_row,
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

enforced_by: test:crates/gui/farhelm-gui/src/actions_tests.rs::the_position_decides_whatever_the_layout_prints,
test:crates/gui/farhelm-gui/src/actions_tests.rs::keypad_digits_and_extra_modifiers_do_not_match

### R-JPF35: The key menu

Every option has a description, and occupied keys name their template there. Accessible command names remain "No
shortcut" or the key chord; ownership and binding help are separate accessible descriptions.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_key_menu_offers_every_key_and_moves_the_chosen_one,
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_key_menu_names_the_templates_own_key_as_this_template,
review

### R-W02KS: Bindings are one-to-one

enforced_by: test:crates/gui/farhelm-gui/src/templates/shortcuts_tests.rs::choosing_a_key_moves_it_and_frees_the_old_one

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

enforced_by: test:crates/gui/farhelm-gui/src/templates/shortcuts_tests.rs::a_rename_moves_only_the_old_names_key,
test:crates/farhelm-helm/src/store.rs::template_shortcuts_follow_both_delete_paths_not_undo

### R-9NHHZ: An agent's number-key writes

This works as in the Templates editor; a key can still belong to a partial template.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::shortcut_edits_obey_the_template_and_binding_rules, review

### R-NJ651: The sequence prefix

Sequences compose templates without changing the single-chord shortcuts. Text fields outside the session launcher keep
their normal Cut or text-direction key. In the launcher's own text fields the prefix starts a sequence only when no text
is selected; with a selection it keeps that normal Cut or text-direction key. A focused terminal counts as the terminal,
not as a text field, and accepts the prefix. The prefix arms nothing while a dialog other than the launcher holds the
keyboard or the launcher is busy with a launch or a host change (R-66PF9), or while Save as template's panel is open
(R-B589R).

enforced_by: test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::a_text_field_keeps_the_prefix,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_prefix_from_a_terminal_arms_a_sequence_that_takes_every_key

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
or ambiguous. Tab can queue an existing name containing spaces as one entry.

enforced_by: test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::tab_needs_known_names_and_a_word,
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::tab_completes_only_a_unique_match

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

enforced_by:
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_prefix_from_a_terminal_arms_a_sequence_that_takes_every_key

### R-KP0KP: What Enter does

Later edits win. A direct launch goes through the same defaults, validation and admission as quick launch. In the
session launcher each completed sequence is one refusal unit, and the pill says "apply" instead of "launch".

enforced_by:
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::enter_applies_in_order_through_the_captured_bindings,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sequences_enter_launches_unseen,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sequence_in_the_launcher_applies_or_refuses_there

### R-KQ634: An unbound key in a sequence

Inside the launcher the draft does not change.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::enter_with_an_unbound_key_opens_templates_with_its_hint,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sequence_in_the_launcher_applies_or_refuses_there

### R-KANNM: Sequence refusals outside the launcher

A refusal names its template. The incomplete-result banner reads "This sequence doesn't make a complete setup. Complete
it above.", whether one or several templates were queued, and follows the number-key banner's expiry and dismissal rules
(R-S53ZM). A YOLO question uses the same fallback as a refusal.

enforced_by: test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_sequence_that_cannot_launch_opens_new,
review

### R-BK6BT: Bindings and the pill

Enter captures the bound names currently shown in the pill.

enforced_by: test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::bindings_are_copied_when_the_prefix_starts,
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::enter_queues_the_word_and_an_empty_sequence_is_nothing

### R-CST41: The sequence pill

Common ground: a non-modal amber status pill shows queued entries as chips and the word in progress, centered over the
main area when no session is open. Its hint names typing, Tab, Enter and Escape. Neither the pill nor the candidate list
takes focus or pointer input. Under the launcher the prefix arms the launcher's form of the sequence, whose pill says
"apply" and stays at the bottom of the main area so it does not cover the launcher. The pill is larger, with a soft
amber halo, never loops, and has no entrance motion under reduced motion.

open-question: two points are undecided. Where the pill sits while a session is open: P0132.12 says it "is centered over
the terminal area, or the main area with no session open"; I0861.7 (R-SG8P5) says it is "anchored to the main pane in
every connected state ... 9 pixels lower in the Mac window while a session is open", which may be compatible (the offset
approximating the terminal area). What its entrance is: P0132.12 says "a short fade/scale entrance that is disabled for
reduced motion"; I0172.2 (R-20AN9) says "Only the fade is drawn (a deviation from the old entrance, to surface to the
maintainer)"; I0861.9 (R-NHPWW) says "The old 200 ms entrance is not drawn". Today the code anchors the pill to the main
pane, 9 pixels lower in the Mac window while a session is open, and fades it in once per armed sequence at full size,
with no scale and no motion under reduced motion. Does the pill center over the terminal area while a session is open,
and should its entrance fade and scale, fade only, or have no entrance animation? The other sides are R-SG8P5, R-20AN9
and R-NHPWW. Old precedence, not a resolution: under I0001.2 (now R-STXSN) the product spec governs observable behavior,
which favours P0132.12's side (centered over the terminal area while a session is open, with a short fade and scale
entrance).

enforced_by:
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_prefix_with_no_session_open_centers_the_pill_on_the_main_area,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_launcher_form_says_apply_and_sits_at_the_bottom,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_pill_shows_chips_the_word_and_its_candidates,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_pill_fades_in_once_per_sequence, review

### R-RJXBB: The pill's candidates

Common ground: while a word is in progress, a list below the pill shows at most five matching template names, exact
matches before prefixes and catalog order within each tier; non-matches are absent. Candidates and Tab are advisory:
they never gate Enter or decide what Enter launches.

open-question: P0132.13 says "Candidates and Tab use an independent catalog read when the prefix starts, which never
gates Enter or decides what Enter launches"; I0861.8 (R-NX9XK) says "Its candidates read the store's template names on
every draw; Tab and the candidates have none while the templates collection is unavailable". Today the code reads the
store's names on every draw. Which source holds? The other side is R-NX9XK. Old precedence, not a resolution: under
I0001.2 (now R-STXSN) the product spec governs observable behavior, which favours P0132.13's side (an independent
catalog read when the prefix starts).

enforced_by: test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_pill_shows_chips_the_word_and_its_candidates,
test:crates/gui/farhelm-gui/src/templates/sequence_tests.rs::matching_names_are_ordered_by_tier_then_catalog, review

### R-APRGK: What cancels a sequence

Escape cancels and is consumed. A click, switching windows or opening a dialog cancels. Non-sequence keys, including
arrows, other chords and Shift+Enter, cancel and reach their normal target. Meta, Control and Shift on their own do not
cancel.

enforced_by: test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::escape_cancels_and_never_reaches_the_program,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::a_non_sequence_key_cancels_and_reaches_the_program,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::a_press_or_the_window_going_inactive_cancels,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::a_dialog_keeps_the_keyboard_from_the_prefix_and_an_armed_sequence,
test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::modifiers_alone_and_held_repeats_change_nothing

### R-22S0V: Held keys repeat nothing

enforced_by: test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::modifiers_alone_and_held_repeats_change_nothing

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

Arrowing to another row changes that choice.

enforced_by:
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
