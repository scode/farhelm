# Launcher search: internals

Rules for changing the launcher's Command field, search results pane, and Command tab.

## Summary

**Command field and pane**

- R-RJ347: The launcher's command field is the dialog frame's control heading; its rocket and Return hint share the
  input's focus outline and send clicks to its editor, and Close stays aligned to the input.
- R-S6TPM: Query notices and refusals have their own bounded scrolling area by the command field, visible at any form
  scroll position.
- R-SSYB3: At a wide size the launcher has two independently scrolling regions, the command pane painting the narrow
  popover's grouped search rows; narrow windows keep the popover.
- R-DTNEW: The pane's keyboard highlight follows the setup or template identity without taking focus from the editor,
  and picks resolve that identity again at dispatch.
- R-KSDXN: A stale-choice refusal clears the highlight and closes results with the query intact, so its warning shows
  below the field.
- R-N11WK: Tab, Escape and outside clicks first clear the highlight or close results before the dialog handles
  dismissal; repeats of an Escape that cleared the empty pane's highlight keep the form open.
- R-HVQ8T: Held-field reasons come from the same rules as template application, including the no-op treatment of equal
  held values.
- R-GCKJP: The form remembers the last applied template or setup across hand edits; Reset clears that mark and
  permission Undo restores the earlier one.
- R-84YN8: The launcher footer keeps its own bounded notices and names the launch target through the main action's
  accessible name.

**Command tab**

- R-NTGC2: Of the built-in agent types, the Command tab's declared agent type offers only those a command launch may
  declare: no shell (R-8TXJ4) and no directly integrated agent (R-YHNGN); None, Custom and registered custom agents stay
  (R-XR5J9).

## Rules

### R-RJ347: The command field in the frame heading

Mode guidance can wrap beneath that row.

enforced_by: review

### R-S6TPM: Query notices have their own area

enforced_by: review

### R-SSYB3: The wide command pane

The wide layout is `DialogFrame` with two scrolling regions; the pane uses the search's default row and ordering, and
its empty state reads the ordinary history filter and template catalog. Narrow windows use the existing popover and
field anchor.

enforced_by: review

### R-DTNEW: The pane's highlight follows identity

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::focus_follows_the_setup_when_the_rows_change,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_custom_agent_rename_keeps_its_search_highlight, review

### R-KSDXN: A stale choice keeps the query

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::clicking_a_withdrawn_empty_pane_recent_warns

### R-N11WK: Dismissal order in the command pane

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_held_escape_clears_the_template_highlight_without_closing_the_launcher,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_held_escape_closes_inline_results_without_discarding_the_launcher,
review

### R-HVQ8T: Held-field reasons

A held-field reason says why a held field cannot change.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::restart_with_refuses_a_held_field_and_says_why, review

### R-GCKJP: The applied-template mark

The mark records an applied template with its edits, or the setup that filled the form.

enforced_by: review

### R-84YN8: The footer

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_launch_action_names_its_target_without_a_footer_summary,
review

### R-NTGC2: The declared agent type offers only declarable types

For the built-in types, the list asks `LaunchHarness::declarable_by_command`, the same answer the create and template
refusals use.

Why: a create declaring any other type is refused, so offering one would only lead to a refusal after Launch.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_commands_agent_type_offers_only_declarable_types
