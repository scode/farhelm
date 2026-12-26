# Launcher model field: internals

Rules for changing the launcher's model field and dropdown.

## Summary

**Model field**

- R-CE2QH: The model field is a bounded combobox over the selected harness's catalog that can reveal other harnesses'
  rows suffixed with their harness, opens on focus and, while focused and closed, on a click, Up, Down or typing (which
  replaces the shown choice; detail), and accepts a custom ID only after an explicit harness choice.
- R-95K17: Enter applies an arrow-highlighted model row over the typed text, so a half-typed filter never becomes a
  custom ID.
- R-JE7NV: Model rows are not tab stops: they render as non-focusing `OptionRow`s in a floating popover (R-1A6DV,
  R-EC8PY) exposing accessible names and selected state while focus stays in the input, Arrow and Enter act on them, and
  Tab leaves the field (cross-layer active-descendant accepted gap in detail).
- R-0S9JG: The model list's arrow highlight stays on the row the user moved to, by what the row stands for, while the
  rows change under it (the catalog answering, say); a row that has left the list leaves nothing highlighted, never the
  row that took its place, and until the user moves or types again, the next Enter, or leaving the field after typing,
  applies nothing and says the choice is gone (R-QH32R, R-WHFSN), and an Enter after that message applies the typed
  text.

## Rules

### R-CE2QH: The model combobox

Beyond R-98DHP (picking another harness's model switches harness; custom IDs need an explicit harness), the list is the
selected harness's catalog filtered by the typed text, and the full list suffixes each foreign row with its harness. The
list opens when the field takes focus, and in a focused field with a closed list on a click, Up, Down or typing. After a
choice or Escape, text typed there replaces the shown choice instead of joining it. Opening the list by focus, a click,
Up or Down empties the field, unless it holds text not yet applied (R-BFTM7). A shown model id can still be edited in
place by first moving the caret with the keyboard. An id that holds invisible characters cannot, since its spelled-out
form must never be saved (R-3K9DF). The words "Harness default" never become part of a typed id.

Why: this keeps known ownership visible while preserving the custom-model contract without a separate disclosure.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::show_all_lists_every_agents_models_and_picking_one_switches_the_agent,
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::model_options_filter_and_keep_harness_defaults,
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::a_borrowed_catalog_is_offered_as_the_borrowers_own,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::antigravity_acp_offers_antigravitys_models_as_its_own,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::an_arrow_reopens_the_closed_list,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::typing_again_replaces_the_model_shown,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_spelled_out_id_never_becomes_part_of_a_typed_one,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_templates_model_shows_in_the_emptied_field

### R-95K17: Enter takes the highlighted model

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::the_model_list_filters_and_enter_picks_the_highlighted_row,
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::model_enter_target_distinguishes_navigation_and_draft_semantics

### R-JE7NV: Model rows are not tab stops

Model rows are drawn as non-focusing `OptionRow` elements inside a separate floating popover (R-1A6DV, R-EC8PY). Each
row exposes `Role::ListBoxOption`, its accessible name (including `" · Experimental"` when badged), and `aria_selected`,
while keyboard focus stays on the model input so Arrow and Enter act on the highlighted row and Tab leaves the field.

Why: blur closes the list, so a tabbable row would unmount under the keyboard and drop focus out of the surrounding
dialog.

Accepted gap: the model input does not wire an `active_descendant` accessibility relationship to the highlighted row.
Vendored GPUI's `A11yNodeBuilder` (`vendor/gpui/src/window/a11y.rs`) honors `active_descendant` only when an ancestor of
the target node is focused, so a focused input cannot designate an active descendant inside a separate floating popover
layer without patching vendored GPUI or changing how popover layers attach to the accessibility tree.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::leaving_the_model_field_closes_its_list, review

### R-0S9JG: The model highlight follows its row

The model field's counterpart of R-DTNEW, and an application of R-ZQ9X6 to a list whose rows never take focus. Enter
while the row the user moved to has left the list is refused as stale (R-QH32R): it drops the highlight, applies neither
another row nor the typed text, and shows R-WHFSN's fixed message under the field, so a second Enter is needed to apply
what was typed. Leaving the field with such a highlight and typed text is refused the same way (R-BFTM7). The message
has then been shown, so the next Enter in the field applies what was typed.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_filter_whose_row_left_the_list_is_never_launched,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::show_all_keeps_its_highlight_when_the_catalog_answers,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_on_a_highlighted_model_that_left_the_list_says_so
