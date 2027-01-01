+++
kind = "harness"
scope = "Existing Cursor sessions, saved launch choices and refusals of new Cursor launches"
+++

# Existing Cursor sessions and saved choices

These rules cover sessions and templates that selected Cursor or declared it on a command. A command that runs
`cursor-agent` without declaring Cursor follows the ordinary command rules (R-Z3TQ4). R-XAP08 covers sessions that
started with a named conversation.

## Summary

- R-WQSFF: Farhelm no longer offers Cursor as an agent type or declaration (its `cursor` ID stays reserved), keeps
  existing sessions and saved choices readable without conversion, hides Cursor recents, and blocks saving or applying
  Cursor templates until repaired (detail).
- R-9BQA6: Cursor uses generic activity status and has no conversation tracking, automatic Resume, configuration
  editing, hooks or instruction injection.
- R-HPYP7: Existing sessions that selected or declared Cursor cannot use Restart, Restart with, plain Replace,
  `agent replace` without launch flags or a template, `agent clone` or `spawn --inherit-agent`. Clone and Replace with
  keep the saved launch editable and require changing or clearing the Cursor choice. An interrupted session offers
  Replace with. Retired containerized sessions still support only Delete (R-6BR2C).
- R-K14V2: Built-in Cursor and OpenCode agent launches have no stored resume command and get no Restart with; a saved
  command launch declaring Cursor may still hold a user-written resume command that stays editable in Clone and Replace
  with and is never run (R-HPYP7). Muse launches created before conversation tracking lack a stored resume command until
  recreated.

## Rules

### R-WQSFF: Saved Cursor choices and new launches

Farhelm no longer offers Cursor as an agent type or command declaration, and its `cursor` ID stays reserved. Existing
Cursor sessions and saved choices remain readable without conversion. Recent setups for Cursor are hidden, and templates
that select or declare it keep their bindings but cannot be saved or applied until the choice is changed or removed.
Recovery of previously accepted work is unchanged.

enforced_by: test:crates/farhelm-helm/src/custom_agents.rs::cursor_stays_reserved_but_is_not_advertised,
test:crates/farhelm-helm/src/store.rs::cursor_history_and_bindings_survive_a_helm_restart,
test:crates/farhelm-helm/src/templates.rs::saved_cursor_templates_stay_readable_until_repaired_or_deleted,
test:crates/farhelm-helm/src/agent_requests.rs::checkout_retry_recovers_the_accepted_cursor_launch_after_a_template_edit,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::retired_cursor_sessions_survive_adoption_without_permitting_new_launches,
review

### R-9BQA6: What Cursor does not integrate

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::helm_shaped_launches_get_the_restart_the_helm_composed_for,
test:crates/farhelm-helm/src/launches.rs::saved_cursor_launches_stay_generic_but_cannot_be_compiled_or_named, review

### R-HPYP7: What can be done with a Cursor session

enforced_by:
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::retired_cursor_sessions_survive_adoption_without_permitting_new_launches,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::cursor_recovery_requires_replace_with,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::cursor_bulk_replace_is_refused_even_when_confirmations_are_skipped,
review

### R-K14V2: No stored resume command

Without a stored resume command these built-in agent launches do not gain Restart with through the stored-resume-command
path. A saved command launch declaring Cursor may still retain a user-written resume command under the ordinary command
storage rules (R-FZ2CQ, R-2XND9); Clone and Replace with keep it editable, and Farhelm never runs it because Restart and
Restart with remain refused for Cursor declarations under R-HPYP7.

Accepted gap: Muse launches created before conversation tracking keep their missing resume command until recreated
(R-SWTV0).

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::helm_shaped_launches_get_the_restart_the_helm_composed_for,
test:crates/farhelm-helm/src/launches.rs::saved_cursor_launches_stay_generic_but_cannot_be_compiled_or_named,
test:crates/farhelm-helm/src/launches.rs::older_muse_launches_keep_named_start_without_backfilling_resume, review
