# Templates in the GUI: internals

Rules for changing how template shortcuts dispatch, how sequences capture keys, how a batch applies to the launcher's
draft, how Save as template reads the launcher, and how the Templates dialog edits and deletes. The product promises are
in the root parts `templates` and `templates-quick-launch`.

## Summary

**Dispatch**

- R-X1P69: The ⚡ chord and the number keys are handled on the main view's ground, so they reach the dispatcher wherever
  focus is.
- R-8WRYM: Direct shortcuts read the mark, number keys and templates from the helm-pushed store at the press; that store
  is the fresh read R-NRZS2 asks for.
- R-QC80N: On the page a template press acts only while no dialog or menu holds the keyboard and the launcher is free
  (busy states in detail). A waiting New form alone comes back instead (R-G2CDR). A busy page still captures a refused
  sequence (R-66PF9).
- R-2TKVM: Otherwise the prefill for that origin (R-JAC03) goes into an unseen launcher held in the launch slot while it
  reads its model catalog; New and, on the page, the shortcuts and the sequence prefix treat it as busy; the page's
  pointer input is not blocked yet (the known gap of R-QSX65).
- R-2CBD0: Once the catalog read answers, the batch applies to the unseen draft through the one application path, all or
  none, against the catalog. A refusal shows New with that origin's prefill and the reason.
- R-AFV1Z: An escalating direct sequence reveals New before submission and waits for a fresh Launch. If the user moved
  on, the form waits behind a notice that says it needs review. Start the red warning when shown. Otherwise
  `stacked_quick_launch_eligible` decides whether the prepared draft starts unseen through the launcher's own submit
  path or is shown with the origin's banner. The launcher's own checks keep their authority.
- R-J3WHH: A launcher started unseen is marked never shown until first drawn; if its success opens the session with that
  mark standing, the sidebar's Rename opens in naming mode unless `name_session_on_quick_launch` is false.
- R-7T8S2: From the submit on, a quick launch's outcome is the launcher's; the dispatcher watches no reply.
- R-P2NN2: Read templates and bindings at the press and hosts when the batch applies. Direct template launches (R-JAC03)
  wait for the catalog but never use the open session, remembered wrappers or history. Only other unseen launches
  capture the open session at the press and wait for history if needed.
- R-680DB: A launcher prepared out of sight and shown after the user moved on waits behind the launch notice, as a
  refused launch does.
- R-TAVZQ: The needs-more-choices hint is not stored and does not change launch admission.

**Sequences**

- R-H3AH3: A completed sequence resolves through its own copy of the bindings taken when the prefix was accepted, so an
  unbound reference stays unbound.
- R-S2VJ4: Typed sequence words stay apart from exact-name references, which include a name completed with Tab, and
  every typed word resolves before any of those or any binding, so an unknown or ambiguous word wins over an unbound
  key.
- R-B5FWY: Typed template names match case-sensitive exact, then unique Unicode-lowercase exact, then unique lowercase
  prefix; an ambiguity reports every competitor in the winning tier.
- R-6TN6J: An exact-name reference whose template is gone is refused, so a renamed or deleted captured binding cannot
  select a different template.
- R-66PF9: The sequence prefix is an app key-context action: text fields keep the chord (launcher fields with nothing
  selected excepted, R-V68XJ). A focused terminal hands it on. Another dialog keeps its keys. A busy page shows the
  refusal and captures keys through Enter or Escape. A waiting New form alone comes back instead (R-G2CDR).
- R-V68XJ: Launcher text fields begin a sequence on the chord only with nothing selected; with a selection a Mac field
  keeps Cut and a Linux field leaves the chord to the field (per-platform details in detail).
- R-RQRZR: While a sequence is armed, every key-down goes to it first: sequence keys feed it, Escape and a second prefix
  cancel and are consumed. Keep unexpected keys inside the sequence. Only deliberate unrelated shortcuts cancel and pass
  on (refused prefix excepted, R-HMNHB).
- R-VWH4W: A press in the window, the window going inactive, a reset, or a dialog opened since the prefix (at the next
  key) also cancel a sequence; commits without a key-down are dropped while armed.
- R-SG8P5: The sequence pill is the layer manager's display-only amber pill with a halo, anchored to the main pane in
  every connected state and 9 pixels lower in the Mac window while a session is open.
- R-NX9XK: The sequence pill's candidates and Tab read the store's template names on every draw and have none while the
  templates collection is unavailable; the candidates never decide what Enter launches, and a name Tab completed is
  matched exactly at Enter (R-S2VJ4).
- R-NHPWW: The sequence pill fades in once per armed sequence at full size, without scaling, and never animates its
  entrance under reduced motion.
- R-S4VRW: Enter queues the word and resolves: an empty sequence opens nothing, an unbound key opens Templates and other
  refusals open New outside the launcher, and inside the launcher every refusal shows there.

**Quick switcher and Cmd+J**

- R-66XHN: The template row search matches a lowercased substring of the name, in the helm's order; rows carry the mark
  and summary from the current store.
- R-N1B4X: Cmd+J rows also draw the ⚡, the number key and a tag when `stacked_quick_launch_eligible` says New must
  complete the template, the same synchronous rule dispatch uses.
- R-NBMCM: A pick from the switcher's templates section opens New on its prefill at once and applies the template as a
  launcher press, never launching; a Launch press before it applies is refused (R-TZDNA). A waiting New form comes back
  instead (R-G2CDR).
- R-SETXJ: Switcher section picks, the Quick launch row and Cmd+J picks act only once the switcher has closed, and bring
  back a waiting New form instead of acting (R-G2CDR); while the launcher is busy, their rows and the New session row
  are unavailable with the reason, and Enter on one keeps the switcher open with its text and shows the reason.
- R-9356G: A quick launch that starts from the page or shows New there also returns the sidebar from its Hosts panel to
  Sessions.
