# Settings: internals

Rules for changing the Settings dialog: how its forms save and how a close waits for them, the checkout fields, the
credential and Tensorlake key editors, the recipe editor, and the leftover-sandbox list.

## Summary

**Closing Settings**

- R-4ZHP5: Closing Settings checks every loaded draft and runs each form's own Save in sequence, waiting for each; a
  refusal keeps Settings open on the failed form.
- R-4EZSC: A close asked while a form's save, Test, Clear or editor Delete, a switch's save, or the close's own save
  sequence is out waits instead of asking, and resumes only after the form's follow-up updates.
- R-5QYXT: Settings switches record a refusal as soon as it arrives; only the operation store's notification resumes a
  waiting close for a preference save no Settings form owns.
- R-FCTN5: A refusal met while waiting to close, or a credential replacement that missed hosts, keeps Settings open on
  that page.
- R-1VRAE: Closing Settings waits for the spare row's save; the shared synchronous configuration-save fence makes a save
  that outlives the dialog finish before a reopened read can seed another edit.
- R-82HQS: Closing Settings waits for an outstanding ntfy save or test; one that outlives the dialog is not retracted,
  and component state updates only while mounted.

**Footers, layout and focus**

- R-A0269: Settings puts the shown recipe or credential editor's actions in the dialog footer, with refusals and
  progress pinned just above them.
- R-2JC9M: A page's footer Save and Discard act only on that page and the draft versions they were drawn for, so a press
  held across a page change cannot hit the next page's buttons.
- R-JT9J7: Settings pages hold their own card bodies so rows, pending questions and outcomes stay with their controls;
  the recipe editor uses that layout only in Settings.
- R-80DKA: Mounted in Add host, the recipe editor focuses Name; in Settings it aligns its top with the body's top and
  focuses its heading without a second scroll.
- R-JS8ZS: The recipe editor's deferred focus targets only the editor that was mounted and yields to a field or modal
  control that already has focus.

**Checkouts and agent trust**

- R-ZHDR3: The checkout folder and post-clone command fields share one text binding that sends the raw base from the
  last shown read with Save and Use default.
- R-8YPQ2: When the helm refuses a checkout field save, the binding drops the edit and keeps the reason visible;
  checkout controls stay read-only until the setting is loaded again.
- R-8WHZV: A trust hint's dismissal is a field of the pushed preference row that Settings and the hint band both read;
  whether trust and dismissal saves queue behind other saves or are refused, and whether a still-pending dismissal shows
  before it is stored, is undecided (open question).

**Credential editors**

- R-6Z0H7: Settings holds one Tensorlake account context for both key forms; the forms share only acknowledged metadata,
  discovery revisions and request serialization, never drafts or outcomes.
- R-PEX44: A credential editor stays until the helm answers its accepted Save or Delete; Back and Cancel are unavailable
  meanwhile.
- R-0SXH8: Closing Settings waits for a credential Delete still out; a Delete that outlives the dialog finishes without
  its view, and a late reply changes no retired view state.
- R-EDHH3: Choosing a Codex login file stages it outside the text input and Save submits it; Clear, an agent change or a
  submission cancels a pending read, and typing wins over the read.
- R-FJKDA: Each credential catalog read refreshes an open editor's use metadata without replacing its unsaved secret.

**Farhelm's Tensorlake SSH key**

- R-KC8WE: After Create SSH key is refused because a generation is still running (R-T4BR0), Settings reads the account
  once and does not poll for the key.

**Leftover sandboxes**

- R-KB023: Each leftover-sandbox list read is a round, and only the newest round's answer is shown.
- R-PWD01: Clearing or replacing the Tensorlake key from either form ends the round, closes any Delete confirmation and
  empties the list at once (undecodable save answers in detail).
- R-B0TBS: A Delete still out keeps the leftover-sandbox list busy; its answer never changes or rereads a new key's
  list.
- R-9YM7E: An ID in cleanup is removed from the remembered discovery so it cannot reappear after cleanup finishes during
  an outage.
- R-A80CF: A failed discovery shows its reason above the remembered rows and applies the cleanup snapshot without
  advancing the checked time; a transport failure leaves the visible rows in place.
- R-ZJPRB: A successful leftover-sandbox Delete removes its ID from both lists before refreshing.
- R-PCV5R: The leftover-sandbox list is read only when its answer can have changed, never on a timer (occasions in
  detail).

## Rules

### R-4ZHP5: Closing saves every loaded draft in sequence

Settings checks every loaded draft when asked to close and runs each form's own Save in sequence, waiting for its
completion before sending the next. A refusal keeps Settings open and returns to the failed form.

enforced_by: test:tests.rs::close_save_stops_at_the_first_failure_and_shows_that_page,
test:tests.rs::one_checkout_save_writes_both_changed_fields_in_order

### R-4EZSC: A close waits for work in flight

A close asked while a form's save, Test, Clear or editor Delete, a switch's save, or that save sequence is out waits
instead of asking. A form's own completion resumes it, after the form's follow-up updates, so the resumed close never
sees a form between its reply and that follow-up.

