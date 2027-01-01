# Settings: internals

Rules for changing the Settings dialog shell: how its forms save and how a close waits for them, footers and layout,
checkout fields, agent trust, the Tensorlake key both key forms share, and what changing that key does to the
leftover-sandbox list (each read of that list is a round, R-KB023 in `tensorlake/`). Section-specific internals live in
`recipes/`, `credentials/` and `tensorlake/`.

## Summary

**Closing Settings**

- R-4ZHP5: Closing Settings checks every loaded draft and runs each form's Save in sequence, waiting for each; a refusal
  stops the sequence and keeps Settings open. Reveal the affected form only if the user waited, otherwise report the
  problem in place even during search (R-MBG7X). During a page or closing SaveLoop, eligible editor Save buttons stay
  busy and the recipe leave question disables Save. Check the live loop on activation, even before redraw.
- R-4EZSC: A close asked while a form's save, Test, Clear or editor Delete (except a recipe's Delete and clearing a
  host's cached repositories, R-NR1D5), a switch's save or the close's own save sequence is out waits instead of asking,
  and resumes only after the form's follow-up updates.
- R-5QYXT: Settings switches record a refusal when it arrives; only the operation store's notification resumes a waiting
  close for a preference save no Settings form owns.
- R-FCTN5: A refusal met while waiting to close, a Tensorlake key question or an unseen credential delivery report keeps
  Settings open. Only if the user waited, show the page with the refusal, question or missed-host lines in view and
  reveal any recipe tunnel field that failed validation (R-NR1D5, R-MBG7X, R-Q5RRJ). Revealing missed hosts on close
  moves no focus into the page.
- R-1VRAE: Closing Settings waits for the spare row's save; the shared synchronous configuration-save fence makes a save
  that outlives the dialog finish before a reopened read can seed another edit.
- R-82HQS: Closing Settings waits for an outstanding ntfy save or test; one that outlives the dialog is not retracted,
  and component state updates only while mounted.
- R-0SXH8: Closing Settings waits for a credential Delete still out; a Delete that outlives the dialog finishes without
  its view, and a late reply changes no retired view state.

**Export & import**

- R-YBFYG: The Export & import page owns its export and inspection tasks, but the waits for the Save and Open panels
  outlive the page, so a choice made after it closes does nothing and posts a notice; the operation store runs the
  import on the import key and owns its wait, freeing the key when the request ends even if the page goes; an import
  that may have committed resets every other lazily made section and the shared choices that save at once. Before
  closing the question in that case, clear settled results on all recipe keys even if the page has gone. Leave pending
  work and other keys alone. Cancellation and definite refusal clear no recipe results.

**Footers and layout**

- R-A0269: The shown recipe or credential editor's actions sit in the dialog footer, refusals and progress pinned just
  above.
- R-2JC9M: A page's footer Save and Discard (custom agent pages included) act only on that page and the draft versions
  they were shown offering, with per-page element ids (Delete included) so a press held across a page change cannot hit
  the next page's buttons.
- R-6EQWQ: A page Save refused while the user stayed shows its page with the refusal in view and moves no focus. After
  the user moved on it leaves page, search and focus alone unless a close shows it. A clean form's refusal or a delivery
  report marks its sidebar section until seen (R-JTP60). Search also points to unseen deliveries. Choosing the marked
  section reveals the problem. Close shows clean refusals first and unseen deliveries once drafts are settled (Discard
  and Save in detail).
- R-JT9J7: Settings pages hold their own card bodies so rows, pending questions and outcomes stay with their controls;
  the recipe editor uses that layout only in Settings.

**Checkouts and agent trust**

- R-ZHDR3: The checkout folder and post-clone command fields share one text binding that sends the raw base from the
  last shown read with Save and Use default.
- R-8YPQ2: On refusal the checkout binding keeps the edit and reason, stays read-only until reload succeeds and guards
  replacement of a changed value as in R-C4076.
- R-4ARKZ: Clears of a host's cached repositories run independently of ordered preference and host saves, hold their
  button busy, keep pending state and outcomes across section switches, and are forgotten when Settings closes or on a
  configuration import that may have committed or a UI-session reset. Keep the busy button focusable. If the focused
  button disappears or becomes disabled, prefer Settings search for recovery. Each status names the host for assistive
  technology.
