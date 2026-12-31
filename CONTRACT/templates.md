+++
kind = "area"
scope = "Launch templates: helm-wide catalog with no built-ins, application order and stacking, base vs fixed names, Save as template, Templates editor, delete with undo, refused characters, last-write-wins with agents"
+++

# Launch templates

A launch template is a named, partial set of launcher edits. This part covers templates, how to apply them, Save as
template, the Templates dialog, save rules and concurrent GUI, CLI and agent writes. Launching from templates by
keyboard (quick launch, number keys, sequences, the Cmd+J list) is the templates-quick-launch part, and the agent's
template commands are in the agent CLI parts.

## Summary

**What a template is**

- R-VBXRE: Applying a template has the effects of the corresponding hand edits except that YOLO answers combine under
  R-GGHZ4, direct launches ignore remembered choices (R-CM2KA) and supplied text counts as loaded (R-YQCPT, R-C4JRZ). It
  sets only its own fields, the result stays editable subject to the loaded-value protections, and templates can be
  applied in sequence.
- R-BHA7C: A session records the launch that resulted, never which templates produced it, so editing or deleting a
  template cannot affect any session.
- R-CYBYP: Launch templates belong to the helm in one catalog for every managed host; a command a template carries must
  still exist on the host that runs it.
- R-95D6P: Farhelm ships no built-in templates.
- R-GGHZ4: Fields a template omits keep the draft so far, starting from intrinsic defaults where R-JAC03 specifies them.
  Templates stack and the later one wins on overlap, with one exception. A template's "not YOLO" never replaces the
  answer for a command line it leaves in place, and a command line added without an answer drops an earlier "not YOLO".
- R-WVAEC: A field the launch requires that no applied template set must still be filled in by hand; that friction is
  accepted.

**Applying a template**

- R-5D77E: `tl:name` in launcher search offers templates by name; accepting one applies it.
- R-DSP39: Applying a template sets the launch kind first, the agent type second, then every other field. Each edit has
  the effects of a hand edit except for YOLO answers (R-GGHZ4), loaded text (R-YQCPT, R-C4JRZ) and the exclusion of
  remembered choices during direct launches (R-CM2KA).
- R-RP52A: A template may set any launcher field (list in detail).
- R-YT3JS: A template session name is a base name by default: in a managed checkout it is numbered -2..-50 when taken;
  fixed names never number (detail).
- R-ATHWC: A template's wrapper-prefix field is absent (keep current), present with words (replace) or present empty
  (clear).
- R-CM2KA: Apply the same ordered edits to the intrinsic defaults for a direct launch (R-JAC03), without loading
  remembered values when the agent changes. In an open launcher edit its visible draft.
- R-94924: A template with an inapplicable field, or one changing a field the launcher mode holds, is refused naming the
  field and applies nothing.
- R-4VP47: A template picked in the launcher before the model list is read waits for it; while it waits, Launch and Save
  as template are refused with a reason. An edit the user makes meanwhile drops every waiting template and says so, and
  a press that makes such an edit launches nothing.
- R-N5PTQ: A template names an ordinary host by recorded install identity; a retargeted registry row makes the host
  field inapplicable, and a folder the same template sets in the launcher stays bound to that installation (R-EJQPF).
- R-THHNS: The template editor lists every ordinary host. It explains why a host without a usable install identity
  cannot be chosen. A saved host with an identity mismatch keeps its name and reason. If its identity is absent from the
  list, the editor identifies it as a saved host that is unavailable.
- R-82KPV: An environment target in a template uses a separate immutable recipe name and place and never reinterprets a
  host identity string.
- R-SAH4H: A launch after applying templates equals the same hand-edited launch for remembered defaults and recent
  setups. Choices count as explicit selection. A template invalidates a pending checkout preview on the same changes as
  a hand edit, including a change in title auto-numbering policy (R-ZN25R).
- R-DAS1X: In a managed checkout a template-supplied base name shows resolved with a "From template · numbered if taken"
  pill; typing a name disables numbering.

**Save as template**

- R-MRGZF: New, Clone and Restart with offer "Save as template" (inline name and checklist); Replace with, and a launch
  on a host that a disposable environment owns, do not.
- R-VB8K5: Save as template pre-checks each field by a fixed rule; remembered defaults start unchecked (list in detail).
- R-XHRZ4: Save as template's name row offers base or fixed (typed names default to base); a base is saved as its
  original text, never the numbered name.
- R-0ZDVS: A saved template contains exactly the checked fields plus always the active launch kind; a new environment is
  stored as its recipe and place, never a host; a host without usable install identity is omitted.
- R-THAAP: Save as template refuses a taken name without overwriting. It warns and refuses when both Host and
  Destination are checked and their installations differed when the panel opened (R-EJQPF). Enter in the name field
  saves without launching. Refusals and saving status stay pinned in the launcher's notices region below the footer.
  Success opens the template in the editor.

