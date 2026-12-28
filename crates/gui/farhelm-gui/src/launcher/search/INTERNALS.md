# Launcher search: internals

Rules for changing the launcher's Command field and search results pane. The footer and the Command tab's declared agent
type are in the parent's `INTERNALS.md`.

## Summary

**Command field and pane**

- R-S6TPM: Query notices and refusals have their own bounded scrolling area by the command field, visible at any form
  scroll position.
- R-DTNEW: The pane's keyboard highlight follows the setup or template identity without taking focus from the editor,
  and picks resolve that identity again at dispatch.
- R-KSDXN: A stale-choice refusal clears the highlight and closes results with the query intact, so its warning shows
  below the field.
- R-HVQ8T: Held-field reasons come from the same rules as template application, including the no-op treatment of equal
  held values.

## Rules

### R-S6TPM: Query notices have their own area

enforced_by: review

### R-DTNEW: The pane's highlight follows identity

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::focus_follows_the_setup_when_the_rows_change,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_custom_agent_rename_keeps_its_search_highlight, review

### R-KSDXN: A stale choice keeps the query

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::clicking_a_withdrawn_empty_pane_recent_warns

### R-HVQ8T: Held-field reasons

A held-field reason says why a held field cannot change.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::restart_with_refuses_a_held_field_and_says_why, review