- R-8WHZV: Codex (Farhelm) links to the shared folder trust switch on the Codex page. Both pages warn that Codex
  (Farhelm) can save trust even with the switch off (R-ZED3J). The Codex hint is terminal-only. Trust and dismissal
  saves share the preference row's operation key and refuse a concurrent save. Settings and the hint band read
  dismissals from the pushed row. Only the band's own Don't show again hides it before the save succeeds. Claude
  (Farhelm) links to the shared folder trust switch and the separate enablement switch on Claude Code.

**Tensorlake key and leftover-sandbox list**

- R-6Z0H7: Settings holds one Tensorlake account context for both key forms; the forms share only acknowledged metadata,
  counts of key changes and account answers, request serialization and whether a key check or a key question is open,
  never drafts or outcomes, and a form stops showing an outcome once the other form changes the key.
- R-PWD01: Clearing or replacing the Tensorlake key from either form ends the round, closes any Delete confirmation and
  empties the list at once (undecodable save answers in detail).

## Rules

### R-4ZHP5: Closing saves every loaded draft in sequence

Settings checks every loaded draft when asked to close and runs each form's own Save in sequence, waiting for its
completion before sending the next. A refusal stops the sequence and keeps Settings open. Apply R-MBG7X to every stop
and skipped changed draft, including a form held by Test or Clear. Use the latest close press across the whole sequence.

Only the loop may start an editor save while it runs. The footer and leave question can still show the previous frame
when the loop starts, so their handlers must check the dialog again. This leaves no independent editor save to join
midway through the sequence. PendingClose still waits for work that started before Close (R-4EZSC).

enforced_by: test:tests.rs::close_save_stops_at_the_first_failure_and_shows_that_page,
test:credential_tests.rs::credential_save_waits_for_a_page_save,
test:recipe_leave_tests.rs::recipe_save_and_leave_wait_for_a_page_save,
test:tests.rs::custom_agent_save_waits_for_a_page_save,
test:credential_tests.rs::missed_hosts_from_a_close_waiting_on_the_editors_save_stay_in_view,
test:tests.rs::a_refused_closing_save_leaves_typing_in_checkouts,
test:tests.rs::a_closing_ntfy_refusal_is_visible_during_search,
test:tests.rs::close_save_leaves_unlisted_forms_and_later_versions_unsaved,
test:tests.rs::a_closing_save_leaves_a_test_running_in_notifications,
test:tensorlake_tests.rs::a_key_clear_blocks_the_closing_save_without_interrupting_search,
test:tests.rs::saving_add_does_not_switch_pages_behind_search,
test:credential_tests.rs::a_later_credential_save_leaves_focus_in_search,
test:recipe_leave_tests.rs::a_later_recipe_save_leaves_focus_in_search,
test:tests.rs::one_checkout_save_writes_both_changed_fields_in_order

### R-4EZSC: A close waits for work in flight

A close asked while a form's save, Test, Clear or editor Delete, a switch's save or that save sequence is out waits
instead of asking. A recipe's Delete and clearing a host's cached repositories are the exceptions. They carry on by
themselves and hold no close (R-NR1D5). A form's own completion resumes it, after the form's follow-up updates, so the
resumed close never sees a form between its reply and that follow-up.

enforced_by: test:tests.rs::a_folder_save_in_flight_holds_settings_open_until_done,
test:tests.rs::discard_waits_for_an_independent_preference_save_and_asks_again,
test:checkouts.rs::clear_cache_refuses_import_but_allows_close,
test:tensorlake_tests.rs::a_close_waits_for_the_switch_and_a_test_on_a_clean_key_form,
test:recipe_leave_tests.rs::a_close_while_the_save_is_out_waits_for_it,
test:recipe_leave_tests.rs::a_close_while_the_delete_is_out_closes_at_once

### R-YBFYG: The Export & import page's work

