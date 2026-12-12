# Hosts in the GUI: internals

Rules for changing the Hosts panel, its dialogs and the host settings. Which actions each kind of host offers is
answered exhaustively in `crates/gui/farhelm-gui/src/hosts/offers.rs`; the product parts hold the user-facing promises
these rules add to.

## Summary

**Update, Remove and setup progress**

- R-WG0C4: Update all sends each host's ordinary Update as operation-store work under that host's key; a failure stays
  on its own row, and there is no fleet endpoint or window-wide result.
- R-7G71N: Remove can send on a host's operation key over a pending sign-in hold, which the store keeps through the
  removal's reply; a replayed Setup request names the original host ID and destination.
- R-EZSBF: Only the Prepare snapshot step's waiting explanation is copied from `PlanStep` into live progress (R-38S1R);
  it also shows in the plain confirmation, both expanded and folded views draw it as peer text, and its displayed
  geometry counts in movement equality.

**Tensorlake Add host**

- R-SP12P: The Tensorlake add form associates separate Name and Recipe help with their controls and keeps both
  accessible names exact.
- R-F21VA: Add host decides whether to ask before creating a sandbox only from Tensorlake's acknowledged
  `create_without_asking` setting, never the general setup preference, and refreshes the host list after an accepted or
  ambiguous submission.
- R-PW287: A Tensorlake rerun keeps the Tensorlake plan kind, consults only that acknowledged setting, and offers no
  answer that writes the general SSH setup preference.
- R-J6JKN: A Tensorlake creation offer renders the setup confirmation as the add dialog's own header, body and footer,
  carrying the confirmed size as its summary.
- R-J583P: Back on a Tensorlake creation offer retires only that offer, keeps the fields and focuses Name; Continue must
  probe again.
- R-HRGRZ: A creation confirmation is bound to the Continue that opened it, so a cancelled or replaced opening never
  authorizes a later billed creation.
- R-A4B89: When a creation offer appears in the open add dialog, focus moves to Create once; ordinary field and busy
  redraws do not repeat it.
- R-4C4KA: Authority to create the sandbox stays with the helm's one-use plan, the user's mark and the operation claim,
  not with the rendered confirmation.
- R-KVBRQ: The Tensorlake confirmation shows one callout combining billing, pricing and the idle limit, for add and
  rerun; SSH confirmations keep their default subtitle and have no Back.
- R-88MK0: Copy plan stays in the confirmation body and copies the helm's exact raw plan text.
- R-0J824: The Suspend question uses the shared framed-dialog header, scroll body and footer; its lifecycle callback
  still owns acceptance and dispatch.
- R-H0YYR: Dismissing the Suspend question releases the modal before focus returns to the host's control.

**Appearance**

- R-G6A1Q: Every host kind the app recognizes has appearance controls in its settings dialog, between Connection and
  Checkouts.
- R-Z5FGQ: Each appearance choice is a button with a pressed state, not a radio, and a click saves at once.
- R-G3W5K: An appearance click saves icon and color together through the operation store under the host's key, one save
  on that host at a time.
- R-W7RS3: The appearance section previews the mark as the session list draws it.

**Host settings**

- R-G409B: In host settings, saving an untouched alias closes its editor without writing.
- R-VJ0D4: The Credentials section is offered by `HostKind::offers_credentials`, sits after Permissions, saves as
  `Work::Save` under the host's key (busy, not disabled), holds the dialog on Close and Escape while that save runs, and
  asks once before a close discards changed unsaved choices. Report a committed save separately from delivery. Say sent
  only on confirmed delivery, show any failure reason and make unconfirmed delivery explicit even on a connected host or
  an unreadable reply. Outside a running save, host pushes update untouched choices and leave touched ones alone. Each
  save is bound to the host identity the section opened with; once a push shows another identity, Save sends nothing and
  the section says to reopen Host settings. An open field's typed draft (on a close control) and the checkout folder's
  unsaved draft still go without asking (known gap against R-DBKX9).

**The local host without a supervisor**

- R-PJQMQ: For the local no-supervisor state, the Hosts panel and the unavailable-session card show only the app's
  sentence as the remedy; the helm's dial failure is evidence.

## Rules

### R-WG0C4: Update all is per-host work

Beyond R-67TBP (Update all updates each available remote host, and each keeps its own result), each Update is the
operation store's work under its host's key, so it goes on whatever view is open, and a failed plan or run cannot
suppress another host's result.

enforced_by: test:update/tests.rs::update_all_lets_each_host_keep_its_own_result,
test:update/tests.rs::two_refusals_from_update_all_show_one_after_the_other, review

