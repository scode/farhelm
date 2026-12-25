# Settings Tensorlake: internals

Rules for changing the Tensorlake key account context, SSH key generation retry behavior, and leftover-sandbox list.

## Summary

**Tensorlake key and SSH key**

- R-6Z0H7: Settings holds one Tensorlake account context for both key forms; the forms share only acknowledged metadata,
  counts of key changes and account answers, request serialization and whether a key check or its question is open,
  never drafts or outcomes, and a form stops showing an outcome once the other form changes the key.
- R-KC8WE: After Create SSH key is refused because a generation is still running (R-T4BR0), Settings reads the account
  once and does not poll for the key.

**Leftover sandboxes**

- R-KB023: Each leftover-sandbox list read is a round, and only the newest round's answer is shown.
- R-PWD01: Clearing or replacing the Tensorlake key from either form ends the round, closes any Delete confirmation and
  empties the list at once (undecodable save answers in detail).
- R-B0TBS: A Delete still out keeps the leftover-sandbox list busy; if the key changed meanwhile, its answer changes
  nothing in the new key's list and only has it read once more while a key is saved.
- R-9YM7E: An ID in cleanup is removed from the remembered discovery so it cannot reappear after cleanup finishes during
  an outage.
- R-A80CF: A failed discovery shows its reason above the remembered rows and applies the cleanup snapshot without
  advancing the checked time; a transport failure leaves the visible rows in place.
- R-ZJPRB: A successful leftover-sandbox Delete removes its ID from both lists before refreshing.
- R-PCV5R: The leftover-sandbox list is read only when its answer can have changed, never on a timer (occasions in
  detail).

## Rules

### R-6Z0H7: One Tensorlake account context for both key forms

Beyond R-1TKV9: The Settings dialog owns one Tensorlake account context above both mounted panels (Credentials and
Tensorlake; `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs`). The key editors share only acknowledged metadata,
the counts of key changes and of account answers, the serialization of key requests, and whether a key check or its
question is open. A Test moves neither count (R-R2Y93). Each editor's secret draft and its outcomes stay local to that
editor. An outcome is shown only until the saved key changes: a done Save or Clear in the other form retires it.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::a_save_in_either_key_form_shows_in_both_and_each_keeps_its_own_typed_key,
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::a_key_changed_in_the_other_form_retires_a_tests_result,
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::a_test_in_one_key_form_holds_the_other_forms_key_work,
test:crates/gui/farhelm-gui/src/settings/tensorlake_key_tests.rs::the_other_key_form_waits_for_the_check_and_its_question

### R-KC8WE: One account read after a refused Create SSH key

Beyond R-T4BR0 (a generation still running at the reply bound answers 504 and asks for Create SSH key again): Settings
reads the account once after such a refusal and does not poll for the key.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::a_refused_create_reads_the_account_once_and_a_second_create_shows_the_key

### R-KB023: Only the newest read round is shown

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_superseded_read_can_retire_a_cached_discovery,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::an_older_sandbox_list_never_replaces_a_newer_one

### R-PWD01: A key change empties the list at once

A Clear or a replacement of the key, from either key form (Tensorlake or Credentials), ends the round, closes any open
Delete confirmation, and empties both lists, the list's errors and the checked time at once, before any read answers.
That holds also when the save's done answer cannot be decoded: the account then forgets its settings and reads them
again, and the list reads afresh once that read says a key is saved.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_key_replaced_in_credentials_retires_the_question_and_the_old_rows,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_key_replaced_in_tensorlake_retires_the_question_and_ignores_the_old_read,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::an_unreadable_key_save_answer_retires_the_question_and_reads_again

### R-B0TBS: A Delete from a replaced key only rereads the new list

A Delete still out keeps the list busy until it answers. If the key changed meanwhile, its answer, refusal or success,
changes nothing in the new key's list and shows no words there. The list is then read once more if a key is saved.

Why: the Delete and the list reads run beside each other, so the read that the key change started may have been answered
before the Delete finished.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_delete_answered_after_the_key_changed_only_rereads_the_new_list

### R-9YM7E: An ID in cleanup leaves the remembered discovery

Beyond R-XAR5F: Any ID in cleanup is removed from the remembered discovery so it cannot return when cleanup finishes
during an outage. An older reply for the same key can supply that evidence while the newest round is still out.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::discovery_failure_keeps_discoveries_and_reconciles_cleanup

### R-A80CF: A failed discovery keeps the rows

Beyond R-XAR5F: If discovery fails, the list shows the reason above the remembered rows and applies the new cleanup
snapshot without advancing the checked time. A transport failure supplies neither snapshot and leaves the visible rows
in place.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::discovery_failure_keeps_discoveries_and_reconciles_cleanup,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_failed_read_keeps_the_rows_and_a_refresh_recovers

### R-ZJPRB: A successful Delete removes its ID before refreshing

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::delete_asks_sends_the_sandbox_and_reads_the_list_again

### R-PCV5R: The leftover-sandbox list is read only when its answer can have changed

The list (`crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs`) is read:

- when the opening's account first says a key is saved;
- on Refresh;
- after a key Save in this opening;
- after every answer to a Delete, while a key is saved (R-B0TBS);
- when the pushed hosts list gains or loses a Tensorlake host.

No other fleet change reads it.

Why: A rejected key is never resent on unrelated notices.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::only_a_tensorlake_host_coming_or_going_reads_the_list_again,
test:crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs::a_saved_key_reads_the_list_which_says_when_it_found_none,
review