The page (`transfer.rs`) owns the task of an export or an inspection, so a reset drops it. The system can leave a Save
or Open panel on screen and usable after a reset, so an app-wide owner in `transfer.rs` holds that wait. This is an
exception to R-6HJWY, R-PFA82 and R-F8C4B. The wait is outside the UI session's operation store, which a reset retires,
and it holds no helm state. When the panel is answered and its page has gone, a chosen path or a panel error sends
nothing and posts a notice (R-5YFKT), and a cancel says nothing. Settings cannot close throughout either transfer
(R-5YFKT), including during import, whose question stays up until the helm answers. The import goes through the helm
client's file transfers, not a helm command, yet the operation store runs it (`Operations::run`) on
`OpKey::config_import()` as `Work::ImportConfig` for as long as it is out, which is what makes the launcher refuse a
launch meanwhile (R-0762X). The store, not the page, owns its waiting task, so the key is freed when the request ends
even if the page goes first. An import that succeeded, or whose answer leaves it unknown whether the helm committed it
(a lost connection, a server error), drops the dialog's lazily made sections with their drafts, failure lines and
refused presses (`SettingsDialog::configuration_replaced`) and closes the question; a refusal the helm gives before
changing anything keeps them and the question. The same reset starts the drafts of the shared choices that save at once
(the switches, idle auto-suspend, Appearance and the Terminal link choice) anew, so no failure line from before the
import stays beside an imported value. This device's own App switch is not part of an import and stays. Apply the recipe
reset in R-5YFKT before closing the question, independently of the page's lifetime. Include names absent from the
catalog, since an import can bring them back. Keep pending work and results on other keys. What the bundle reports and
every local path reach the screen only as host text (R-07RYQ).

enforced_by: test:transfer_tests.rs::a_successful_import_makes_other_sections_read_again,
test:transfer_tests.rs::a_queued_recipe_delete_refuses_import_after_reopening_settings,
test:transfer_tests.rs::possible_replacement_forgets_only_settled_recipe_results,
test:transfer_tests.rs::abandoning_an_import_keeps_the_recipe_refusal,
test:transfer_tests.rs::an_import_clears_the_always_update_failure_after_settings_is_gone,
test:transfer_tests.rs::a_successful_import_takes_earlier_choice_failures_away,
test:transfer_tests.rs::bundle_metadata_and_blocker_names_reach_the_question_escaped,
test:transfer_tests.rs::the_inspected_files_name_is_escaped_and_a_refused_inspection_says_why,
test:transfer_tests.rs::an_import_is_refused_during_a_launch_and_refuses_launches_while_it_runs,
test:transfer_tests.rs::the_import_key_is_released_when_the_request_ends_even_without_the_page,
test:transfer_tests.rs::a_refusal_before_any_change_keeps_drafts_and_records_the_reason,
test:transfer_tests.rs::an_import_keeps_settings_modal_through_replacement,
test:transfer_tests.rs::a_choice_made_after_a_reset_does_nothing_and_says_so,
test:transfer_tests.rs::a_late_answer_after_reset_leaves_new_settings_alone,
test:transfer_tests.rs::an_old_panels_answer_leaves_a_new_opening_of_settings_alone,
test:transfer_tests.rs::a_transfer_that_goes_ahead_takes_down_an_old_panels_notice,
test:transfer_tests.rs::a_panel_error_after_the_page_has_gone_says_so

### R-5QYXT: Switch refusals and unowned preference saves

The dialog's switches record a refusal as soon as it arrives, so either their own completion or the operation store's
notification may resume the close; only the store's notification can resume it for any preference-row save that no
Settings form owns.

enforced_by: test:tests.rs::a_close_waits_for_a_preference_save_no_settings_form_owns,
test:tests.rs::a_refused_switch_save_keeps_a_waiting_close_open_on_its_page

### R-FCTN5: A refusal met while closing keeps Settings open

Only when the user waited, apply the following page and scroll choices. Scroll to the refusal that stopped the close,
even if the page already shows another error. Reveal a refused switch, the Terminal link choice, the Voice shortcut or
microphone choice, or the Hosts idle auto-suspend picker with its failure line under it. A form whose words sit in the
page (the file types list, the Voice preamble, a checkout field, a Tensorlake key) has its field revealed. ntfy's
refusal and a failed Send test take the page's bottom. The recipe, credential and custom agent editors pin their
refusals by the footer. They scroll only to reveal a recipe tunnel field whose validation stopped the close (R-Q5RRJ).
Any close revealing missed hosts moves no focus into the page, where revealing a control could scroll the missed-host
lines at the overview's top away. Focus stays where it was, or goes to the footer's Close when it was in the closing
editor or on a departing page, unless the user moved on since the close's latest press (R-8E0C9). That can be the Close
or Escape that asked, the question's Save, or a Close or Escape pressed again while it waits.