- R-WN9TW: The Cmd+J list and the switcher's `tl:` section keep their choice by template name through pushes and failed
  reads. Cmd+J prefers an exact name only when choosing afresh (R-PZRJ5).
- R-BSNBS: The Cmd+J list does not open while a quick launch is being prepared, while a launch the launcher sent is
  pending, while a New form waits for the user (refused, questioned or prepared by a template, whether or not its notice
  still shows), or during a host change in flight; a waiting New form comes back instead (R-G2CDR).

**Presses in the open launcher**

- R-0QTCA: While the session launcher holds the keyboard, a template press or completed sequence applies to its draft
  and leaves Launch to the user; who holds the keyboard is decided by a weak slot, never a downcast.
- R-TZDNA: Each press or sequence in the launcher is its own batch against the catalog it read; a batch arriving during
  the catalog read waits in order, and Launch and Save as template are refused with a reason while it waits. The user's
  own edit drops the waiting batches and says so, and a press that makes such an edit launches nothing. A launch press
  counts only from a frame that showed the last applied batch.
- R-QWG1W: A taken `tl:` row in the composer search is one batch, keeping the launch kind unless the template sets one.
- R-B589R: While Save as template is open or either Restart setup preference is saving (R-5BEXS), shortcuts and template
  picks leave the draft alone and the prefix arms nothing. While Save as template is open, disable template rows in the
  side column and `tl:` search with a reason. Show it below the command field on Enter and clear it when the panel
  closes. The panel does not open while a press waits for the catalog (R-TZDNA). During a launch the launcher sent, a
  press on the page is taken without effect (details in detail).

**Application**

- R-P14BV: Applying templates takes one batch at a time, all or nothing: fold on a snapshot, then replay the accepted
  templates through the draft's hand-edit methods, setting directly only what has no hand edit and the YOLO answer the
  fold settled.
- R-XWHTV: Before folding, the UI drops template assignments equal to the held values (Replace with's host; Restart
  with's kind, agent, host, folder, title); others refuse (exceptions in detail).
- R-01R5P: Applying a template clears the Recent filter (R-CHJ9S). Otherwise recent setups and a pending checkout
  preview react as to hand edits, as do remembered defaults except during direct template application (R-JAC03). No
  template provenance is tracked.
- R-04NHW: Switching the launch type keeps an omitted initial prompt in the draft; only a supported final launch can
  send it.
- R-4XYRN: Judge permission escalation once per batch. In a visible launcher compare the draft after the batch's last
  agent switch or default-permission reset (`permissions: null`) with the draft before the batch, unless that template
  or a later one explicitly named the final permission mode. Outside it, only a sequence ending on an agent compares
  permissions under R-5RZZ4. Undo always restores the pre-batch draft.
- R-N3XR3: Compute the changed-settings notice once from the net difference between the Agent draft before the batch and
  after it. For direct sequences include automatic losses of earlier templates' choices. Explicit replacements,
  intentional clears and restorations cancel a loss. Show the remaining losses on the visible form even on Command, or
  in one window notice at application if starting unseen. Omit the permission sentence when the red escalation banner
  already explains it. Leave an existing notice alone when no template edited the agent type, custom agent, model,
  effort, permissions or permission flags.
- R-6BFEX: A template's GitHub destination is parsed as `owner/repo` before anything applies (else the whole batch is
  refused) and is chosen as a repository suggestion pick is; saving in the app refuses text that does not parse.
- R-7G3WV: The snapshot reads a chosen managed-checkout repository as the destination, an unchosen repository query as
  none, and never the folder set aside while a checkout is chosen.
- R-Q2YRG: In the launcher, `tl:name` offers templates, and it is the only search scope that does.

**Save as template**

- R-PQZPJ: Save as template reads the launcher through the same snapshot reader as template application, including raw
  relayed text, destination, name, and any host/folder installation mismatch at open time, keeping the captured
  candidate fixed while open.
- R-GESSP: Save as template offers only the active tab's values and tells explicit choices apart from remembered
  defaults and Clone's inherited placement, using the draft's own touched marks.
- R-DRAAD: The launcher holds Cancel, Close and Escape while a template save is in flight, and Launch while the Save as
  template panel is open.

**Templates dialog editor**

- R-6E2MM: The template editor offers the launcher's placement choice (Existing host, New container, New sandbox), with
  a recipe and place pair for either environment segment.
- R-1V9GY: The Templates editor's draft holds the wire fields: absence means no visible field, explicit null resets and
  false approval assertions survive editing, and add/remove changes presence.
- R-72V1B: The template editor's per-harness choices use the shared capability answers, release catalog and value check
  (custom agents also R-HBESS). Incompatible choices stay visible and block save, and fields need not form a complete
  launch.
- R-GFBK1: Of the built-in agent types, a Command template's agent type offers only those a command launch may declare:
  no shell (R-8TXJ4) and no directly integrated agent (R-YHNGN); None, Custom and registered custom agents stay
  (R-XR5J9).
- R-1AB5B: Opening another row, new, duplicate, close and Escape share one pending departure and the same centered
  save/discard/keep-editing question; Keep editing and Escape return focus to where it was before the question opened
  when inside the editor, else to the Name field.
- R-QXHSW: Save keeps the selected editor and refreshes its baseline; duplicate opens an unsaved copy with a free name.
- R-5ETNV: Duplicate's suggested name keeps the 128-byte template name cap and the collision search.
- R-MFVYP: Templates editor writes are serialized and disable navigation until their outcome is known.

## Rules

### R-X1P69: The chord and number keys work wherever focus is

The ⚡ chord and the number keys (one action carrying the digit, run by the physical-key table) are handled on the main
view's ground, so they reach the dispatcher from wherever focus is.

enforced_by: review

### R-8WRYM: Direct shortcuts read the pushed store at the press

Beyond R-NRZS2: Direct shortcuts read the mark, the number keys and the templates from the store the helm pushes, at the
press. Every change reaches the store as the helm sees it, and a change this window makes is pushed before its reply.

enforced_by: review