**The Templates dialog**

- R-7TM3J: Templates are managed in the Templates dialog beside New: a list of names and summaries beside the selected
  template's editor.
- R-TPMHP: The template editor shows only the fields the template sets, with labeled controls and explicit add and
  remove actions.
- R-2FT2A: The editor's session-name row offers "base name | fixed name" with help; adding starts on base; undo and
  duplicate retain the kind.
- R-867CZ: The editor's "switches launcher to" is agent, command or don't switch; don't switch offers only host,
  destination and session name.
- R-2AMC4: In the editor, choices follow the agent type when set. Other fields need no agent type. The model takes any
  ID without whitespace, except a current catalog model only other agents offer (custom agents follow R-HBESS).
- R-FFS9P: The editor's initial prompt is a growing multiline box when supported or unset. Invisible formatting in
  editor text fields other than a custom agent's effort renders escaped, read-only in a value the user has not edited
  and editable in one they have, while keeping its raw value across saves unless a save check trims or refuses it
  (exceptions in detail).
- R-BKGDB: Incompatible template fields stay visible and prevent saving until corrected or removed.
- R-1RSBF: Click Save or press Enter in an editable one-line field to save a template. Save is greyed and inert with no
  unsaved changes. Saving leaves focus where it was when the save began.
- R-ZMCGP: A save the helm refuses is reported and the editor keeps the draft, never treating it as saved and never
  retrying it.
- R-W310D: Leaving the editor asks Keep editing, Discard or Save only when Save would store edits; focus starts on Save,
  and Keep editing or Escape returns focus to where it was inside the editor, or to Name when focus was outside the
  editor (exceptions in detail).
- R-KRDZQ: The Templates dialog's shared header supplies Close, and the whole editor, including its action footer,
  scrolls within the dialog. Refusals, the editor's status and a failed template read stay pinned below it.