enforced_by: test:recipe_leave_tests.rs::a_closing_save_reveals_the_invalid_recipe_tunnel_field,
test:recipe_leave_tests.rs::a_closing_save_reports_a_bad_recipe_tunnel_without_interrupting_search,
test:credential_tests.rs::missed_hosts_reported_while_closing_keep_settings_on_the_overview,
test:credential_tests.rs::unseen_delivery_survives_a_section_switch_until_escape,
test:credential_tests.rs::missed_hosts_do_not_interrupt_search,
test:tensorlake_key_tests.rs::a_later_key_question_leaves_focus_in_search,
test:tests.rs::a_second_close_renews_the_request_to_see_a_refusal,
test:tests.rs::a_click_without_a_focus_change_still_counts_during_a_closing_save,
test:credential_tests.rs::missed_hosts_from_a_close_stay_in_view_in_a_short_window,
test:credential_tests.rs::missed_hosts_from_escape_in_the_secret_field_stay_in_view,
test:credential_tests.rs::missed_hosts_from_a_close_waiting_on_the_editors_save_stay_in_view,
test:credential_tests.rs::missed_hosts_stay_in_view_when_escape_is_pressed_again_while_the_close_saves,
test:credential_tests.rs::a_closing_save_that_missed_hosts_leaves_focus_to_recovery_once_the_user_moved_on,
test:credential_tests.rs::missed_hosts_from_the_questions_save_leave_focus_to_recovery_once_the_user_moved_on,
test:tensorlake_key_tests.rs::a_close_waits_for_the_check_and_stops_at_its_question,
test:tests.rs::a_refused_switch_stays_visible_after_focus_leaves_the_departing_page,
test:tests.rs::send_test_sends_nothing_of_the_form_and_reports_how_it_went,
test:tests.rs::a_refused_switch_mid_page_is_scrolled_into_view_when_it_stops_a_close,
test:tests.rs::a_refused_link_choice_is_scrolled_into_view_when_it_stops_a_close,
test:tests.rs::idle_auto_suspend_refusal_reveals_the_restored_custom_duration,
test:tests.rs::a_refused_checkout_command_is_scrolled_into_view_when_it_stops_a_close,
test:tests.rs::a_close_waiting_on_a_refused_page_save_still_shows_it,
test:tests.rs::a_waiting_close_shows_the_refused_sounds_switch_not_an_older_ntfy_error,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::a_closing_save_stops_at_the_key_question, review

### R-1VRAE: Closing waits for the spare row's save

A save outlives the dialog when its window closes. No preference, host override or CLI setting is involved in this
switch.

enforced_by: test:tests.rs::the_spare_switch_saves_through_its_route_and_a_refusal_restores_it, review

### R-82HQS: Closing waits for an ntfy save or test

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::a_close_waits_for_a_test_on_a_clean_ntfy_form, review

### R-0SXH8: A credential Delete outlives the dialog

A close of the Settings dialog waits for a credential Delete that is still out. A Delete that outlives the dialog (its
window closing) finishes without its view, and its late reply touches no state of the closed view.

enforced_by: test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_close_waits_for_a_credential_delete

### R-A0269: Editor actions sit in the dialog footer

enforced_by: test:recipe_editor_tests.rs::tab_from_the_editors_fields_reaches_its_pinned_cancel_then_save

### R-2JC9M: Footer buttons act only on their own page

A page's own footer Save and Discard—including custom agent editor pages—act only on the page and the draft versions
they were drawn offering, once the window has presented them (the shared action frame), and their element ids (including
custom agent Delete) name the page or registration, so a pointer press held across a page change cannot finish on the
next page's buttons. A recipe's, custom agent's or credential's inline Delete question can replace that footer row.

enforced_by: test:tests.rs::a_press_held_across_a_page_change_saves_nothing,
test:tests.rs::a_footer_drawn_but_not_yet_shown_takes_no_press,
test:tests.rs::a_press_held_across_custom_agent_pages_saves_and_discards_nothing,
test:tests.rs::a_custom_agent_footer_drawn_but_not_yet_shown_takes_no_press,
test:credential_tests.rs::deleting_a_credential_asks_first_even_with_confirmations_skipped

### R-6EQWQ: A refused page Save does not pull the user back

Beyond R-V4P1S: moving on is judged from the press of that Save (R-8E0C9). With no input since, the refused form's page
is shown and scrolled to the refusal as in R-FCTN5, without moving focus. For a page Save, which page a refusal that
stops a close shows is in R-MBG7X and R-FCTN5, and a close that waited for the page Save shows its refusal too.