### R-QC80N: On the page a press needs a free launcher

Beyond R-Y78T9: In the open launcher a press applies there (R-0QTCA). On the page it acts only while no dialog or menu
holds the keyboard and the launcher is free: no quick launch being prepared, no launch the launcher sent pending (a
plain Replace or Restart does not count), no New form waiting for the user (R-BSNBS), no host change in flight. If only
a waiting New form holds it back, the press, or the sequence prefix, brings that form back without applying a template.
Otherwise it is taken without effect except that a busy page captures a refused sequence (R-66PF9).

enforced_by: test:dispatch_tests.rs::the_chord_and_number_keys_do_nothing_under_another_dialog,
test:dispatch_tests.rs::a_press_brings_back_a_waiting_new_form,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::a_waiting_new_form_holds_quick_launches_until_it_is_back,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_dismissed_replace_with_form_stays_and_blocks_nothing

### R-2TKVM: Quick launches are prepared in an unseen launcher

Otherwise the prefill for that origin (R-JAC03) goes into a launcher made out of sight and held in the launch slot as
being prepared while it reads its model catalog (`launcher::view::prepare_unseen`). New and, on the page, the template
shortcuts and the sequence prefix treat the launcher as busy meanwhile. R-QSX65 promises that hidden preparation blocks
page input; the page's pointer input is not blocked yet, which is the known gap that rule records, not a second policy.

enforced_by: test:dispatch_tests.rs::the_chord_launches_the_marked_template_unseen,
test:dispatch_tests.rs::presses_during_a_preparation_wait_and_its_result_respects_the_moved_on_rule

### R-2CBD0: The prepared draft takes the batch all or none

Once the read answers (a failed read leaves the catalog unread, as for a launcher opened by hand), the batch is applied
to that draft through the one application path (R-P14BV), all or none, against the catalog: a model-only template picks
the one agent type that offers its model, and a model the chosen agent type does not offer is refused. A refusal shows
New with that origin's prefill and the reason.

enforced_by: test:dispatch_tests.rs::a_model_only_template_picks_its_agent_type_from_the_catalog,
test:dispatch_tests.rs::a_model_the_agent_type_does_not_offer_is_refused,
test:dispatch_tests.rs::a_refused_mark_opens_new_unchanged_with_the_refusal

### R-AFV1Z: Start unseen or show, and the launcher keeps its authority

An escalating direct sequence reveals New before submission and waits for a fresh Launch (R-2456G). If the user moved
on, the form waits behind the launch notice (R-680DB) as awaiting review. Start the red warning's lifetime only when the
form appears. The incomplete-result hint still applies only to incomplete results (R-KANNM).

Otherwise a coarse fold over launch kind, agent and command (`stacked_quick_launch_eligible`) decides whether to start
the draft through the launcher's own submit path without drawing it, or to show it with the origin's banner and the
agent choices' notice the batch left. A New opened before any templates apply goes through `launcher::entry::open_with`,
the same path as New's button, with its refusal. The launcher's check, catalog, host and admission keep their authority,
and a draft its own check refuses is shown at once with that reason.

enforced_by: test:dispatch_tests.rs::an_incomplete_mark_opens_new_with_its_choices_and_banner,
test:dispatch_tests.rs::an_escalating_sequence_waits_for_a_fresh_launch,
test:dispatch_tests.rs::a_parked_sequence_warns_when_revealed,
test:dispatch_tests.rs::a_draft_the_launcher_refuses_is_shown_with_its_reason

### R-J3WHH: Naming a quick-launched session

Beyond R-PRE6K: A launcher started unseen is marked as a quick launch never shown until it is first drawn, which is the
fact quick-launch naming reads. When the launcher's success opens the session (the user had not moved on) and that mark
still stands, the launcher hands the session to `templates::name_quick_launched`, which opens the sidebar's Rename
editor over it in naming mode (`session_list::rename::open_naming`: the name selected, an unchanged save kept without a
request, focus to the new terminal however it closes) unless the helm's `name_session_on_quick_launch` is false.

enforced_by: test:naming_tests.rs::an_unseen_quick_launch_opens_naming_and_a_typed_name_renames,
test:naming_tests.rs::naming_is_off_when_its_preference_is,
test:naming_tests.rs::a_launch_that_revealed_new_is_not_named

### R-7T8S2: The launcher owns a quick launch's outcome

enforced_by: review

### R-P2NN2: What is read at the press and what when the batch applies

Read templates and bindings from the store at the press. Wait for the catalog and read hosts when the batch applies.
Direct template launches already have a folder default for any host (R-FB2G4). Selecting an agent during application
must not load its remembered wrapper, even if the catalog arrived after the press.

Where ordinary New's defaults apply, read remembered wrappers and default folders when the batch applies. An unseen
launch using those defaults counts the session open at the press, whatever the user opens meanwhile. It waits for the
host's launch history while the folder default is pending and the templates chose neither a folder nor a managed
checkout. The launcher tests supply such a draft directly. No current shortcut uses that wait.

enforced_by: test:dispatch_tests.rs::a_quick_launch_without_a_folder_starts_at_home,
test:dispatch_tests.rs::a_quick_launch_of_a_template_with_a_folder_reads_no_history,
test:dispatch_tests.rs::a_session_opened_before_the_template_applies_does_not_move_a_quick_launch,
test:dispatch_tests.rs::a_sequence_back_to_the_pressed_sessions_host_starts_at_home

### R-680DB: A prepared launcher shown after moving on waits

enforced_by: test:dispatch_tests.rs::presses_during_a_preparation_wait_and_its_result_respects_the_moved_on_rule

### R-TAVZQ: The incomplete-template hint is not stored

Nothing stores the incomplete-template hint, and it does not change launch admission.

enforced_by: review

### R-H3AH3: A sequence resolves through its own copy of the bindings

A completed sequence resolves through its own copy of the bindings, taken when the prefix was accepted, so an unbound
reference stays unbound even if a binding has appeared since. The pill shows that same copy (`sequence.rs`), so what the
pill shows and what Enter resolves cannot disagree.

