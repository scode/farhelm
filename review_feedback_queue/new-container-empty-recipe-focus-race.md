# Same-frame recipe arrival and template apply in New container moves focus to search instead of Cancel

Reviewed commit: f4e05c8ff4a7ca9a171330fc4cc184b9081fc9d5

## TLDR

In New container when no compatible recipe exists yet, if keyboard focus is on **Open Settings → Recipes** and a
template that stays on New container applies in the same frame that a compatible recipe arrives, focus lands on the
command field (where pressing Enter launches) instead of Cancel.

## Details

Commit `f4e05c8ff4a7ca9a171330fc4cc184b9081fc9d5` (#7317) added the empty-recipe guidance row (`launcher-open-recipes`,
focus handle `self.recipe_builds.open_settings`) in `crates/gui/farhelm-gui/src/launcher/view/placement.rs:554-584` and
wired `drawn_empty_recipes` into `check_settings_buttons` (`crates/gui/farhelm-gui/src/launcher/view.rs:4963`) so losing
that button recovers focus via `prefer_safe_control` (**Cancel** in New container, **Open Settings → Recipes** in New
sandbox; `R-9BKQW`, `R-FSGZE`).

However, `template_keeps_build_controls` in `crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:191-196` only
checks:
`self.build_notice().is_some() && (self.open_setup.is_focused(window) || self.recipe_builds.rows.contains_focused(window, cx))`.
For Podman (New container), `build_notice()` is `None` and `open_settings` is not checked. In a same-frame race between
a recipe push adding the first compatible container recipe (making `empty_recipes()` return `None` and removing
`launcher-open-recipes`) and a template batch in `apply_now` (`crates/gui/farhelm-gui/src/launcher/view.rs:1679-1681`)
that keeps New container:

1. If the template applies first, `template_awaits_draw` is set to `true` and `apply_now` calls
   `focus::recover_in_layer_to(&self.search.focus_handle(cx), ...)`, after which `check_settings_buttons` ->
   `prefer_safe_control` -> `recover_disappeared_control`
   (`crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:226-228`) sees
   `self.template_awaits_draw && !self.template_keeps_build_controls(window, cx)` and returns early without setting
   Cancel.
2. If the recipe push runs first (for example, before a catalog-waiting template applies), `prefer_safe_control` sets
   Cancel, and `apply_now` then overwrites the recovery target with `search` because `!template_keeps_build_controls` is
   `true`.

(In New sandbox, `prefer_safe_control` sets `keep_open_settings = true` before `recover_disappeared_control` returns, so
`recipe_builds` redraws `launcher-open-recipes` with the same `FocusHandle` and focus stays put.)

To verify: mirror `a_push_does_not_replace_a_templates_focus_choice`
(`crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs:1932`) in New container with an empty catalog, Tab to
`launcher-open-recipes`, apply a template that keeps New container alongside a `CollectionChanges` push adding a
container-compatible recipe (both orderings), settle, and assert `focused_id` is `launcher-cancel` rather than
`launcher-search`.

Fix: track whether the template preserved the environment provider (or check
`self.drawn_empty_recipes && self.draft.target.as_ref().map(LaunchTarget::provider) == target_before_provider && self.recipe_builds.open_settings.is_focused(window)`)
so `apply_now` does not overwrite Cancel recovery with `search` and `recover_disappeared_control` does not skip setting
Cancel.

- **Suggested bucket**: `other` (narrow same-frame race in experimental New container where starting a container does
  not bill money or lose user data, and still requires a subsequent Enter after the frame).
- **Confidence**: confirmed (source inspection at `714c95a7238ddf6eb66c5f2e0f8ae7cdb13da44b`).
- **Possible cover**: none (`R-9BKQW`, `R-FSGZE`, and `R-ESBSE` do not accept focus landing on search here).
- **Provenance**: trailing code review (`9fd21953..714c95a7`, `gui-launcher/l4`).