A form with unsaved changes has its dot. A refusal can still leave no unsaved change, for example when the reloaded
checkout value matches the typed text (R-8YPQ2). Without a mark, Settings could close with that failure unseen
(R-0GZCQ). When the form kept no unsaved edit and the page is not on screen, the page's row in the section list is
therefore marked until the page is drawn, and a close asked before then shows the page instead of closing. Choosing the
marked section scrolls to the refusal the same way. A search result still reveals its own control (R-2KR14). The mark
alone is not enough: a search lists only matching sections (R-JTDBW) and can hide it. The stopped close scrolls to the
refusal like R-FCTN5, and comes before the question about unsaved edits. Discard and a closing Save check for it again,
since a checkout reload can turn the form clean under the question (R-NS0X3, R-MBG7X). A page covered by search results
is not on screen. For a Save from either the page or the close question, drawing the page or importing a configuration
takes the refusal mark away.

For a saved credential that missed hosts (R-JTP60), mark Credentials with an amber !. The accessible name and hover help
describe a delivery warning. If a refusal also applies, keep the red ! and describe both. Choosing the row reveals the
refusal first, otherwise the top of the overview. Search points to the report below any other close outcome without
replacing it or taking focus. Only an overview drawn without an editor or dialog covering it, outside Search and with no
page or closing Save running and no close waiting for work, counts as seen. Clearing the report or replacing the
configuration clears the mark too. The report yields to unsaved edits before holding Close once (R-NS0X3, R-MBG7X).

enforced_by: test:tests.rs::a_page_save_refused_after_moving_on_leaves_the_user_there_and_marks_its_row,
test:credential_tests.rs::search_points_to_an_unseen_delivery,
test:credential_tests.rs::a_close_question_covering_missed_hosts_does_not_count_as_seen,
test:credential_tests.rs::delivery_under_an_approval_dialog_stays_marked,
test:credential_tests.rs::discarding_a_refused_add_reveals_missed_hosts,
test:tests.rs::a_refusal_covered_by_search_results_marks_its_row_until_the_page_is_drawn,
test:tests.rs::a_page_save_refused_with_no_input_since_shows_its_page,
test:tests.rs::a_refused_ntfy_page_save_scrolls_only_if_the_user_waited,
test:tests.rs::a_marked_section_reveals_the_refusal_but_search_reveals_its_own_control,
test:tests.rs::a_close_waiting_on_a_refused_page_save_still_shows_it,
test:tests.rs::a_page_with_an_unsaved_edit_and_an_unseen_refusal_says_both,
test:tests.rs::a_close_shows_an_unseen_refusal_before_it_closes_or_asks,
test:tests.rs::a_refused_closing_save_leaves_search_hiding_its_page,
test:tests.rs::a_matching_reload_under_the_close_question_preserves_the_unseen_failure,
test:transfer_tests.rs::a_successful_import_takes_an_unseen_refusals_mark_away,
test:credential_tests.rs::missed_hosts_take_precedence_over_an_unseen_checkout_refusal,
test:credential_tests.rs::discard_drops_only_listed_drafts_before_showing_a_checkout_refusal

### R-JT9J7: Pages hold their own card bodies

Settings pages hold their own card bodies so a list's rows, pending questions and outcomes stay with the controls that
own them. The recipe editor uses that layout only in Settings, not when embedded in Add host.

enforced_by: review

### R-ZHDR3: Checkout fields save against the base they showed

Beyond R-C4076: The checkout folder and post-clone command fields use the same draft text binding (`checkout_field.rs`).
The binding keeps the raw base from the last shown read, including the difference between an unset command and an
explicit empty one. Both Save and Use default send that base to the helm.

enforced_by: test:tests.rs::the_folder_saves_an_edited_draft_trimmed_and_reads_it_back,
test:tests.rs::a_stale_post_clone_save_waits_for_a_fresh_base_before_editing_again

### R-8YPQ2: A refused checkout save keeps the edit

A refused save leaves the typed text in the field and the reason visible. A successful reload updates the raw comparison
base without replacing a touched draft. Until then even a failed read leaves the field read-only and prevents another
write (R-C4076).