- R-F39RC: Duplicate opens an unsaved copy named `<name>-copy`, then `<name>-copy-2` and so on, with whitespace, `/` and
  `\` replaced by `-`.
- R-F116A: Template Delete is immediate with about ten seconds of in-dialog undo (not Delete permanently); undo refuses
  if the name was taken; closing ends the undo.
- R-NNAQK: A stored template that fails the store's shape check shows "Delete permanently". Before removing it, name the
  template, explain that there is no Undo and start on Cancel. Only confirmation deletes it. The label the user saw
  decides whether Undo is offered. Delete removes the named template at whatever revision is currently stored.

**What a template save accepts**

- R-V8RAK: Saving a template in the app or by an agent trims its model ID and refuses settings its agent type does not
  offer, a current catalog model only other agents offer (cases in detail), a blank model ID or one with whitespace, and
  any folder other than an absolute path, `~` or a path under `~/`. Templates already stored with such values stay
  usable for export, import, repair and Delete with Undo.
- R-MHSFN: Template session names, launch commands and resume commands cannot contain control or invisible formatting
  characters (variation selectors are allowed; detail); saving one is refused from GUI, CLI or agent.
- R-GAE06: A template saved before the character rule still launches, but saving any change to it is refused until those
  fields are fixed. If the stored shape prevents Undo, permanent deletion asks first (R-NNAQK).
- R-1EEKC: Every template save checks that placeholders in launch and resume commands stand alone unquoted;
  setup-dependent rules are checked at launch.
- R-G1759: Template names are unique; creating or renaming refuses any whitespace (Unicode included), `/` and `\`;
  existing names holding them stay usable.
- R-5YPHQ: An older template's workspace-trust field stays readable but is ignored when applied and omitted on every
  save.
- R-HBESS: A template choosing the custom agent type or naming a registration checks its model against the custom agent
  grammar on save.

**Concurrent template writes**

- R-RDBA3: Template edits are last-write-wins with no optimistic-concurrency check, except an agent's own template
  write, refused if the template changed while its card waited.
- R-TSDZ2: GUI saves of template fields and whole number-key maps are last-write-wins against agent and CLI edits, and a
  template save, rename or Undo also against the helm disabling a container host's templates meanwhile (R-43XN2). Undo
  of a delete restores the loaded copy. A rename atomically moves the template and its shortcuts and refuses to
  overwrite another template.

## Rules

### R-VBXRE: A template is hand edits

A launch template is a named, partial set of launcher edits. Applying one is the same as making its edits by hand in the
launcher, with three exceptions. Its YOLO answer combines with the current one as R-GGHZ4 says. A direct template launch
ignores remembered choices throughout application (R-CM2KA). Text the template supplies counts as newly loaded, so it
keeps literal codes as text and can be read-only until cleared (R-YQCPT, R-C4JRZ).

enforced_by:
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::templates_stack_with_the_later_winning_where_they_overlap,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::command_templates_combine_yolo_in_a_batch_across_picks_and_over_hand_edits,
review

### R-BHA7C: Sessions do not remember templates

enforced_by: review

### R-CYBYP: One catalog on the helm

The template does not install the command it carries.

enforced_by: review

### R-95D6P: No built-in templates

enforced_by: review

### R-GGHZ4: Templates stack

Applying `my-codex` and then `myproject-webbuilder` applies both, the later one winning where they overlap.

The YOLO answer covers both command lines of a launch (R-TFMRJ), so "later wins" would let an answer about one speak for
the other. A template that gives a nonblank start or resume command without an answer drops an earlier "not YOLO" and
leaves the question open. An earlier YOLO stays. Clearing only the resume command leaves the answer alone.

A template's "not YOLO" counts only when no earlier start or resume command stays in place. Otherwise the earlier
answer, or the lack of one, stands. That includes a template that sets only the answer. A template's YOLO always counts.
An answer given by hand or by a command-line flag (R-RWJSJ) still replaces the current one.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::templates_stack_with_the_later_winning_where_they_overlap,
test:crates/farhelm-proto/src/launcher.rs::templates_stack_and_null_resets_a_choice,
test:crates/farhelm-proto/src/launcher.rs::template_yolo_answers_cover_both_command_lines,
test:crates/farhelm-proto/src/launcher.rs::template_custom_declaration_only_drops_an_answer_with_a_new_line,
test:crates/farhelm-helm/src/agent_launch.rs::stacked_command_templates_need_an_answer_for_every_command_line,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::command_templates_combine_yolo_in_a_batch_across_picks_and_over_hand_edits,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::restart_with_combines_yolo_with_the_stored_command

### R-WVAEC: Required fields no template set

A template pins only what it contains.

enforced_by: review

### R-5D77E: Finding templates in the launcher's search

enforced_by: test:crates/gui/farhelm-gui/src/templates/rows_tests.rs::a_leading_tl_label_makes_a_template_query, review

### R-DSP39: Application order and effects

A template can switch the launch kind, and choosing an agent type clears choices incompatible with it exactly as picking
that agent type by hand does. Its agent-launch fields and command-launch fields apply to the launch kind that is active
once the template's own launch kind, if any, has been applied. A supplied prompt or wrapper prefix is a newly loaded
value even when it matches the draft.

enforced_by: test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::the_launch_kind_applies_before_the_agent_type,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::identical_template_text_locks_only_the_values_the_template_replaces,
test:crates/farhelm-proto/src/launcher.rs::a_template_applies_kind_then_agent_type_then_the_rest,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::command_templates_combine_yolo_in_a_batch_across_picks_and_over_hand_edits

### R-RP52A: The fields a template may set

Launch kind, agent type, model, effort, permissions (including Custom and its words together), wrapper prefix, initial
prompt, command, YOLO assertion, resume command, host, destination (a folder or a managed checkout), and session name.

enforced_by: review

### R-YT3JS: Base and fixed session names

A template's session name is a base name by default, including names in existing templates. For a managed checkout a
base name is used as-is when free, otherwise numbered `-2` through `-50` until a free folder is found; the session title
and checkout folder use the same number. A fixed name keeps its exact spelling and reports a clash instead of numbering.
Ordinary folder destinations use a base name as-is, without numbering. When several applied templates set a name, the
last one decides both its text and its kind (base or fixed).

enforced_by: test:crates/farhelm-proto/src/launcher.rs::template_name_policy_defaults_and_stacks_with_the_name,
test:crates/farhelm-helm/src/agent_requests.rs::template_base_checkout_names_are_previewed_before_approval_and_replayed,
review

### R-ATHWC: The wrapper prefix's three states

Absent leaves the current prefix unchanged, including a remembered one already in the open launcher. A direct template
launch starts without one and never imports a remembered prefix (R-CM2KA). Words replace the prefix. An explicit null
clears it.

enforced_by: test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_wrapper_prefix_field_has_three_states,
test:crates/farhelm-proto/src/launcher.rs::wrapper_template_distinguishes_unset_prefix_and_explicit_none

### R-CM2KA: What the first template edits

In a direct launch, selecting an agent can clear incompatible choices (R-DSP39) but cannot bring back a remembered
permission mode or wrapper. A prefix supplied by one template therefore survives a later agent switch unless another
template replaces or clears it. Once the form is open, further edits follow the ordinary launcher rules (R-KQFHG).

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::an_agent_switch_in_a_sequence_keeps_the_explicit_wrapper,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::every_direct_shortcut_ignores_previous_launch_choices,
review

### R-94924: Refused templates apply nothing

A field that does not apply to what the launcher holds when the template is applied is, for example, a model while the
launch kind is command, or a model the chosen agent type does not offer. The refusal names the field. The same refusal
applies to a template that changes a field the current launcher mode holds, such as Replace with's host or folder, or a
field held by Restart with (R-JCMPE).

enforced_by: test:crates/farhelm-proto/src/launcher.rs::a_field_that_does_not_apply_refuses_the_template_naming_it,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_refusal_anywhere_in_the_batch_leaves_the_draft_unchanged,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::restart_with_refuses_a_change_to_a_held_field

### R-4VP47: Templates picked before the model list is read

This covers every way of picking one in the open launcher: search, the side list, a shortcut, a sequence and the quick
switcher. Waiting templates are applied in the order they were picked. The wait ends when the list arrives or its read
fails, also for a template that is then refused (R-94924).

An edit made before the pick, typed model text included, does not drop it. Neither does choosing again what is already
chosen, unless that makes a prefilled value the user's own choice, as picking the host already shown does. The guarded
answer to the YOLO question (R-F8ZQN) counts as a press that makes an edit: when it drops a template, it launches
nothing. The line saying that a template was dropped stays through further edits, until the next Launch press or
template. A Launch press made before that line has been shown does nothing (R-G9KB0). Why: the user's latest choice
wins, and nothing the user chose goes away without a word.

enforced_by: test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::launch_waits_for_a_picked_template,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::guarded_cancels_a_waiting_template_without_waking,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_waits_for_a_picked_template,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::picking_a_template_shows_the_wait_at_once,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_waiting_template_that_is_refused_frees_launch,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_model_typed_before_a_waiting_pick_keeps_the_template,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_second_pick_that_settles_the_model_keeps_the_first,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::enter_on_the_choice_already_made_keeps_a_waiting_template,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::taking_the_typed_name_again_keeps_a_waiting_template,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_folder_filled_in_during_the_wait_keeps_a_waiting_template,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::launch_without_says_that_a_template_still_waits,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::save_as_template_waits_for_a_picked_template,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::an_edit_drops_a_waiting_template_and_says_so,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::typing_a_model_drops_a_waiting_template,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::enter_on_a_choice_that_drops_a_template_launches_nothing,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::enter_on_a_recent_setup_that_drops_a_template_launches_nothing,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::the_guarded_answer_drops_a_waiting_template_and_sends_nothing,
test:crates/gui/farhelm-gui/src/templates/rows_tests.rs::a_launch_right_after_a_pick_keeps_the_pick

### R-N5PTQ: Templates name hosts by install identity

Exactly like the launcher's host default, so a retargeted registry row makes the host field inapplicable rather than
silently aiming at the successor. A folder from a template that names no host is bound to nothing. An environment target
does not use the host field (R-82KPV). A confirmed configuration import binds templates that named the exporting
machine's own host to this machine's (R-YQD2C); templates naming an imported SSH host keep its identity.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_host_is_matched_only_by_a_usable_install_identity,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_templates_folder_is_bound_to_the_host_it_names

### R-THHNS: Unavailable hosts in the template editor

The Host list excludes session-owned hosts (R-WZERZ). If a saved host is in the identity-mismatch state, the editor
shows its name and the reason it cannot be chosen again. A template still matches only a usable install identity
(R-N5PTQ). If no listed host has the saved identity, the editor identifies it as a saved host that is unavailable.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::hosts_without_a_usable_identity_explain_why_and_ignore_clicks,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::an_unidentified_host_cannot_claim_a_recorded_identity,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_saved_mismatch_shows_the_isolated_host_name_and_reason,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::an_unknown_host_identity_is_kept_as_retained

### R-82KPV: Environment targets in templates

enforced_by: test:crates/farhelm-proto/src/launcher.rs::environment_templates_keep_place_and_reject_missing_place,
review

### R-SAH4H: Templates leave the same trace as hand edits

Managed-checkout previews additionally apply a template base name's numbering policy. A template that changes host,
installation, destination, title, title auto-numbering policy or agent invalidates a pending checkout preview as the
equivalent hand edit does (R-ZN25R).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::checkout_previews_do_not_survive_a_destination_round_trip,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_matching_template_base_rechecks_a_taken_exact_name,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_base_restored_before_redraw_gets_its_own_preview,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_base_restored_after_a_folder_detour_gets_its_own_preview,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_fixed_name_mid_batch_starts_a_fresh_preview_for_the_same_base,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_base_matching_an_exhausted_candidate_gets_a_new_preview,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_taken_exact_name_reply_before_redraw_cannot_advance_a_new_base,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::an_exact_name_restarts_numbering_when_the_base_returns, review

### R-DAS1X: The template name pill in a managed checkout

The Name field shows the resolved, possibly numbered, name. An advanced (numbered) name also shows "(<base> is taken)".
Typing in Name or accepting `name:` makes it the user's exact name and removes the pill.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/checkout_name_tests.rs::only_a_template_base_in_a_checkout_has_the_pill,
test:crates/gui/farhelm-gui/src/templates/checkout_name_tests.rs::the_name_row_shows_the_pill_until_the_user_types,
test:crates/gui/farhelm-gui/src/templates/checkout_name_tests.rs::a_taken_base_says_so_under_the_field

### R-MRGZF: Where Save as template is offered

The checklist captures the current tab's choices, host or new environment, destination and session name. A host that a
disposable environment owns is not a place a later launch can go.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::the_footer_offers_save_as_template_before_the_main_action,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::replace_with_offers_no_save_as_template,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::an_environments_host_offers_no_save_as_template,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_new_environments_launch_saves_its_recipe_and_place

### R-VB8K5: Save as template's checklist defaults

Agent type, model and effort are checked whenever set, including Clone's launch choices. A nonempty initial prompt is
checked too, shown by its escaped first line with an ellipsis when more lines follow. Command, YOLO and opted-in resume
are checked when set. Permissions and a wrapper prefix are checked only after an explicit choice: the user changed or
cleared them, or took them with a template, a recent setup, or an agent session opened through Clone or Restart with (a
launch that recorded no permission its agent offers chooses none: a command launch, a session from before launch kinds,
or an older agent session); host only after a hand pick (a template's host counts); a new environment's recipe and place
only after the user picked the environment, its recipe or its container host, or took a recent setup or a template that
sets them; a folder only after typing or picking it; session name after typing it or applying a template that sets it. A
GitHub repository is always checked. Remembered defaults, Clone's inherited host, environment and folder, and the
environment that New takes from an open environment session are offered unchecked. A new environment's folder is always
its home, so it is not offered.

Switching to another agent keeps Permissions checked when a chosen non-default permission survives the switch or when an
explicitly chosen or restored safe default (such as Guarded) matches the new agent's default and stays selected; passive
defaults stay unchecked, a switch that changes the displayed level clears the check, and an agent's built-in YOLO
default never carries across agents.

Why: a passive remembered value must not become a template edit.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::new_checks_its_choices_and_offers_passive_values_unchecked,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::hand_edits_check_permissions_wrapper_host_folder_and_name,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_remembered_wrapper_prefix_is_offered_unchecked_until_edited,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::clone_checks_its_launch_choices_and_offers_its_placement_unchecked,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_launch_that_recorded_no_permission_checks_none,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::an_agent_switch_keeps_the_check_only_with_the_permission,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_shared_safe_default_keeps_only_a_chosen_or_restored_check,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::the_initial_prompt_is_checked_by_its_first_line_where_it_can_be_sent,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_chosen_repository_is_offered_checked_and_the_folder_is_not,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_new_environment_is_checked_once_it_is_the_users_choice,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::leaving_an_environment_keeps_what_was_said_about_the_host,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::picking_the_filled_in_environment_again_makes_it_the_users_choice

### R-XHRZ4: Saving a name's kind

A template-supplied name keeps its kind. Base, being the default, is absent from the saved definition and from the
reply.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_template_name_keeps_its_kind_and_an_unidentified_host_is_omitted,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::save_as_template_keeps_the_unnumbered_base_after_the_name_moved_on,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_clones_default_name_is_offered_without_its_number,
test:crates/farhelm-helm/src/templates.rs::template_name_base_is_absent_in_reply_and_storage

### R-0ZDVS: What Save as template stores

The omitted host comes with an explanation, and so does an environment omitted because no recipe is chosen. A folder
bound to a different installation than the host row named when the panel opened cannot be saved together with Host
(R-EJQPF, R-THAAP).

enforced_by:
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::unchecking_a_field_and_choosing_fixed_change_what_is_saved,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_moved_folder_saves_only_apart_from_its_host,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_template_name_keeps_its_kind_and_an_unidentified_host_is_omitted,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_new_environment_is_saved_as_its_recipe_and_place_and_applies_again,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::an_environment_without_a_recipe_is_left_out_with_its_own_reason,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::the_panel_says_why_a_place_is_left_out

### R-THAAP: Saving from the launcher

Escape returns to the launcher. Successful saving closes the launcher and opens the new template in the Templates
editor; errors preserve the launcher draft. Refusals and the saving status appear in the launcher's pinned notices
region below the footer so they stay visible without scrolling away from the form (R-169ME, R-E3V4R). When it opens on a
draft whose folder is bound to a previous installation of that host row (R-EJQPF), Save as template warns, and refuses
to save while both Host and Destination are checked. Unchecking either ends that at once. Choosing the host or folder
again ends it once the panel is reopened, since an open panel keeps the host identity and folder it captured.

enforced_by: test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_spaced_or_taken_name_is_refused_without_a_write,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_moved_folder_saves_only_apart_from_its_host,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::an_open_panel_keeps_the_installation_and_folder_it_offered,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::reopening_after_a_host_or_folder_pick_allows_both_fields,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::picking_the_host_again_allows_saving_a_pending_default,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::enter_saves_the_checked_fields_and_opens_the_new_template,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_refused_save_is_reported_and_keeps_the_launcher,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::escape_closes_the_panel_and_keeps_the_launcher,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::save_feedback_stays_in_view,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::save_feedback_reveals_once_over_scrolled_launch_messages

### R-7TM3J: The Templates dialog

Templates are created, edited, duplicated and deleted there. The list is a bounded column beside the editor, side by
side at every window size the desktop app allows.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_button_opens_the_list_of_names_and_summaries,
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_dialog_fits_the_narrowest_window

### R-TPMHP: The editor shows what the template sets

enforced_by:
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::add_field_offers_unset_fields_and_escape_closes_only_its_menu,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::presence_decides_and_adding_chooses_nothing_else

### R-2FT2A: The editor's name kind

The help explains numbering and conflicts. Removing the name field removes its kind. Duplicate and delete undo retain
the kind, and saving a base name leaves no unsaved changes.

enforced_by: test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::a_session_name_owns_its_kind,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::saving_a_base_name_leaves_no_unsaved_changes, review

### R-867CZ: What a template switches the launcher to

Agent and command store their matching launch kind, so applying the template switches tabs. Existing kindless templates
keep applying as stored; opening one infers its switch in the draft only, marked unsaved against its original baseline,
and saving stores that switch.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_kindless_template_opens_with_its_inferred_switch_unsaved,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::the_switch_and_agent_decide_what_is_offered

### R-2AMC4: Editor choices and the agent type

Choices are model, effort, permissions and similar. IDs the catalog does not know, and older ones it no longer lists as
current (R-XB084), are allowed.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::incompatible_fields_refuse_saving_but_unknown_model_ids_fit,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::model_ownership_needs_a_catalog_and_an_agent,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::the_switch_and_agent_decide_what_is_offered

### R-FFS9P: The editor's initial prompt and escaped text fields

The initial prompt box grows with its text up to a cap and then scrolls, and is offered on the agent tab. It explains
that the message is sent on every launch from the template and can be edited in the launcher first; the list summary
mentions it. Newline and tab remain editable, and pasted Windows line endings become plain line breaks (R-5W6NH). In
every template editor text field (template name, session name, command, resume command, model, wrapper prefix, folder or
repository, custom permission flags, and initial prompt), invisible formatting in a value the user has not edited there
is shown escaped and read-only, retaining its raw value through unrelated saves (subject to R-MHSFN's save refusals for
session names and commands, to the repository grammar of R-V4HG8, which has no such characters, so saving refuses them
in a repository, to the model check, which trims outer whitespace and refuses it inside, to the folder check, which
refuses a path that starts with a hidden character, and to a custom agent's model grammar below). Removing and adding a
field—or choosing Replace name for the template name—replaces it with a fresh value. A field the user has typed or
pasted into stays editable: invisible formatting is spelled out as soon as it arrives, an edit reads spellings back as
R-YQCPT says, and a save stores the raw text, subject to the same checks. That lasts until something other than typing,
such as a picked model suggestion, replaces the value; in a template opened again or duplicated, every value counts as
one the user has not edited. The characters R-07RYQ spells out beyond control and format characters, such as variation
selectors, are shown the same way, but R-MHSFN doesn't refuse them. Custom permission flags belong to the Approvals
field, so removing and adding Approvals replaces them. A custom agent's model and effort are each one word of lowercase
letters, digits, hyphens and underscores, so saving refuses such characters there: the model box still shows them
escaped, while the effort box does not escape them.

enforced_by: test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::the_initial_prompt_keeps_its_line_breaks,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::an_escaped_field_keeps_its_raw_value_until_replaced,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_refused_repository_shows_its_hidden_characters,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::model_and_folder_refusals_keep_hidden_text_out_of_the_message,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::saving_trims_the_model_in_the_write_and_the_editor,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::escaped_custom_words_keep_their_raw_value_until_replaced,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::custom_words_with_hidden_characters_make_approvals_read_only,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::single_line_fields_share_the_read_only_boundary,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_hidden_selector_is_shown_escaped_and_saved_raw,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::an_emoji_with_its_own_selector_stays_editable,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_hidden_character_pasted_into_a_field_shows_at_once_and_saves_raw,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::model_folder_and_session_name_save_the_redone_paste,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::both_commands_save_the_redone_paste,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::repository_still_refuses_a_redone_hidden_character,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::undo_keeps_a_stored_empty_model_and_wrapper_word_boundaries,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::an_open_quote_shows_its_hidden_character_and_saves_raw_once_closed,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_refused_hidden_character_in_a_session_name_can_be_deleted,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_picked_suggestion_with_a_hidden_character_is_locked_after_typing,
review

### R-BKGDB: Incompatible fields block saving

enforced_by:
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_field_that_no_longer_fits_stays_and_refuses_saving,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::incompatible_fields_refuse_saving_but_unknown_model_ids_fit,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::model_ownership_needs_a_catalog_and_an_agent,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::a_new_environment_needs_a_recipe_and_its_own_home

### R-1RSBF: Explicit saving

There is no autosave. A fresh Enter in an editable one-line text field saves the template and leaves focus in that
field. It does nothing if there are no unsaved changes or a write is in flight. Holding Enter does not repeat the save.
A field shown escaped and read-only (R-FFS9P) takes no Enter. In the multi-line Initial prompt, Enter inserts a line
break.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::fresh_enter_saves_name_and_model_without_moving_focus,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::the_initial_prompt_keeps_its_line_breaks,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::a_later_save_clears_an_undo_refusal,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::save_writes_the_whole_template_once_and_keeps_focus, review

### R-ZMCGP: A refused save

enforced_by:
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_refused_save_is_reported_kept_and_never_retried

### R-W310D: Leaving with unsaved edits

The answers read Keep editing, Discard, Save, in that order, and the question asks only when the draft has edits since
opening or saving that Save would store. It is centered over the dialog. Choosing Keep editing or pressing Escape
returns focus to where it was before the question opened (R-DK175) when that control is inside the editor, and otherwise
moves focus to the Name field (for example, after clicking another template row, New or Close when that click gave focus
to a control outside the editor; a press that focused no control, as a macOS click, is judged by where focus was as the
press began).

Exceptions: an inferred launch-kind switch or a removed legacy workspace-trust field enables Save but never makes
leaving ask. Outer spaces in a stored model ID, which Save trims, also enable Save, but leaving asks about them only
once the user has changed the model.

enforced_by: test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::every_departure_from_an_unsaved_draft_asks_first,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::untouched_legacy_template_closes_without_asking,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::outer_model_spaces_only_ask_about_real_edits,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_kindless_template_ignores_a_space_typed_after_the_model,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::an_edit_back_to_the_stored_template_leaves_without_asking,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::keep_editing_returns_focus_inside_the_editor_where_it_was

### R-KRDZQ: The dialog's frame

A save or shortcut change can be refused while the editor is scrolled to its end, so the reason must not depend on the
scroll position.

enforced_by: test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_header_close_closes_the_dialog,
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::template_refusals_stay_in_view,
test:crates/gui/farhelm-gui/src/templates/dialog_tests.rs::the_latest_template_message_starts_in_view, review

### R-F39RC: Duplicate's name

The suggestion counts up until a free name is found.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::duplicate_opens_an_unsaved_copy_of_the_saved_template,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::duplicate_replaces_unicode_whitespace,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::duplicate_names_are_free_unspaced_and_fit_the_limit

### R-F116A: Delete and its undo

enforced_by:
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::delete_takes_effect_at_once_and_undo_restores_the_loaded_copy,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::undo_lasts_ten_seconds_a_later_delete_replaces_it_and_closing_ends_it,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::undo_refuses_a_taken_name_and_keeps_a_spaced_one

### R-NNAQK: Delete permanently

For a stored template that fails the store's shape check (R-95N90), the control says "Delete permanently" before
deletion. Its confirmation names the stored template, explains that there is no Undo and starts on Cancel. The extra
checks on saves in the editor and by agents (R-V8RAK) do not count. A click on "Delete permanently" never offers undo,
and a click on plain "Delete" always does, even if the stored copy changed in between: a press never carries out a kind
whose label the user did not see. Delete removes the named template at whatever revision is currently stored.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::a_stored_template_only_the_editor_refuses_is_deleted_with_undo,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::a_stored_template_with_bad_save_values_is_deleted_with_undo,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::a_template_failing_save_rules_is_deleted_permanently,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::permanent_delete_returns_to_the_draft_on_mac_cancel,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::the_label_the_user_saw_decides_the_undo, review

### R-V8RAK: Agent settings and folders on save

The settings are model, effort, permissions and initial prompt, explicit resets included. A template with no agent type
may hold any of them, since another template can supply the agent, but its model text is still checked. An agent type
whose only approval mode is YOLO (R-4BWJH, R-Y8VWY) offers no permissions choice, so any value is refused.

For a built-in agent type with a model choice, the catalog check follows R-0WA5C and R-XB084. Borrowed catalogs count as
the agent's own, and unknown or older IDs are allowed. While the app has no model list (not read yet, or its read
failed), it saves models and efforts whose compatibility it cannot check without the list. Applying the template once
the list is read still refuses incompatible choices (R-94924).

`~user` is refused (R-A9P49). A template that names a retired agent type is refused for that first (R-WQSFF, R-SN1KA).
The checks stay out of the store's shape check (R-NNAQK) and the configuration import check (R-GTD84), so an older
template is never lost to them.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::template_save_checks_agent_choices,
test:crates/farhelm-proto/src/launcher.rs::template_save_checks_model_ownership,
test:crates/farhelm-proto/src/launcher.rs::template_save_checks_text_without_tightening_storage,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::model_ownership_needs_a_catalog_and_an_agent,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::saving_trims_the_model_in_the_write_and_the_editor,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::model_and_folder_refusals_keep_hidden_text_out_of_the_message,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::save_as_template_checks_the_selected_model_and_folder,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::save_as_template_uses_a_catalog_received_while_open,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::a_retired_agent_precedes_mode_and_wrapper_refusals,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_custom_model_with_spaces_gets_the_field_remedy_on_save,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::a_stored_template_with_bad_save_values_is_deleted_with_undo,
test:crates/farhelm-helm/src/store/config_bundle.rs::every_grandfathered_template_shape_survives_a_move,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_creates_report_all_bad_values_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_check_retained_fields_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_clear_only_the_requested_choices

### R-MHSFN: No control or invisible formatting characters

The refusal has a clear message.

The refusal uses the narrower per-character test (`crates/gui/farhelm-gui/src/components/INTERNALS.md`, R-99X1Y).
Variation selectors, and the few other characters that R-07RYQ spells out and this test doesn't name, can be saved, and
the editor shows them escaped (R-FFS9P).

enforced_by: test:crates/farhelm-proto/src/launcher.rs::template_commands_refuse_controls_and_invisible_formatting,
test:crates/farhelm-proto/src/launcher.rs::template_session_names_refuse_hidden_characters_only_when_saved,
test:crates/farhelm-helm/src/templates.rs::template_writes_refuse_hidden_command_characters_without_storing,
test:crates/farhelm-proto/src/launcher.rs::a_selector_outside_an_emoji_is_no_reason_to_refuse_a_template

### R-GAE06: Older templates with such characters

The command may still be useful even though Undo cannot save it back. See R-NNAQK for permanent deletion.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::legacy_template_commands_still_apply_but_cannot_be_saved

### R-1EEKC: Placeholder placement

Rules that depend on the assembled setup, such as requiring a declared agent for `{farhelm_args}`, are checked at
launch, not at template save.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::template_save_checks_placeholder_placement_in_both_commands,
test:crates/farhelm-helm/src/templates.rs::template_put_refuses_bad_placeholder_placement_without_writing

### R-G1759: Template names

Existing names with whitespace, `/` or `\` can keep their name when other fields are saved, can be renamed and deleted,
and retain delete undo. The agent's template create command follows the same new-name rule.

enforced_by: test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::new_and_renamed_names_must_be_free_and_unspaced,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::spaced_historical_names_keep_their_undo,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_stored_name_with_a_slash_is_renamed_away,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::a_stored_name_with_a_slash_saves_and_is_deleted_with_undo,
test:crates/farhelm-proto/src/launcher.rs::new_template_names_are_words_without_rejecting_stored_names,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_create_refuses_whitespace_but_edit_preserves_legacy_names

### R-5YPHQ: Legacy workspace trust in templates

Every save includes duplicate and delete undo.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::an_old_templates_workspace_trust_is_ignored_when_applied,
test:crates/farhelm-proto/src/launcher.rs::historical_template_trust_is_ignored_on_application,
test:crates/farhelm-helm/src/templates.rs::template_saves_drop_legacy_trust_from_reply_and_storage

### R-HBESS: Custom agent models in templates

A template that leaves both choices open can still carry a built-in model name, for use with another template.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::a_custom_agent_template_checks_its_model_at_save_time

### R-RDBA3: Template edits are last-write-wins

A GUI save that lands after an agent's or the command line's edit of the same template (one UI at a time, the
helm-connection part) is not a case Farhelm guards, and no optimistic-concurrency check on template writes is wanted.
The agent's write and its card are in the agent CLI parts.

Exception: an agent's own template write is refused if the template changed while the agent's approval card waited.

Why: a GUI save racing a CLI or agent edit is one user's rare action.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_approved_template_write_lands_only_on_what_its_card_showed, review

### R-TSDZ2: GUI saves may undo agent edits

This is an exception to the rule that a GUI write does not undo an agent's change (the settings-and-preferences part).
The Templates editor saves its whole draft of a template, so saving any field can put back a template field an agent
changed while that editor was open. A rename writes that draft under the new name, moves its quick-launch mark and
number shortcut, and deletes the old name in one atomic helm transaction. It still overwrites field edits an agent made
to the old template while the editor was open, but refuses to overwrite another existing template. Undo of a delete
restores the copy the Templates dialog had loaded rather than the one deleted. A template opened in the editor, or
deleted, before the helm disabled its container host's templates (R-43XN2) can get that host back the same way, from a
save, a rename or Undo. A number-key change re-reads the bindings before it saves and then writes the whole map, so an
agent's or the command line's binding change that lands between that read and the write can be undone. That overwriting
is accepted, and the GUI's template and binding writes keep this last-write-wins behavior.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::delete_takes_effect_at_once_and_undo_restores_the_loaded_copy,
review
