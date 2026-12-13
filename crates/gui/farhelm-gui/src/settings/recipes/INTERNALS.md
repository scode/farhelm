# Settings recipes: internals

Rules for changing the Recipes section and the recipe editor's focus and scroll behavior.

## Summary

- R-80DKA: Mounted in Add host, the recipe editor focuses Name; in Settings it aligns its top with the body's top and
  focuses its heading without a second scroll.
- R-JS8ZS: The recipe editor's deferred focus targets only the editor that was mounted and yields to a field or modal
  control that already has focus.

## Rules

### R-80DKA: Where the recipe editor puts focus

The editor's Add host mount focuses Name; its Settings mount aligns the editor's top, including Back, to the existing
body's top and focuses its heading without a second native scroll.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::the_editor_opens_at_its_top_from_a_scrolled_list,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::new_recipe_opens_the_editor_with_focus_in_name_and_pins_its_answers

### R-JS8ZS: Deferred focus never redirects typing

Deferred focus captures the mounted editor and never targets a later replacement. Both focus and scroll yield when a
usable editor field or modal control already owns focus, so opening cannot redirect typing that began before its
animation frame.

enforced_by: review