enforced_by: test:armed_tests.rs::bindings_are_copied_when_the_prefix_starts,
test:sequence_tests.rs::enter_applies_in_order_through_the_captured_bindings

### R-S2VJ4: Typed words resolve before bindings

Typed references keep the entered word apart from exact-name references. A name completed with Tab is an exact-name
reference. Every typed word is resolved before any exact name or binding, so an unknown or ambiguous word wins over a
missing completed name and over an unbound key.

enforced_by: test:sequence_tests.rs::a_word_refusal_wins_over_any_key_refusal,
test:sequence_tests.rs::an_unknown_word_wins_over_a_missing_completed_name

### R-B5FWY: Typed template matching tiers

enforced_by: test:sequence_tests.rs::words_match_exact_then_lowercase_exact_then_prefix,
test:sequence_tests.rs::the_candidate_cap_never_limits_ambiguity

### R-6TN6J: A gone name is refused

enforced_by: test:sequence_tests.rs::a_missing_captured_name_refuses_the_whole_sequence,
test:sequence_tests.rs::a_completed_name_is_exact_at_enter

### R-66PF9: Where the sequence prefix works

Beyond R-NJ651: The prefix is an action bound in the app's key context. A text field keeps the chord (on Linux through a
`NoAction` row in GPUI Kit's input context, on a Mac through Kit's own Cut binding); a focused terminal hands it on as
an app shortcut. The prefix is refused while a dialog other than the launcher holds the keyboard and, on the page, while
the launcher is busy (R-QC80N). In the busy case the same capture slot takes every key without dispatch until Enter or
Escape, even if the launcher becomes free. The pill shows why the prefix was refused. While only a New form waiting for
the user holds it back, it brings that form back and arms nothing. In the open launcher none of those states stops it,
since the sequence only edits that draft (`armed.rs`).

enforced_by: test:dispatch_tests.rs::a_busy_prefix_keeps_the_name_and_terminator_out_of_the_terminal,
test:armed_tests.rs::a_text_field_keeps_the_prefix,
test:armed_tests.rs::the_prefix_from_a_terminal_arms_a_sequence_that_takes_every_key,
test:armed_tests.rs::a_dialog_keeps_the_keyboard_from_the_prefix_and_an_armed_sequence,
test:armed_tests.rs::the_prefix_brings_back_a_waiting_new_form

### R-V68XJ: Launcher fields start a sequence only with nothing selected

Beyond R-NJ651: The launcher's text fields begin a sequence too when nothing is selected
(`TextInput::on_unselected_prefix`, which every launcher field uses). On a Mac the field catches GPUI Kit's Cut action
in the capture phase and takes it only with no selection, so a selection still cuts, and a Cut from the Edit menu with
nothing selected begins a sequence as Cmd+X would, with the exception below. On Linux, where the chord is not Cut and
Kit binds it to nothing, the field takes the chord's key-down with no selection and otherwise leaves it to the field. On
a fresh press the field dispatches the prefix's action either way, which reaches the main view as from any other
control. A held repeat with nothing selected is taken and begins nothing (R-22S0V). On a Mac that check is
`focus::key_held`, so a Cut from the Edit menu is also taken without effect when a held key was let go and nothing was
pressed or clicked since (R-7H6BW).

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::by_the_mac_rule_cut_with_nothing_selected_runs_the_handler_and_with_a_selection_cuts,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::by_the_linux_rule_only_the_chord_runs_the_handler_and_only_with_nothing_selected,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::a_block_whose_first_line_is_empty_keeps_the_prefix_from_running,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::by_the_mac_rule_a_held_cut_never_runs_the_handler,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::by_the_linux_rule_a_held_chord_runs_the_handler_once,
review

### R-RQRZR: While armed, every key-down goes to the sequence first

Beyond R-APRGK: While armed, the actions module's key capture slot hands every key-down to the sequence ahead of the
terminal, the bindings and the physical-key rows (`armed.rs`). For a refused prefix R-HMNHB governs all keys. For an
accepted prefix:

- Keys that feed the model: a printable character with nothing but Shift held, a Mac accent key's own accent included; a
  bare main-row digit, by physical key, together with the character it prints; the number and ⚡ chords; Space; Tab;
  Backspace.
- Escape and a second prefix cancel the sequence and are consumed.
- Plain Enter resolves the sequence.
- Unrelated app shortcuts, including the configured dictation key, cancel and pass through. So do character or Space
  chords with Control, the platform modifier or Linux Alt. Mac Option can type text, so Option alone with a character
  stays in the bar.
- Ignore other unexpected input, including keypad digits, modified editing keys and keys that produce no text (a dead
  key on Linux, a key mid-composition).

Held repeats during capture are taken and add nothing.

enforced_by: test:armed_tests.rs::sequence_keys_are_sorted_as_the_old_classifier_did,
test:armed_tests.rs::only_unrelated_shortcuts_pass_through,
test:armed_tests.rs::the_configured_dictation_key_passes_through,
test:armed_tests.rs::escape_cancels_and_never_reaches_the_program,
test:armed_tests.rs::modifiers_alone_and_held_repeats_change_nothing

### R-VWH4W: What else cancels an armed sequence