enforced_by: test:tests.rs::a_folder_save_in_flight_holds_settings_open_until_done,
test:tensorlake_tests.rs::a_close_waits_for_the_switch_and_a_test_on_a_clean_key_form,
test:recipe_leave_tests.rs::a_close_while_the_save_is_out_waits_for_it

### R-5QYXT: Switch refusals and unowned preference saves

The dialog's switches record a refusal as soon as it arrives, so either their own completion or the operation store's
notification may resume the close; only the store's notification can resume it for any preference-row save that no
Settings form owns.

enforced_by: test:tests.rs::a_close_waits_for_a_preference_save_no_settings_form_owns,
test:tests.rs::a_refused_switch_save_keeps_a_waiting_close_open_on_its_page

### R-FCTN5: A refusal met while closing keeps Settings open

enforced_by: test:credential_tests.rs::missed_hosts_reported_while_closing_keep_settings_on_the_overview

### R-1VRAE: Closing waits for the spare row's save

A save outlives the dialog when its window closes. No preference, host override or CLI setting is involved in this
switch.

enforced_by: test:tests.rs::the_spare_switch_saves_through_its_route_and_a_refusal_restores_it, review

### R-82HQS: Closing waits for an ntfy save or test

enforced_by: test:tests.rs::a_close_waits_for_a_test_on_a_clean_ntfy_form, review

### R-A0269: Editor actions sit in the dialog footer

enforced_by: test:recipe_editor_tests.rs::tab_from_the_editors_fields_reaches_its_pinned_cancel_then_save

### R-2JC9M: Footer buttons act only on their own page

A page's own footer Save and Discard act only on the page and the draft versions they were drawn offering, once the
window has presented them (the shared action frame), and their element ids name the page, so a pointer press held across
a page change cannot finish on the next page's buttons. The recipe's inline Delete question can replace that footer row.

enforced_by: test:tests.rs::a_press_held_across_a_page_change_saves_nothing,
test:tests.rs::a_footer_drawn_but_not_yet_shown_takes_no_press

### R-JT9J7: Pages hold their own card bodies

Settings pages hold their own card bodies so a list's rows, pending questions and outcomes stay with the controls that
own them. The recipe editor uses that layout only in Settings, not when embedded in Add host.

enforced_by: review

### R-80DKA: Where the recipe editor puts focus

The editor's Add host mount focuses Name; its Settings mount aligns the editor's top, including Back, to the existing
body's top and focuses its heading without a second native scroll.

enforced_by: test:recipe_editor_tests.rs::the_editor_opens_at_its_top_from_a_scrolled_list,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::new_recipe_opens_the_editor_with_focus_in_name_and_pins_its_answers

### R-JS8ZS: Deferred focus never redirects typing

Deferred focus captures the mounted editor and never targets a later replacement. Both focus and scroll yield when a
usable editor field or modal control already owns focus, so opening cannot redirect typing that began before its
animation frame.

enforced_by: review

### R-ZHDR3: Checkout fields save against the base they showed

Beyond R-C4076: The checkout folder and post-clone command fields use the same draft text binding (`checkout_field.rs`).
The binding keeps the raw base from the last shown read, including the difference between an unset command and an
explicit empty one. Both Save and Use default send that base to the helm.

enforced_by: test:tests.rs::the_folder_saves_an_edited_draft_trimmed_and_reads_it_back,
test:tests.rs::a_stale_post_clone_save_waits_for_a_fresh_base_before_editing_again

### R-8YPQ2: A refused checkout save drops the edit

Beyond R-C4076: When the helm refuses the save, for any reason, the binding drops the user's edit and keeps the helm's
reason visible. Checkout controls stay read-only until the setting has been loaded again.

enforced_by: test:tests.rs::a_refused_folder_discards_its_draft_and_keeps_the_reason_across_sections,
test:tests.rs::checkouts_reads_its_routes_once_and_stays_locked_until_they_answer

### R-8WHZV: How agent trust and its hint dismissal save

Common ground: the trust switches are helm configuration behind their own routes. Whether a hint was dismissed is a
field of the pushed preference row, which the session pane's hint band reads too, so the dismissal switches are ordinary
Settings switches.

open-question: I0382.6: "UI saves use the configuration ordering funnel; dismissal uses the per-field preference queue
and overlays a still-pending dismissal on fresh reads." The code today files a trust save, and a Don't show again from
the hint band, through the operation store under the preference row's key, which admits one request per key: either is
refused while another preference save is in flight, and the other way round; and only the stored dismissal shows, never
a pending one (`agent_trust.rs` and `crates/gui/farhelm-gui/src/session_pane/trust_band.rs` module docs). Which is
intended is for the maintainer; no other rule takes the code's side.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::the_band_follows_only_the_stored_dismissal, review

### R-6Z0H7: One Tensorlake account context for both key forms

Beyond R-1TKV9: The Settings dialog owns one Tensorlake account context above both mounted panels (Credentials and
Tensorlake; `tensorlake_key.rs`). The key editors share only acknowledged metadata, key and test discovery revisions,
and the serialization of key requests. Each editor's secret draft and its outcomes stay local to that editor.

