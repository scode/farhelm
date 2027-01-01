# Hosts in the GUI: internals

Rules for changing the Hosts panel, its dialogs and the host settings. Which actions each kind of host offers is
answered exhaustively in `crates/gui/farhelm-gui/src/hosts/offers.rs`; the product parts hold the user-facing promises
these rules add to.

## Summary

**Update, Remove and setup progress**

- R-WG0C4: Update all sends each host's ordinary Update as operation-store work under that host's key, with at most four
  plans waiting for their first answer; a failure stays on its own row, and there is no fleet endpoint or window-wide
  result. Always update saves its preference only after those first answers.
- R-7G71N: Remove, and the **Forget this host** that can follow its refusal (R-S6JK2), can send on a host's operation
  key over a pending sign-in hold, which the store keeps through that request's reply; a replayed Setup request names
  the original host ID and destination.
- R-EZSBF: The Hosts row's step list, expanded or folded, shows only the Prepare snapshot step's explanation, as peer
  text. The progress hover card shows every step's (R-CM77P), and so does the plain confirmation.

**Tensorlake Add host**

- R-SP12P: The Tensorlake add form associates separate Name and Recipe help with their controls and keeps both
  accessible names exact.
- R-F21VA: Add host skips sandbox confirmation only from Tensorlake's acknowledged `create_without_asking` setting
  (never the general setup preference), submitting the probed plan as `SetupConsent::Skipped` at its probed saved size
  without pinning the pre-probe form preview, and refreshes the host list after accepted or ambiguous submission
  (detail).
- R-PW287: A Tensorlake rerun keeps the Tensorlake plan kind, consults only that acknowledged setting, and offers no
  answer that writes the general SSH setup preference.
- R-J6JKN: The centered setup confirmation replaces Add, with the confirmed size below its title and a summary of the
  recipe, applicable work and resources, billing, pricing, both idle policies and deletion responsibility shared with
  New sandbox.
- R-J583P: Back on a Tensorlake creation offer retires only that offer, keeps the fields and focuses Name; Continue must
  probe again.
- R-HRGRZ: A creation confirmation is bound to the Continue that opened it, so a cancelled or replaced opening never
  authorizes a later billed creation.
- R-A4B89: When the requested creation offer opens in the centered setup prompt after Add closes, focus moves to Cancel
  once; ordinary field and busy redraws do not repeat it.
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

- R-G409B: In host settings, saving an untouched alias or destination closes its editor without writing.
- R-VJ0D4: Checkouts, Credentials and Tunnels keep drafts for the dialog's lifetime, mark unsaved sections (Connection
  too) and offer pinned Discard and Save for the shown draft only. They save under the host key. Each save holds close
  and its **Save** reads **Saving…** (Destination keeps **Save** while waiting for SSH sign-in). While a close is held,
  the footer shows and politely announces **Waiting for the save to finish…**. Only a switch or icon choice remembers
  the close and continues it on success unless later input cancelled it (detail). Dismissal asks once about all unsaved
  sections including Connection (Escape exception and Discard guards in detail). Credentials and Tunnels follow pushes
  only for untouched drafts and freeze saves on identity change. Distinguish saving from delivery or live status
  (including the standing credential warning and connected-only Retry advice, exceptions in detail), and warn about
  shared-host access (R-WTKZZ, R-35CEX).

## Rules

### R-WG0C4: Update all is per-host work

Beyond R-67TBP (Update all updates each available remote host, and each keeps its own result), each Update is the
operation store's work under its host's key, so it goes on whatever view is open, and a failed plan or run cannot
suppress another host's result.

Update all has at most four planning requests waiting for their first answer and holds the other hosts' keys meanwhile,
because the wait for one of the helm's four planning slots (R-WWEPC) counts against each request's reply bound: sent all
at once, the last hosts could time out without having been checked. A sign-in question is a first answer, and the plan
sent again after it (R-X5NMP) is not counted. Accepted gap: a check that outlasts the helm's timeout reply keeps its
slot, so after several of those the last hosts can still time out unchecked, and the user can press Update all again.
Always update saves the preference only after each plan's first answer, because an automatic run started by the save
could otherwise claim a host before the user's own request.

enforced_by: test:update/tests.rs::update_all_lets_each_host_keep_its_own_result,
test:update/tests.rs::two_refusals_from_update_all_show_one_after_the_other,
test:update/tests.rs::update_all_has_at_most_four_plans_without_a_first_answer,
test:status/tests.rs::always_update_saves_after_every_plans_first_answer, review

### R-7G71N: Remove and Forget over a sign-in hold