enforced_by: test:tests.rs::a_refused_folder_keeps_its_draft_and_reason_across_sections,
test:tests.rs::checkouts_reads_its_routes_once_and_stays_locked_until_they_answer

### R-4ARKZ: Clearing cached repositories

If a host update or a clear's reply removes or disables the focused button, focus recovery prefers Settings search so a
second press can't clear another host (R-RW94D). Each status names the host for assistive technology.

These are keyless sends on the unordered lane, for which the operation store keeps neither a busy state nor a refusal
(R-8X47Y), so the dialog keeps both. Rows key their controls by host ID (R-SAMRN, R-ZQ9X6). The button stays busy and
focusable while clearing (R-7P3DR). An ordinary close does not wait (R-NR1D5), a finishing closing save keeps Settings
open (R-56SP9), and an import is refused meanwhile (R-818J3, R-YBFYG).

enforced_by: test:checkouts.rs::clear_cache_keeps_focus_and_exposes_partial_failure,
test:checkouts.rs::clear_cache_focus_survives_host_changes, test:checkouts.rs::a_clear_failure_outlives_its_host_row,
test:checkouts.rs::a_clear_failure_survives_an_unavailable_host_list,
test:checkouts.rs::clear_cache_refuses_import_but_allows_close,
test:checkouts.rs::clear_cache_started_during_a_closing_save_keeps_settings_open, review

### R-8WHZV: How agent trust and its hint dismissal save

Settings → Agents → Codex owns the switch for both terminal Codex and Codex (Farhelm). The Codex (Farhelm) page links to
the same switch and uses the search result's focus handoff while the read is pending. Only terminal Codex can show the
hint, so its dismissal stays specific to the terminal. Both pages explain that even with the switch off, Codex can save
trust for a project without a recorded choice before the first message (R-ZED3J).

The Claude (Farhelm) page uses the same focus handoff for folder trust and the separate Allow Claude (Farhelm)
preference (R-XAMK5).

The trust switches are helm configuration behind their own routes. Whether a hint was dismissed is a field of the pushed
preference row, which the session pane's hint band reads too, so the dismissal switches are ordinary Settings switches.

A trust save, and a Don't show again from the hint band, go through the operation store under the preference row's key,
which admits one request per key: either is refused with a "try again" reason while another preference save is in
flight, and the other way round; they do not queue. The hint band follows the stored dismissal, never the pending choice
of a Settings switch. Its own Don't show again hides it at once, while that save is out, and a refused save brings it
back (R-0G3BT; `agent_trust.rs` and `crates/gui/farhelm-gui/src/session_pane/trust_band.rs` module docs).

Why: the helm answers these saves within milliseconds, so a collision is rare enough that a refusal the user retries is
accepted instead of a queue.

enforced_by: test:tests.rs::codex_direct_links_to_the_one_folder_trust_switch,
test:tests.rs::claude_direct_requires_explicit_account_consent,
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::the_band_follows_only_the_stored_dismissal,
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::dont_show_again_stores_the_shared_dismissal, review

### R-6Z0H7: One Tensorlake account context for both key forms

Beyond R-1TKV9: The Settings dialog owns one Tensorlake account context above both mounted panels (Credentials and
Tensorlake; `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs`). The key editors share only acknowledged metadata,
the counts of key changes and of account answers, the serialization of key requests, and whether a key check or a key
question is open. A Test moves neither count (R-R2Y93). Each editor's secret draft and its outcomes stay local to that
editor. An outcome is shown only until the saved key changes: a done Save or Clear in the other form retires it.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::a_save_in_either_key_form_shows_in_both_and_each_keeps_its_own_typed_key,
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::a_key_changed_in_the_other_form_retires_a_tests_result,
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::a_test_in_one_key_form_holds_the_other_forms_key_work,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::the_other_key_form_waits_for_the_check_and_its_question

### R-PWD01: A key change empties the list at once

A Clear or a replacement of the key, from either key form (Tensorlake or Credentials), ends the round, closes any open
Delete confirmation, and empties both lists, the list's errors and the checked time at once, before any read answers.
That holds also when the save's done answer cannot be decoded: the account then forgets its settings and reads them
again, and the list reads afresh once that read says a key is saved.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_key_replaced_in_credentials_retires_the_question_and_the_old_rows,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_key_replaced_in_tensorlake_retires_the_question_and_ignores_the_old_read,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::an_unreadable_key_save_answer_retires_the_question_and_reads_again