### R-7G71N: Remove over a sign-in hold

The operation store keeps the hold through the removal's DELETE reply, so a Ready arriving during Remove can drive its
replay after the reply.

enforced_by: test:setup/tests.rs::remove_starts_during_host_setup_sign_in_and_defers_ready_replay

### R-EZSBF: The plan step's explanation in progress

Beyond R-B2292 (the Prepare snapshot explanation stays visible while waiting, including in folded progress), the
explanation (first time, 24 hours, or update) is part of `PlanStep`, copied into the plain confirmation and the live
progress. Only this step's explanation enters live progress; ordinary setup, Update and Uninstall explanations stay
confirmation detail (R-38S1R).

enforced_by: test:tests.rs::the_step_list_explains_snapshot_preparation_and_no_other_step, review

### R-SP12P: Tensorlake add form help

Beyond R-Y8MF7 (the form's Name and Recipe), the form reuses the recipe list's summary helper for the summary under
Recipe; the help is associated with its control, not folded into the control's accessible name.

enforced_by: review

### R-F21VA: The acknowledged setting decides

Beyond R-2BNDN (only **Create Tensorlake sandboxes without asking** skips the confirmation), this names the setting the
dialog reads and adds the host-list refresh.

enforced_by: test:add/tensorlake_tests.rs::only_the_tensorlake_setting_sends_the_plan_without_asking,
test:add/tensorlake_tests.rs::the_ssh_setup_preference_never_sends_a_sandbox_plan, review

### R-PW287: A Tensorlake rerun

Beyond R-2BNDN (the sandbox confirmation never changes the ordinary preference), the rerun keeps its plan kind.

enforced_by: test:environment_tests.rs::a_sandboxs_rerun_asks_its_creation_question_without_back, review

### R-J6JKN: The creation offer is the add dialog's own frame

Beyond R-HW2HV (the sandbox setup confirmation and its size), the offer is not a nested dialog.

enforced_by: test:add/tensorlake_tests.rs::continue_asks_for_the_plan_and_the_question_shows_its_size_steps_and_billing

### R-J583P: Back retires only the shown offer

Beyond R-7QNC4 (cancelling retires the displayed offer), Back retires only the offer it was shown with (the helm's
one-use plan, `Offer` in `crates/gui/farhelm-gui/src/hosts/setup.rs`); the retired offer cannot be reused.

enforced_by:
test:add/tensorlake_tests.rs::back_reopens_add_host_with_the_fields_kept_and_continue_asks_for_the_edited_name

### R-HRGRZ: The confirmation is bound to its opening

Beyond R-7QNC4, the confirmation is bound to the Continue's mark: closing it retires it before its parent hears of the
close, and an automatic submission consumes only the opening it just created.

enforced_by: test:add/tensorlake_tests.rs::cancel_and_escape_on_the_question_create_nothing,
test:add/tensorlake_tests.rs::a_plan_after_the_user_moved_on_opens_no_question, review

### R-A4B89: Focus moves to Create once

enforced_by: review

### R-4C4KA: Where creation authority lives

The one-use plan is `Offer.probe_id`.

enforced_by: test:add/tensorlake_tests.rs::create_sandbox_submits_the_plan_under_add_hosts_key, review

### R-KVBRQ: The Tensorlake callout and SSH defaults

Beyond R-HW2HV (the confirmation's contents), the same Tensorlake mode serves the initial add and a rerun.

enforced_by: test:add/tensorlake_tests.rs::the_billing_callout_has_the_warning_wash_and_edge,
test:environment_tests.rs::a_sandboxs_rerun_asks_its_creation_question_without_back, review

### R-88MK0: Copy plan copies the raw plan

Beyond R-HW2HV (the confirmation has Copy plan).

enforced_by: test:setup/tests.rs::copy_plan_copies_the_helms_plan_text

### R-0J824: The Suspend question's frame

Beyond R-D008V (the Suspend confirmation's title and answers), header, scroll body and footer are direct siblings.

enforced_by: review

### R-H0YYR: Suspend dismissal releases the modal first

enforced_by: review

### R-G6A1Q: Appearance controls on every known kind

Beyond R-2W26P (every host has a chosen icon and color), the controls are offered for every kind this build knows
(`supports_appearance` in `crates/gui/farhelm-gui/src/hosts/offers.rs`; a kind it does not know offers none), in
`crates/gui/farhelm-gui/src/hosts/settings/appearance.rs`.

enforced_by: test:settings/tests.rs::the_checkouts_section_sits_between_appearance_and_permissions_on_every_host, review

### R-Z5FGQ: Choices are pressed buttons, not radios

Why: arrow navigation through a radio group would save at each intermediate choice.

enforced_by: test:settings/tests.rs::the_picker_is_reached_and_used_by_keyboard, review

### R-G3W5K: Icon and color save together

enforced_by: test:settings/tests.rs::an_appearance_choice_saves_icon_and_color_together, review

### R-W7RS3: The appearance preview

enforced_by: review

### R-G409B: An untouched alias writes nothing

Save on an alias the user did not change closes the alias editor as Cancel does, sending no write. An agent's rename may
still be waiting for the host's locks at that moment; the code's doc on `save_field`
(`crates/gui/farhelm-gui/src/hosts/settings.rs`) says sending the old value could undo it.

enforced_by: test:settings/tests.rs::saving_an_untouched_alias_closes_it_without_writing

### R-VJ0D4: The Credentials section

Beyond R-WTKZZ (the product promise) and R-G8CKR (its place in Host settings): which kinds offer the section is answered
by `HostKind::offers_credentials`, exhaustively per kind (R-48XTJ), even though the helm sends `HostView.credentials`
only for ordinary SSH hosts.

**Save credentials** runs as `Work::Save` under the host's operation key and draws busy, not disabled, while it is out.
While it runs, both of the dialog's close controls and Escape leave Host settings open: they go through the same
dismissal hook as Escape (R-KB711, R-DBKX9) instead of removing the layer directly. With no save out, a dismissal while
the user has changed choices so that they differ from the stored ones stays and asks once (R-DBKX9): Keep editing keeps
the dialog and its drafts, Discard closes it. Two other drafts still go without asking when the dialog closes: a close
control passes an open Destination or Alias field and drops what was typed there, and the checkout folder field drops
its unsaved draft. Both are a known gap against R-DBKX9 (an editor leaving an unsaved draft asks first), not intended
behavior: they predate the Credentials section and are left for a separate decision. Each choice is its own draft, so a
host push replaces the choices the user has not touched and keeps the ones they have (R-67WK1). While a save is out the
drafts stay the ones being sent and its reply reloads them. The section sends as `expected_identity` the
`HostView.identity` it opened with, never a later push's (R-KRECB). Once a push shows a different identity, Save sends
nothing for the rest of that opening, even if the first identity returns, and the outcome line says to reopen Host
settings; a save already out still reports its own result (R-97RYH).

Report a committed save separately from its delivery result (R-KRECB). Say sent only on confirmed delivery, show the
reason when an attempt fails and leave pending or unconfirmed delivery explicit regardless of the current connection
state. A successful reply with an unreadable body confirms only the save.

enforced_by: test:offers/tests.rs::each_kind_decides_its_own_offers,
test:settings/tests.rs::credentials_follow_permissions_on_an_ssh_host_only,
test:settings/tests.rs::save_credentials_sends_the_selection_and_holds_the_dialog_while_out,
test:settings/tests.rs::the_close_controls_pass_an_open_field_but_not_its_save,
test:settings/tests.rs::unsaved_credential_choices_ask_before_a_close_discards_them,
test:settings/tests.rs::an_open_field_takes_escape_before_unsaved_choices_ask,
test:settings/tests.rs::a_done_save_says_whether_the_host_received_it,
test:settings/tests.rs::an_unreadable_save_reply_confirms_only_the_save,
test:settings/tests.rs::untouched_choices_follow_pushes_and_touched_ones_stay,
test:settings/tests.rs::a_credential_draft_cannot_follow_a_host_to_a_new_installation,
test:settings/tests.rs::a_save_refusal_keeps_the_instruction_to_reopen_after_first_contact,
test:settings/tests.rs::save_credentials_waits_for_a_pushed_choice_to_be_shown, review

### R-PJQMQ: The app's sentence is the local host's only remedy

Beyond R-8E43S (the local row says to quit Farhelm and open it again, and any detail the helm gives is evidence, never
the instruction): both surfaces take the remedy from the app's own sentence alone, and keep the helm's dial failure only
as evidence, as the Hosts panel row's evidence line and as the unavailable-session card's diagnostics. The helm's side,
a dial failure that names no remedy, is R-QG53M.

enforced_by:
test:identity/phase/tests.rs::the_local_remedy_is_the_apps_sentence_alone_and_the_helms_detail_stays_evidence,
test:tests.rs::the_local_host_without_a_supervisor_opens_its_row_to_say_what_to_do,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::the_cards_words_name_the_cause_the_remedy_and_the_evidence