enforced_by: test:tensorlake_tests.rs::a_save_in_either_key_form_shows_in_both_and_each_keeps_its_own_typed_key

### R-PEX44: A credential editor waits for its answer

A credential editor waits for the helm's answer to its accepted save or Delete (`credentials.rs`). Back and Cancel are
unavailable until the helm answers.

Why: So the reply always reaches the editor that sent it.

enforced_by: test:credential_tests.rs::back_and_cancel_wait_for_a_save_or_delete

### R-0SXH8: A credential Delete outlives the dialog

A close of the Settings dialog waits for a credential Delete that is still out. A Delete that outlives the dialog (its
window closing) finishes without its view, and its late reply touches no state of the closed view.

enforced_by: test:credential_tests.rs::a_close_waits_for_a_credential_delete

### R-EDHH3: A chosen Codex login file is staged

A native file selection stages the Codex credential draft outside the text input (`credentials/editor.rs`). The editor
presents the file's basename and the shared credential check's result. Save submits the staged text. Clear, an agent
change, or a submission cancels an outstanding file read, and an edit to the paste box takes precedence over the read.

enforced_by: test:credential_tests.rs::a_chosen_codex_login_is_hidden_and_saved_only_on_submit,
test:credential_tests.rs::close_save_cannot_send_a_later_codex_file

### R-FJKDA: A catalog read refreshes an open editor without its secret

Beyond R-CQFT2: Each catalog read's answer refreshes an open credential editor's use metadata (which recipes use it)
without touching its unsaved secret draft. The helm pushes neither credentials nor recipes over the UI channel, so a
change made elsewhere while the section stays shown arrives with the next read.

enforced_by: test:credential_tests.rs::an_open_editor_follows_a_fresh_read_and_keeps_its_secret

### R-KC8WE: One account read after a refused Create SSH key

Beyond R-T4BR0 (a generation still running at the reply bound answers 504 and asks for Create SSH key again): Settings
reads the account once after such a refusal and does not poll for the key.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::a_refused_create_reads_the_account_once_and_a_second_create_shows_the_key

### R-KB023: Only the newest read round is shown

enforced_by: test:tensorlake_sandbox_tests.rs::a_superseded_read_can_retire_a_cached_discovery

### R-PWD01: A key change empties the list at once

A Clear or a replacement of the key, from either key form (Tensorlake or Credentials), ends the round, closes any open
Delete confirmation, and empties both lists, the list's errors and the checked time at once, before any read answers.
That holds also when the save's done answer cannot be decoded: the account then forgets its settings and reads them
again, and the list reads afresh once that read says a key is saved.

enforced_by: test:tensorlake_sandbox_tests.rs::a_key_replaced_in_credentials_retires_the_question_and_the_old_rows,
test:tensorlake_sandbox_tests.rs::a_key_replaced_in_tensorlake_retires_the_question_and_ignores_the_old_read,
test:tensorlake_sandbox_tests.rs::an_unreadable_key_save_answer_retires_the_question_and_reads_again

### R-B0TBS: A Delete from a replaced key leaves the new list alone

A Delete still out keeps the list busy until it answers, and its answer, refusal or success, neither changes the new
key's list nor reads it again.

enforced_by: test:tensorlake_sandbox_tests.rs::a_delete_answered_after_the_key_changed_leaves_the_new_list_alone

### R-9YM7E: An ID in cleanup leaves the remembered discovery

Beyond R-XAR5F: Any ID in cleanup is removed from the remembered discovery so it cannot return when cleanup finishes
during an outage. An older reply for the same key can supply that evidence while the newest round is still out.

enforced_by: test:tensorlake_sandbox_tests.rs::discovery_failure_keeps_discoveries_and_reconciles_cleanup

### R-A80CF: A failed discovery keeps the rows

Beyond R-XAR5F: If discovery fails, the list shows the reason above the remembered rows and applies the new cleanup
snapshot without advancing the checked time. A transport failure supplies neither snapshot and leaves the visible rows
in place.

enforced_by: test:tensorlake_sandbox_tests.rs::discovery_failure_keeps_discoveries_and_reconciles_cleanup,
test:tensorlake_sandbox_tests.rs::a_failed_read_keeps_the_rows_and_a_refresh_recovers

### R-ZJPRB: A successful Delete removes its ID before refreshing

enforced_by: test:tensorlake_sandbox_tests.rs::delete_asks_sends_the_sandbox_and_reads_the_list_again

### R-PCV5R: The leftover-sandbox list is read only when its answer can have changed

The list (`tensorlake_sandboxes.rs`) is read:

- when the opening's account first says a key is saved;
- on Refresh;
- after a key Save in this opening;
- after every answer to a Delete asked under the current key;
- when the pushed hosts list gains or loses a Tensorlake host.

No other fleet change reads it.

Why: A rejected key is never resent on unrelated notices.

enforced_by: test:tensorlake_sandbox_tests.rs::only_a_tensorlake_host_coming_or_going_reads_the_list_again,
test:tensorlake_sandbox_tests.rs::a_saved_key_reads_the_list_which_says_when_it_found_none, review