Beyond R-APRGK: Further cancels: a press anywhere in the window (one window-wide listener), the window going inactive, a
reset (the slot's reset callback) and, at the next key, a dialog that opened since the prefix. The terminal's input
handler drops commits that arrive without a key-down while the slot is armed.

enforced_by: test:armed_tests.rs::a_press_or_the_window_going_inactive_cancels,
test:armed_tests.rs::a_reset_disarms_the_sequence,
test:armed_tests.rs::a_composed_commit_during_quick_launch_stays_out_of_the_terminal

### R-SG8P5: Where the sequence pill sits

The component layer's sequence pill draws it with the amber tokens and halo. It is anchored to the main pane in every
connected state and centered over it, 9 pixels lower in the Mac window while a session is open, which in the usual
layout is the terminal area's center (R-CST41).

enforced_by: test:armed_tests.rs::the_prefix_with_no_session_open_centers_the_pill_on_the_main_area, review

### R-NX9XK: Where the pill's candidates come from

The candidates read the store's template names on every draw (`armed.rs`), so they follow template changes live; Tab and
the candidates have none while the templates collection is unavailable. Enter resolves against the bindings and names
R-H3AH3 and R-S4VRW describe.

enforced_by: test:armed_tests.rs::the_pill_shows_chips_the_word_and_its_candidates, review

### R-NHPWW: The pill's entrance

The pill fades in once per armed sequence through the component layer's one-shot entrance (R-20AN9,
`crates/gui/farhelm-gui/src/components/sequence_pill.rs`), at full size with no scale, and not under reduced motion.

enforced_by: test:armed_tests.rs::the_pill_fades_in_once_per_sequence, review

### R-S4VRW: What Enter does with a sequence

Beyond R-KQ634: Enter queues the unfinished word, ends the capture and resolves the model. An empty sequence opens
nothing. Outside the launcher: an unbound reference opens Templates with its binding hint; any other refusal opens New
with its sentence; resolved names go to the dispatcher with the sequence origin. In the launcher every refusal, an
unbound key's included, is shown there with its launcher wording.

enforced_by: test:armed_tests.rs::enter_ends_the_sequence,
test:armed_tests.rs::enter_with_an_unbound_key_opens_templates_with_its_hint,
test:dispatch_tests.rs::a_sequence_in_the_launcher_applies_or_refuses_there

### R-66XHN: How the row search matches

enforced_by: test:rows_tests.rs::rows_match_a_lowercased_substring_in_order_with_summaries_and_shortcuts

### R-N1B4X: Cmd+J's tag uses the dispatcher's rule

Cmd+J also draws the ⚡, number key and a tag when `stacked_quick_launch_eligible` determines that the saved fields need
New to complete them. This is the same synchronous rule as dispatch uses before it starts preparation. A later refusal
during preparation can still send an eligible template to New.

enforced_by: review

### R-NBMCM: A switcher section pick applies, never launches

A pick from the switcher's section (`dispatch::pick_from_switcher`) opens New on its prefill at once and applies the
template to it as a press in the open launcher does, so it waits for New's catalog read. It never launches, and a press
of Launch before it has applied is refused, as for any waiting batch (R-TZDNA). While a New form waits for the user, the
pick brings that form back and applies no template (R-G2CDR).

enforced_by: test:rows_tests.rs::a_switcher_pick_opens_new_with_the_template_and_never_launches,
test:rows_tests.rs::a_pick_applies_its_template_once_the_catalog_is_read,
test:rows_tests.rs::a_launch_right_after_a_pick_keeps_the_pick

### R-SETXJ: Switcher picks act once the switcher has closed

All three (section pick, Quick launch row, Cmd+J pick) act only once the switcher has closed, since the page path
refuses while a dialog holds the keyboard; they bring back a waiting New form instead of acting (R-G2CDR). The launcher
is busy while a quick launch is being prepared, a launch is pending or a host change is in flight, the condition that
also disables New. Their rows and the New session row then show that wait as their reason, a click on one does nothing,
and Enter on one leaves the switcher open with its text and shows the reason until the wait ends or the user types,
moves the highlight or picks again.

enforced_by: test:rows_tests.rs::a_switcher_pick_brings_back_a_waiting_new_form,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_new_pick_while_the_launcher_is_busy_stays_open_and_says_why,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::the_launch_rows_wait_for_a_launch_under_way,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_refused_quick_launch_leaves_the_sessions_usable,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::an_open_list_waits_while_the_launcher_is_busy,
review

### R-9356G: A page quick launch returns the sidebar to Sessions

A quick launch that starts from the page or shows New there also returns the sidebar from its Hosts panel
(`session_list::show_sessions`).

enforced_by: test:dispatch_tests.rs::a_quick_launch_from_the_page_leaves_the_hosts_panel

### R-WN9TW: Template choices are kept by name

A chosen template that is deleted or renamed stays chosen and is drawn on no row. Enter then opens New with the
missing-template refusal (R-MVFNJ for Cmd+J, R-XEKMZ for `tl:`). While the templates cannot be read, Enter picks nothing
and the choice is kept for when they return. An edit of the query chooses afresh.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::a_pick_uses_the_template_as_the_store_holds_it_now,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::a_failed_template_read_keeps_the_choice,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::a_pushed_exact_name_waits_for_an_edit,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::a_tl_choice_stays_with_its_template_when_another_changes,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::a_failed_template_read_keeps_the_tl_choice

### R-BSNBS: Cmd+J does not open over a busy launcher

The Cmd+J list does not open while a quick launch is being prepared, while a launch the launcher sent is pending, while
a New form waits for the user (refused, questioned or prepared by a template, whether or not its notice still shows),
nor during a host change in flight. When only a New form waiting for the user holds the list back, the chord brings that
form back instead (R-G2CDR). A waiting Clone, Replace with or Restart with form does not hold it, since New does not
bring that form back.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::the_chord_does_nothing_during_a_hidden_preparation,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::the_chord_brings_back_a_waiting_new_form,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::a_waiting_new_form_holds_quick_launches_until_it_is_back,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_dismissed_replace_with_form_stays_and_blocks_nothing

### R-0QTCA: Presses in the launcher apply to its draft

Beyond R-Y78T9: While the session launcher is the dialog holding the keyboard, a template shortcut press or a completed
sequence applies to the launcher's draft instead of launching, and leaves Launch to the user (`Launcher::apply_batch`).
Whether the launcher holds the keyboard is decided by `launcher::entry::open_launcher`: a weak slot the launcher sets
each time it is shown, checked against the layer stack's topmost layer that takes focus, never a downcast of the
dialog's view.