The operation store keeps the hold through the reply to the removal's DELETE or to the Forget confirmation, so a Ready
arriving during either can drive its replay after the reply.

enforced_by: test:setup/tests.rs::remove_starts_during_host_setup_sign_in_and_defers_ready_replay,
test:setup/tests.rs::forget_starts_during_host_setup_sign_in_and_defers_ready_replay

### R-EZSBF: The plan step's explanation in progress

Beyond R-B2292 (the Prepare snapshot explanation stays visible while waiting, including in folded progress), every
step's explanation is part of `PlanStep`, and the helm sends it with the plan and with the live progress (R-38S1R). Only
the Hosts row's list leaves the others out.

Why: the other explanations describe no wait, and would clutter every SSH setup there.

enforced_by: test:tests.rs::the_step_list_explains_snapshot_preparation_and_no_other_step, review

### R-SP12P: Tensorlake add form help

Beyond R-Y8MF7 (the form's Name and Recipe), the form reuses the recipe list's summary helper for the summary under
Recipe; the help is associated with its control, not folded into the control's accessible name.

enforced_by: review

### R-F21VA: The acknowledged setting decides

Beyond R-2BNDN (only **Create Tensorlake sandboxes without asking** skips the confirmation), the dialog uses the
provider’s acknowledged skip decision and refreshes the host list after accepted or ambiguous submission.

When it skips, `TensorlakeForm::planned` submits the probed plan (R-E9DEE) as `SetupConsent::Skipped` without comparing
`plan.creation.summary.size` with the recipe summary the form showed at Continue. Acting on what was shown (R-DT3YT)
covers the recipe chosen there, not its size: turning the switch on authorizes creating from that recipe at the saved
size the probe finds, with no confirmation of the size for each sandbox.

enforced_by: test:add/tensorlake_tests.rs::only_the_tensorlake_setting_sends_the_plan_without_asking,
test:add/tensorlake_tests.rs::the_ssh_setup_preference_never_sends_a_sandbox_plan, review

### R-PW287: A Tensorlake rerun

Beyond R-2BNDN (the sandbox confirmation never changes the ordinary preference), the rerun keeps its plan kind.

enforced_by: test:environment_tests.rs::a_sandboxs_rerun_asks_its_creation_question_without_back, review

### R-J6JKN: The centered setup confirmation replaces Add host

Beyond R-HW2HV (the sandbox setup confirmation and its size), the offer is not a nested dialog. The inline launcher
question (R-1FQYB) shares the summary data and keeps its own answers and initial focus.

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
test:add/tensorlake_tests.rs::a_plan_after_the_user_moved_on_opens_no_question,
test:add/tensorlake_tests.rs::a_plan_after_the_form_closed_creates_nothing_with_the_setting_on, review

### R-A4B89: Focus moves to Cancel once

If the user has moved on since Continue, the late offer opens no question and takes no focus (R-8E0C9). Otherwise it
starts on Cancel, because it arrives later than the press that asked for it (R-YNKQ8, R-DJG9G).

enforced_by: test:add/tensorlake_tests.rs::continue_asks_for_the_plan_and_the_question_shows_its_size_steps_and_billing,
test:add/tensorlake_tests.rs::a_plan_after_the_user_moved_on_opens_no_question, review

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

### R-G409B: An untouched alias or destination writes nothing

Save on an alias or destination the user did not change closes its editor as Cancel does, sending no write. An earlier
change (an agent's rename, or a destination save that timed out) may still be waiting for the host's locks at that
moment, and sending the old value could undo it.

enforced_by: test:settings/tests.rs::saving_an_untouched_alias_closes_it_without_writing,
test:settings/tests.rs::saving_an_untouched_destination_closes_it_without_writing

### R-VJ0D4: Host settings drafts and dismissal

After Permissions, `HostKind::offers_credentials` and `HostKind::offers_tunnels` decide exhaustively which hosts offer
Credentials and Tunnels, in that order (R-48XTJ, R-G8CKR). The Tunnels warning about other accounts on the remote host
is accessible even when the list is empty (R-35CEX, R-R6TZG).

Both sections and the checkout folder field are made once as the dialog opens and kept across section switches
(R-48RSY), so the catalog read, the opened identity, the drafts, a save that is out and the outcome lines survive a
switch. Their **Discard** and **Save** sit in the pinned footer, offered only while the shown page holds unsaved or
saving changes, as Settings' pages do. Each button carries its page's own id and acts only on what the presented frame
showed (R-G9KB0, R-2JC9M). The `ActionFrame` guards the whole credential selection, the raw tunnel rows or the folder's
typed value and load revision, so a press held across a page switch or beaten by an edit does nothing. Discard puts only
the shown page's in-memory draft back as stored, sends nothing, and is not offered while that page's save is out. The
sidebar marks each of these pages with Settings' unsaved dot while it holds unsaved or saving changes, and Connection
while an open Destination or Alias field does; a switch or an icon choice being saved shows no dot. **Use default** sits
on the Checkouts card heading while the host has a folder of its own, keeping the field's read guard (R-ZHDR3).

**Save** runs as `Work::Save` under `OpKey::host` and draws busy, not disabled, while it is out. While it runs, both of
the dialog's close controls and Escape leave Host settings open: they go through the same dismissal hook as Escape
(R-KB711, R-DBKX9) instead of removing the layer directly; the folder's save out, and a Destination or Alias save out,
hold them the same way. Each **Save** reads **Saving…** while its save is out. Destination keeps **Save** while it waits
for SSH sign-in.

When a save holds a close, the footer shows and politely announces **Waiting for the save to finish…**. The message
stays until the save no longer holds the close or the user cancels a remembered close. Only a switch or icon choice
remembers the close. For other saves the dialog stays open after the save.

While Destination waits for SSH sign-in, the typed address is still unsaved. Its save is no longer in progress. A close
asks as for any typed address. Discarding, cancelling the field or editing the address ends the sign-in, so only the
address the sign-in was for is ever saved. If the sign-in succeeds while the close question is open, the repeated save
waits for the answer: Keep editing sends it, and Discard drops it. With none of these saves out, Escape while a
Destination or Alias field is open on the shown Connection section closes only that field; with focus in the Destination
field's sign-in question it is that question's Cancel and keeps the typed address (R-6E7NY, R-17698). Any other
dismissal while something is unsaved stays and asks once (R-DBKX9). Unsaved means a Destination or Alias field the user
has typed into whose text differs from the stored value, choices changed so that they differ from the stored ones,
changed tunnel rows (even incomplete ones), or a checkout folder typed and not saved. An open field the user has not
typed into, or whose text matches the stored value, is not unsaved and closes with the dialog. A field that stayed open
on Connection because its save was refused after the user switched away (R-48RSY) still holds what was typed, so Escape
on another section asks about it like a close control does. The question names Connection, Checkouts, Credentials and
Tunnels, whichever were unsaved when it opened, in sidebar order for all 15 nonempty combinations (R-CYFE7), and says
that discarding closes Host settings and drops those changes but does not cancel a save already sent: a Destination save
that timed out can still be applied by the helm afterwards (R-MBSGY), so the question never promises that the host keeps
its current value. Keep editing keeps the dialog, the section shown and the drafts. Discard closes the dialog only while
no save is out and nothing it did not name has become unsaved. Otherwise the dialog stays open and the next dismissal
asks again. A switch (Tailscale or a permission) or an icon choice whose save is out holds the dialog open too, but that
close is remembered. Once the change is saved, the dialog closes by itself, or asks first about what is unsaved. If the
change is refused, the dialog stays and shows the refused choice's page, and an open Destination or Alias field keeps
its text. Any input meanwhile cancels the remembered close, as in Settings (R-NR1D5). Why: a refusal that arrived after
the dialog closed was shown only in Hosts, where the user may not be looking. If a save starts while the question is
open (a press that reached Save before the question was drawn), it closes the question, leaving the dialog, the section
shown and the drafts as Keep editing does, so its outcome, a refusal included, stays readable on its page. The question
offers no Save, so what a save says (delivery, or why a folder or field was refused) is read on its page.

Each credential choice is its own draft. The tunnel list is one draft because rows have no stable identity across edits.
Adding, removing or editing a row touches the list. Pushes replace only untouched drafts (R-67WK1). While a save is out
the drafts stay the ones being sent. A successful reply reloads them. A tunnel refusal keeps the draft for correction.
Both sections send as `expected_identity` the `HostView.identity` they opened with, never a later push's (R-KRECB,
R-1Z8ZE). Once a push shows a different identity, Save sends nothing for the rest of that opening, even if the first
identity returns, and the outcome line says to reopen Host settings; a save already out still reports its own result
(R-97RYH).

A tunnel save confirms only the saved list. The helm reports live status separately (R-1Z8ZE). Report a committed
credentials save separately from its delivery result (R-KRECB). Say sent only on confirmed delivery, show the reason
when an attempt fails and leave pending or unconfirmed delivery explicit regardless of the current connection state. A
successful reply with an unreadable body confirms only the save.

The Credentials page shows the host's current delivery warning separately from the footer's save result, escaped and
available to assistive technology (R-07RYQ, R-R6TZG). Omit it during a save, after an installation identity change or
while the untouched form's footer reports the exact same reason. Only while connected with the identity unchanged, both
warnings point to **Retry** in the host's menu in the main window's Hosts panel.

enforced_by: test:offers/tests.rs::each_kind_decides_its_own_offers,
test:settings/tests.rs::credentials_follow_permissions_on_an_ssh_host_only,
test:settings/tests.rs::saving_tunnels_holds_close_and_waits_for_a_launch,
test:settings/tests.rs::tunnels_follow_pushes_until_edited_and_freeze_on_identity_change,
test:settings/tests.rs::tunnel_discard_waits_for_presentation_after_an_identity_refusal,
test:settings/tests.rs::credentials_discard_waits_for_presentation_after_an_identity_refusal,
test:settings/tests.rs::a_replaced_host_freezes_the_tunnels_and_says_it_has_a_new_identity,
test:settings/tests.rs::a_replacement_before_a_save_reply_keeps_the_confirmation_apart,
test:settings/tests.rs::switching_pages_keeps_drafts_and_marks_unsaved_pages,
test:settings/tests.rs::save_credentials_sends_the_selection_and_holds_the_dialog_while_out,
test:settings/tests.rs::the_close_controls_pass_an_open_field_but_not_its_save,
test:settings/tests.rs::a_close_waits_for_a_switch_or_icon_save_then_goes_on,
test:settings/tests.rs::a_refused_tailscale_change_keeps_a_waiting_close_open_on_connection,
test:settings/tests.rs::a_refused_switch_keeps_the_typing_in_an_open_destination,
test:settings/tests.rs::a_refusal_below_the_fold_is_scrolled_into_view_when_it_stops_a_close,
test:settings/tests.rs::input_after_a_waiting_close_cancels_it,
test:settings/tests.rs::selecting_permission_help_cancels_a_waiting_close_without_toggling,
test:settings/tests.rs::escape_closes_an_open_field_while_a_switch_saves,
test:settings/tests.rs::a_waiting_close_asks_about_unsaved_choices_once_the_switch_is_saved,
test:settings/tests.rs::a_switch_pressed_under_the_question_takes_the_question_away,
test:settings/tests.rs::unsaved_credential_choices_ask_before_a_close_discards_them,
test:settings/tests.rs::an_open_field_takes_escape_before_unsaved_choices_ask,
test:settings/tests.rs::a_done_save_says_whether_the_host_received_it,
test:settings/tests.rs::credential_warnings_follow_the_host_and_keep_the_save_result,
test:settings/tests.rs::an_unreadable_save_reply_confirms_only_the_save,
test:settings/tests.rs::untouched_choices_follow_pushes_and_touched_ones_stay,
test:settings/tests.rs::a_credential_draft_cannot_follow_a_host_to_a_new_installation,
test:settings/tests.rs::a_save_refusal_keeps_the_instruction_to_reopen_after_first_contact,
test:settings/tests.rs::save_credentials_waits_for_a_pushed_choice_to_be_shown,
test:settings/tests.rs::the_footers_discard_puts_back_what_the_host_stores,
test:settings/tests.rs::a_press_held_across_a_page_switch_saves_and_discards_nothing,
test:settings/tests.rs::an_unsaved_folder_asks_before_a_close_discards_it,
test:settings/tests.rs::use_default_sits_on_the_checkouts_card_heading,
test:settings/tests.rs::escape_on_another_page_asks_about_a_refused_field,
test:settings/tests.rs::a_close_control_asks_before_dropping_a_typed_connection_field,
test:settings/tests.rs::the_close_question_names_every_combination_of_unsaved_sections,
test:settings/tests.rs::every_combination_of_unsaved_sections_asks_about_exactly_those,
test:settings/tests.rs::a_close_between_a_done_save_and_its_field_closing_does_not_ask,
test:settings/tests.rs::a_timed_out_save_applied_under_the_question_still_discards,
test:settings/tests.rs::discard_declines_what_the_question_did_not_cover,
test:settings/tests.rs::a_save_started_under_the_question_takes_the_question_away,
test:settings/tests/new_address.rs::editing_or_giving_up_the_address_ends_the_sign_in,
test:settings/tests/new_address.rs::escape_in_the_question_cancels_only_the_question,
test:settings/tests/new_address.rs::a_sign_in_that_succeeds_under_the_close_question_waits_for_its_answer, review
