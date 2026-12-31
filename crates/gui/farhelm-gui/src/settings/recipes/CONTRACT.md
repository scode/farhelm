+++
summary = "Settings → Recipes and the recipe editor: recipe list, places, prepared-image status, credential bindings, and the editor embedded in Add host."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/settings/containers","crates/gui/farhelm-gui/src/settings/credentials","crates/gui/farhelm-gui/src/settings/tensorlake","crates/gui/farhelm-gui/src/store"]
wire_depends = ["crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/tensorlake","crates/farhelm-helm/src/ui_channel"]
implements = ["environments-recipes","environments-credentials","environments-containers","environments-sandbox-sessions","tensorlake-hosts","keyboard-focus","settings-and-preferences","desktop-chrome-and-ui"]
implements_rules = ["R-ZTSHZ","R-JWFRY","R-B0KFE","R-QXVGM","R-07RYQ","R-DP4DG","R-MSEN9","R-G9KB0","R-SD8RV"]

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/recipes.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/recipe_tests.rs"
tag = "move"
reason = "recipe section tests; belongs with settings/recipes"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs"
tag = "move"
reason = "recipe editor tests; belongs with settings/recipes"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs"
tag = "move"
reason = "recipe editor leave tests; belongs with settings/recipes"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs"
tag = "move"
reason = "recipe places tests; belongs with settings/recipes"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/recipe_credential_tests.rs"
tag = "move"
reason = "recipe credential picker tests; belongs with settings/recipes"
+++

# Settings recipes: contract

What Add host and the rest of the desktop app may rely on from the Recipes section and its recipe editor.

## Summary

- R-TTVXZ: Add host embeds the full recipe editor with deletion disabled, chosen by the editor's host rather than
  inferred from delete permission; the editor still owns its draft, requests and leave handling.

## Rules

### R-TTVXZ: The recipe editor embedded in Add host

Beyond R-Y8MF7: Add host embeds the full recipe editor with deletion disabled. The embedding is chosen by the editor's
host (`Host` in `editor.rs`: the Recipes section or Add host), never inferred from delete permission; Add host shows the
editor's answers in its own pinned footer (`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs`). While it is open, the
editor replaces Add host's whole body below the existing header (the kind choice hidden), and its answers replace Add
host's own footer buttons rather than scrolling inside the body. The editor still owns the draft, the requests and the
leave handling for Escape and Close (`Editor::leave` and `Editor::dismissal` in `editor/leaving.rs`), and Add host keeps
that leave handling, the unsaved-changes question included, for its embedded editor.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::new_recipe_opens_the_editor_with_focus_in_name_and_pins_its_answers,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::a_close_while_the_recipe_save_is_out_stays_and_asks_nothing,
review