enforced_by: test:dispatch_tests.rs::presses_apply_to_the_open_launcher_in_order,
test:dispatch_tests.rs::number_keys_apply_to_the_open_launcher,
test:launcher_modes_tests.rs::a_number_key_does_nothing_while_a_dialog_is_open_over_the_launcher

### R-TZDNA: Each press is its own batch, in order

Beyond R-Y78T9: Each press or completed sequence is its own batch through the template application path, applied against
the catalog the launcher has read; afterwards the launcher puts its text fields back in step with the draft. A batch
that arrives while the launcher's catalog read is out waits in a plain ordered list and is applied when the read
answers. Until then Launch and Save as template are refused with a reason (R-4VP47). An edit the user makes meanwhile
drops every waiting batch, and the launcher says that the template was not applied. A press whose own edit dropped them
launches nothing. Model text typed before the pick is resolved before the batch waits, so it is not such an edit.

In every launcher mode, a press of Launch, Enter on a recent setup or a hook-setup answer made on a frame that did not
yet show the last applied batch launches nothing (narrower than R-5NHH8); what the launcher says after a hook-setup
answer is in R-5BEXS. Two things still happen: in Replace with and Restart with a press of Launch can show why the
launch is refused, and Enter on a choice button makes its choice (R-YPHS5) without launching.

enforced_by: test:dispatch_tests.rs::a_press_waits_for_the_open_launchers_catalog,
test:dispatch_tests.rs::launch_waits_for_a_picked_template,
test:dispatch_tests.rs::an_edit_drops_a_waiting_template_and_says_so,
test:dispatch_tests.rs::templates_picked_one_after_the_other_both_apply,
test:dispatch_tests.rs::a_click_on_the_form_before_a_template_launches_nothing,
test:dispatch_tests.rs::a_click_held_while_a_template_appears_launches_nothing,
test:dispatch_tests.rs::enter_before_the_template_shows_launches_nothing,
test:dispatch_tests.rs::enter_on_a_recent_setup_before_the_template_shows_does_nothing,
test:dispatch_tests.rs::a_hook_setup_answer_before_the_template_shows_launches_nothing,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_ignores_a_click_on_codex_after_a_template_selected_bash,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_from_hook_setup_waits_for_the_applied_template,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_ignores_a_click_on_the_settings_before_a_template

### R-QWG1W: A taken `tl:` row is one batch

Beyond R-GV6GH: A `tl:` row taken in the composer search is one such batch (`templates::dispatch::search_row_batch`),
built from the one row search (R-ZXYFC), and it keeps the launch kind unless the template sets one.

enforced_by: review

### R-B589R: Shortcuts are inert while Save as template is open

During either Restart setup save, template picks and shortcuts do nothing and the sequence prefix arms nothing.

Beyond R-Y78T9: While Save as template's panel is open: a shortcut or template row pick changes nothing; template rows
in the launcher's side column and `tl:` search render disabled with a reason and show that reason under the command
field if Enter reaches one; the sequence prefix arms nothing; and the launcher's text fields keep the prefix chord, as
every other field does. Closing the panel takes that reason away. The panel does not open while a press still waits for
the catalog read; the launcher says why. A launch in flight hides its own launcher, so a press during it lands on the
page and is taken without effect, unless the user opened a waiting form from its notice meanwhile (R-G2CDR): the press
then applies to that form's draft (R-0QTCA).

enforced_by: test:dispatch_tests.rs::template_shortcuts_change_nothing_while_save_as_template_is_open,
test:dispatch_tests.rs::save_as_template_waits_for_a_picked_template,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_template_click_leaves_the_save_panel_and_draft_untouched,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::enter_explains_unavailable_templates_until_save_is_canceled,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::closing_save_keeps_a_withdrawn_template_warning

### R-P14BV: A batch applies all or nothing through hand edits

Applying templates in the GPUI app (`apply.rs`) takes one batch at a time: one `tl:` pick, one shortcut press or one
completed sequence. It first removes the batch's assignments that match held values and folds the batch with
`apply_template` on a snapshot of the launcher's draft, so a refusal anywhere in it applies nothing. It then replays the
exact cleaned templates the fold accepted through the draft's own hand-edit methods (launch kind, agent type or the
command's declared agent, model, effort, permissions and custom words, wrapper prefix, the command and resume text,
host, the folder or the repository pick, name). It sets the session name's base or fixed kind directly, removes a
retired container choice and sets the initial prompt the fold leaves. It also sets the combined YOLO answer directly
(R-GGHZ4), since replaying an individual template's answer could lose a warning about a command that stayed.

enforced_by: test:apply_tests.rs::a_refusal_anywhere_in_the_batch_leaves_the_draft_unchanged,
test:apply_tests.rs::command_templates_combine_yolo_in_a_batch_across_picks_and_over_hand_edits,
test:apply_tests.rs::restart_with_combines_yolo_with_the_stored_command

### R-XWHTV: Assignments equal to held values are dropped before the fold

Beyond R-94924 (a template that changes a field the launcher mode holds is refused): before the fold, the UI removes the
template assignments equal to the opening's held values, which are the host in Replace with, and the kind, the
active-kind agent, the host, the folder and the raw title in Restart with
(`crates/gui/farhelm-gui/src/templates/apply.rs`). Host equality needs a usable recorded identity. Folder equality
ignores trailing slashes without expanding or resolving paths. An equal name and name kind are removed together. The
held assignments that remain refuse, in template order.

Exceptions: removing the initial prompt or a command's resume command stays refused, and search results and recents keep
their checks by presence.

Why: reconciling an equal agent can change historical unset permissions or clear model and effort, so an equal agent
must never reach reconciliation.

enforced_by: test:apply_tests.rs::replace_with_drops_an_equal_host_and_refuses_another,
test:apply_tests.rs::restart_with_applies_equal_held_values_as_nothing,
test:apply_tests.rs::restart_with_refuses_a_change_to_a_held_field,
test:apply_tests.rs::restart_with_refuses_clearing_a_commands_resume, review

