# Launcher model field: internals

Rules for changing the launcher's model field and dropdown.

## Summary

**Model field**

- R-CE2QH: The model field is a bounded combobox over the selected harness's catalog that can reveal other harnesses'
  rows suffixed with their harness, and accepts a custom ID only after an explicit harness choice.
- R-95K17: Enter applies an arrow-highlighted model row over the typed text, so a half-typed filter never becomes a
  custom ID.
- R-JE7NV: Model rows are not tab stops: Arrow and Enter reach them through the input's active descendant, and Tab
  leaves the field.
- R-KT8B8: Composer search lists older catalog matches under their own heading, still offers past-launch matches, and
  keeps headings out of the keyboard's option indices.

## Rules

### R-CE2QH: The model combobox

Beyond R-98DHP (picking another harness's model switches harness; custom IDs need an explicit harness), the list is the
selected harness's catalog filtered by the typed text, and the full list suffixes each foreign row with its harness.

Why: this keeps known ownership visible while preserving the custom-model contract without a separate disclosure.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::show_all_lists_every_agents_models_and_picking_one_switches_the_agent,
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::model_options_filter_and_keep_harness_defaults,
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::a_borrowed_catalog_is_offered_as_the_borrowers_own,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::antigravity_acp_offers_antigravitys_models_as_its_own

### R-95K17: Enter takes the highlighted model

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_model_list_filters_and_enter_picks_the_highlighted_row,
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::model_enter_target_distinguishes_navigation_and_draft_semantics

### R-JE7NV: Model rows are not tab stops

Why: blur closes the list, so a tabbable row would unmount under the keyboard and drop focus out of the surrounding
dialog.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::leaving_the_model_field_closes_its_list, review

### R-KT8B8: Older models in search

Headings use the existing suggestion-list label.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::older_model_search_groups_known_rows_and_keeps_past_launches,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_model_list_heading_keeps_older_rows_keyboard_selectable