### R-01R5P: Template edits are hand edits

Replaying a batch through the hand-edit methods preserves the usual effects on recent setups and checkout previews.
Applying a template also clears the filter kept after clicking a recent setup (R-CHJ9S), even when the template changes
only the name or prompt. Editing those fields by hand keeps the filter. Direct launches skip remembered choices during
composition only. Acceptance still updates memory as usual (R-SAH4H).

enforced_by: test:apply_tests.rs::a_templates_host_reseeds_only_an_untouched_folder,
test:apply_tests.rs::a_templates_agent_loads_its_remembered_wrapper_prefix

### R-04NHW: A dormant prompt stays in the draft

enforced_by: test:apply_tests.rs::an_unrelated_template_leaves_a_dormant_prompt_and_an_empty_one_clears_it

### R-4XYRN: The escalation banner is judged once per batch

Judge the escalation banner once per batch (R-2456G, R-5RZZ4). In a visible launcher compare the Agent-tab draft right
after the batch's last agent switch or explicit default-permission reset (`permissions: Some(None)`) with the Agent-tab
choices from before the batch, also when the batch started on the Command tab. Suppress the warning only when that
template or a later one explicitly named a permission mode (`permissions: Some(Some(_))`). Later edits that switch to
the Command tab keep the earlier Agent-tab snapshot.

Outside the launcher only a sequence ending on an agent compares permissions under R-5RZZ4. Undo always restores the
whole pre-batch draft, even when the safer mode came from a template in the sequence.

enforced_by: test:apply_tests.rs::escalation_is_judged_once_for_the_batch,
test:apply_tests.rs::direct_sequence_compares_every_earlier_agent,
test:apply_tests.rs::direct_sequence_ending_on_command_keeps_its_own_answer,
test:apply_tests.rs::a_template_switch_compares_the_agent_draft_kept_on_command,
test:apply_tests.rs::an_earlier_reset_does_not_hide_a_later_escalation,
test:apply_tests.rs::the_last_reset_compares_with_the_start_of_the_batch,
test:apply_tests.rs::a_harmless_reset_is_not_an_agent_switch, test:apply_tests.rs::a_reset_warns_even_in_restart_with,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::a_template_reset_warns_and_undo_restores_the_original_tab,
test:apply_tests.rs::a_permission_chosen_after_the_last_switch_raises_no_banner,
test:apply_tests.rs::templates_that_return_to_the_first_agent_still_raise_the_banner

### R-N3XR3: The notice explains only the net change

Intermediate edits during replay (R-P14BV) report nothing. Folder-only, name-only, prompt-only, wrapper-only and
Command-tab templates leave the notice alone. A batch that edits one of the fields above replaces or clears it, also
when the batch ends on the Command tab, where the notice waits with the Agent draft. The exception is a direct sequence.
Report automatic losses of earlier templates' choices once on the visible form even on Command, or in one window notice
at application if starting unseen (R-KP0KP). Exclude restored choices, intentional clears, explicit replacements and
permissions nobody had chosen. A real net loss of model, effort or permission is explained for the final agent, without
calling a shell an agent (R-6PA0Z).

enforced_by: test:apply_tests.rs::a_template_naming_approve_never_reports_the_intermediate_yolo,
test:apply_tests.rs::direct_sequence_reports_only_surviving_losses,
test:dispatch_tests.rs::an_unseen_sequence_reports_the_lost_model,
test:dispatch_tests.rs::a_sequence_ending_on_command_shows_lost_choices,
test:apply_tests.rs::a_later_switch_can_keep_a_templates_permission_choice,
test:apply_tests.rs::an_unavailable_mode_is_reported_without_an_escalation,
test:apply_tests.rs::a_switch_reports_a_lost_permission_even_if_the_new_agent_offers_it,
test:apply_tests.rs::a_switch_silently_drops_a_previous_fallback,
test:apply_tests.rs::a_typed_model_lost_on_a_switch_is_not_reported_as_unsupported,
test:apply_tests.rs::custom_agent_template_replays_the_saved_registration_and_effort,
test:apply_tests.rs::a_round_trip_reports_lost_choices_for_the_final_agent,
test:apply_tests.rs::a_round_trip_explains_the_loss_of_an_explicit_permission,
test:apply_tests.rs::a_round_trip_silently_drops_a_passive_permission,
test:apply_tests.rs::a_templates_model_does_not_hide_the_effort_its_agent_cleared,
test:apply_tests.rs::an_effort_lost_on_a_model_change_is_explained_for_the_final_model,
test:apply_tests.rs::unrelated_templates_leave_an_existing_notice_alone,
test:apply_tests.rs::a_later_edit_after_the_switch_keeps_the_switchs_banner,
test:apply_tests.rs::templates_that_return_to_the_first_agent_still_raise_the_banner

### R-6BFEX: A GitHub destination is parsed first

The template editor and Save as template refuse such text at Save, in the words application uses. The check is the app's
own, outside both the shared value check, which judges folders, and the store's shape check, so a stored template
holding such text still loads and can be deleted with undo.

enforced_by: test:apply_tests.rs::a_repository_destination_chooses_that_repository,
test:apply_tests.rs::a_destination_that_is_not_a_repository_is_refused,
test:fields_tests.rs::a_repository_that_does_not_parse_refuses_saving,
test:editor_tests.rs::a_refused_repository_shows_its_hidden_characters,
test:leave_tests.rs::a_stored_template_with_a_bad_repository_is_deleted_with_undo, review

### R-7G3WV: How the snapshot reads the destination

The snapshot reads a managed checkout's chosen repository as the destination and a repository query nobody chose as no
destination, and while a checkout is chosen it never reads the folder set aside for it.

enforced_by: test:apply_tests.rs::the_snapshot_reads_a_chosen_repository_as_the_destination

### R-Q2YRG: Only `tl:` offers templates

Refines R-5D77E.

enforced_by: review

### R-PQZPJ: One snapshot reader

The launcher's "Save as template" panel shares the snapshot reader used for template application (`snapshot` in
`apply.rs`), including raw relayed text, destination and name. When opened, `Candidate::from_draft` also records whether
an offered host and folder destination belong to different installations (R-EJQPF); while open, `SavePanel` never
re-reads live hosts or draft state, staying anchored to what it captured.

enforced_by: test:save_tests.rs::a_moved_folder_saves_only_apart_from_its_host,
test:save_tests.rs::an_open_panel_keeps_the_installation_and_folder_it_offered,
test:save_tests.rs::reopening_after_a_host_or_folder_pick_allows_both_fields, review

### R-GESSP: What Save as template offers checked

Beyond R-VB8K5: A pure mapping offers only the active tab's values and marks explicit choices separately from remembered
defaults and Clone's inherited placement. The marks are the launcher draft's own, set by its hand-edit methods (which
applying a template goes through too) and, for the permission and the wrapper prefix, by restoring a stored launch as
R-VB8K5 says: the folder's and the name's touched marks (typing a folder and picking one both touch it), whether the
host was picked by hand, whether the new environment was, and whether the permission and the wrapper prefix were chosen
rather than remembered. On an agent switch in `LaunchDraft::reconcile`, the permission mark stays set when the kept
permission is non-default or a safe default shared by the new agent, clears when the switch changes the displayed level,
and never survives a built-in YOLO default (R-VB8K5).

enforced_by: test:save_tests.rs::hand_edits_check_permissions_wrapper_host_folder_and_name,
test:save_tests.rs::an_agent_switch_keeps_the_check_only_with_the_permission,
test:save_tests.rs::a_shared_safe_default_keeps_only_a_chosen_or_restored_check,
test:save_tests.rs::clone_checks_its_launch_choices_and_offers_its_placement_unchecked,
test:save_tests.rs::a_launch_that_recorded_no_permission_checks_none,
test:save_tests.rs::a_remembered_wrapper_prefix_is_offered_unchecked_until_edited,
test:save_tests.rs::a_new_environment_is_checked_once_it_is_the_users_choice

### R-DRAAD: The launcher holds still around a template save

enforced_by: test:save_tests.rs::cancel_and_close_are_drawn_busy_during_the_save,
test:save_tests.rs::launch_sends_nothing_while_the_save_is_out_and_keeps_its_focus

### R-6E2MM: The template editor shares the launcher's placement choice

enforced_by: test:editor_tests.rs::entering_an_environment_chooses_its_first_recipe_and_place

### R-1V9GY: The editor draft holds the wire fields

Beyond R-TPMHP: A Templates editor draft holds the wire fields directly, so absence means no visible field, while
explicit null resets and false approval assertions survive editing. Add/remove actions change presence; defaults are
values inside the controls.

enforced_by: test:fields_tests.rs::presence_decides_and_adding_chooses_nothing_else

### R-72V1B: Editor choices use the shared capability answers

Beyond R-2AMC4: Per-harness choices in the editor use the shared capability answers and the release catalog, not another
agent table. The model box takes free text, which the shared value check judges, and suggestions use the existing
catalog filter. A model field, one set to Default included, is incompatible with a chosen agent type that offers no
model choice, like any other such choice; in an Agent template with no agent type chosen it fits (R-5EZHH). Incompatible
choices stay visible and refuse save until corrected or removed. Fields need not form a complete launch, because another
stacked template can supply what they omit.

enforced_by: test:fields_tests.rs::incompatible_fields_refuse_saving_but_unknown_model_ids_fit,
test:fields_tests.rs::model_ownership_needs_a_catalog_and_an_agent,
test:editor_tests.rs::model_and_folder_refusals_keep_hidden_text_out_of_the_message,
test:fields_tests.rs::explicit_permissions_stay_saveable_and_partial_templates_offer_all,
test:fields_tests.rs::a_command_template_refuses_an_agent_no_command_may_declare,
test:editor_tests.rs::a_model_for_an_agent_without_a_model_choice_refuses_saving,
test:editor_tests.rs::a_direct_agent_switched_to_command_refuses_saving_until_replaced

### R-GFBK1: A Command template offers only declarable types

For the built-in types, the list asks `LaunchHarness::declarable_by_command`. A stored template that already declares
another type keeps it as the "not supported" entry, so the editor shows what the template holds (R-72V1B).

Why: applying a command template that declares such a type is refused, so the editor must not offer to write one.

enforced_by: test:editor_tests.rs::a_command_templates_agent_type_offers_only_declarable_types, review

### R-1AB5B: One departure question

Refines R-W310D. When the departure is cancelled (Keep editing or Escape), focus returns to the control that held focus
before the question opened if it is inside the editor (for example, Model or Command after Escape or a macOS click), and
falls back to the Name field only when an outside-editor control (such as another template row or Close on Linux) held
focus.

enforced_by: test:leave_tests.rs::every_departure_from_an_unsaved_draft_asks_first,
test:leave_tests.rs::keep_editing_returns_focus_inside_the_editor_where_it_was

### R-QXHSW: Save and duplicate

enforced_by: test:editor_tests.rs::save_writes_the_whole_template_once_and_keeps_focus,
test:editor_tests.rs::duplicate_opens_an_unsaved_copy_of_the_saved_template

### R-5ETNV: Duplicate's name fits the name cap

Beyond R-F39RC (`<name>-copy`, then `-copy-2` and so on, with whitespace, `/` and `\` replaced by `-`) and R-MDN9D (a
template name is at most 128 bytes): the suggestion keeps the byte cap and the collision search (how: `duplicate_name`
in `crates/gui/farhelm-gui/src/templates/fields.rs`).

enforced_by: test:fields_tests.rs::duplicate_names_are_free_unspaced_and_fit_the_limit

### R-MFVYP: Editor writes are serialized

enforced_by: test:editor_tests.rs::an_edit_while_saving_changes_nothing
