# Snapshot build buttons lack presentation gating against unpresented dirty redraws

Reviewed commit: 251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a

## TLDR

Pressing Enter or Space on a focused snapshot build button — or clicking one after a key-triggered dirty redraw — right
as a background recipe status update arrives can fire on a newly drawn button state that has not been shown on screen
yet. In Settings, a press aimed at `Build snapshot` can become an unconditional billed `Rebuild snapshot` replacing a
just-finished snapshot; in the launcher, a focused busy `Building` button can flip to `Retry` and start a billed build
before the failure appears, or a finished recipe disappearing from the list can shift the next recipe under the pointer
and build the wrong recipe.

## Details

Bucket: `high` (borderline `high`/`other`; recorded at the higher bucket for unattended surfacing because unintended
activation starts a billed Tensorlake builder sandbox and in Settings can replace a just-finished snapshot, matching
`trailing-scrollable-question-drawn-bounds-clipping.md` in `high`, though no user data, credentials, processes, or
running sandboxes are lost and the timing window is narrow — triage may lower to `other` or resolve via `R-5NHH8`).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`, Antigravity CLI `agy -p`, `gemini-4-neon` at xhigh effort under
`persistent-review`), retained after independent drop check `DR4` (`DISAGREE`, 0 of 3 routes agreed). Source and
contract analysis only.

### `SnapshotBuild::button` activations omit `prompt::ActionFrame` presentation gating

Reviewer record `launcher-recipe-build/l4` (finding, revised from Turn 1 candidate at log line 16); locations:
`crates/gui/farhelm-gui/src/settings/recipes/places.rs:285-292`,
`crates/gui/farhelm-gui/src/settings/recipes/build.rs:253-339`, and
`crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:124-160,297-305` (commit
`251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a`, still present at `ee83080ac531a020e31579c8274936a4ec8ba21a` and
`649b5362b83a683d669e47dc7d139a506cf09eed`).

- Reviewed commit: `251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a` (still present at
  `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`)
- Suggested bucket: `other` (borderline `high`/`other`; placed in `high` for unattended surfacing)
- Confidence: `confirmed`
- Proposed drop: `none` (commissioner checked spec coverage under `R-5NHH8`/`R-XRNS6` in `DR4`; fresh-context drop check
  returned `DISAGREE` overall — Route 1 `DISAGREE`, Route 2 `AMBIGUOUS`, Route 3 `DISAGREE`)
- Possible cover: `CONTRACT/helm-connection.md` `R-5NHH8` ("An action taken in the sub-second window before the screen
  updates, or in a dialog hidden behind another, may be carried out as delivered (accepted).") and `R-XRNS6` ("A key or
  click may act before a frame shows an arriving background update, but destructive confirmations and launches that
  retire a session act only on the action and consent already shown."), cited in a code comment at
  `settings/recipes/build.rs:319-320` (`settings/recipes/CONTRACT.md:6` also pins `R-5NHH8`). Competing rules pull
  against treating those as coverage here: `R-G9KB0` defaults to ignoring input on unpresented frames (enforced even on
  non-billed Settings Save in `settings/tests.rs:837`), `R-YT23K` keeps named spec guards holding against early input,
  `R-B0KFE` / `R-X40DV` / `R-327ED` explicitly require "Never turn a stale Build into Rebuild" and explicit activation,
  and `R-BVTTT` requires explicit invocation of billed `Build snapshot` or `Retry`.
- Caveats: Source and GPUI dispatch-path analysis only; not executed in tests. For Route 3, GPUI's
  `dispatch_mouse_event` (`vendor/gpui-pre/src/window.rs:6430`) does not trigger a dirty draw on its own, so a shifted
  unpresented frame before a click requires a preceding key event (such as a modifier key) running `dispatch_key_event`
  (`window.rs:6511-6513`), which updates `rendered_frame` hitboxes and listeners while `needs_present` is still true.

Neither Settings → Recipes nor Launcher → New sandbox gates billed `SnapshotBuild::button` activations through
`prompt::ActionFrame` / `prompt::when_shown` (`crates/gui/farhelm-gui/src/prompt.rs:1245-1263`). Under GPUI's
dirty-draw-before-key-dispatch (`R-TS3VJ`, `vendor/gpui-pre/src/window.rs:6510-6515`), three routes arise:

1. **Settings `Build snapshot` → `Rebuild snapshot`**: `places.rs:283-295` captures `shown_missing = build.missing()` on
   `Button::new("recipe-build-{name}", ...)` (`build.rs:260-291`). Because `Build`, `Rebuild`, and `Retry` share the
   exact same element ID and `FocusHandle`, a `RecipePlaces` push finishing another build followed by
   `dispatch_key_event` redraws the button unpresented with `shown_missing = false` before dispatching Enter/Space,
   sending an unconditional `POST /api/tensorlake/recipes/{name}/build` (`body: None`) that bills to replace the
   just-finished snapshot. The existing test `a_build_pressed_as_another_finishes_never_rebuilds`
   (`settings/recipe_tests.rs:1128-1158`) only calls `test_support::click_before_redraw` rather than drawing a dirty
   unpresented frame (`window.draw(cx).clear(cx)`) before input as `settings/tests.rs:861-865` does.
2. **Launcher busy `Building` → enabled `Retry`**: `build.rs:255-291` keeps `launcher-recipe-build-<name>` focused while
   busy (`running == true`). If the build fails right before Enter/Space, `dispatch_key_event` redraws the dirty frame
   unpresented, flipping that focused button from busy `Building` to enabled `Retry` (`busy = false`) and dispatching
   Enter/Space into `launcher.build_recipe(&pressed, cx)` (`recipe_build.rs:124-137,297-302`), starting a new billed
   build before the user sees the failure.
3. **Launcher shifted row under pointer after key-triggered dirty draw**: `recipe_build.rs:153-160,297-305` removes
   finished recipes from `launcher-recipe-builds`, shifting subsequent unbuilt rows upward. If an earlier recipe
   finishes and any key event triggers an unpresented dirty draw before a fresh click lands, the click hits the
   shifted-up next recipe's `launcher-recipe-build-<next>` hitbox and starts a billed build for the wrong recipe.

How to verify: In a GUI test matching `settings/tests.rs:837-875`, focus `recipe-build-<name>` while `missing == true`,
push `RecipePlaces` with a finished snapshot, call `window.draw(cx).clear(cx)` without presenting, and dispatch Enter or
Space; observe an unconditional rebuild request with `body: None`. Repeat in the launcher for a focused busy `Building`
button transitioning to `Failed` before Enter/Space, and for a finished first row shifting a second unbuilt row under a
pointer click after a key-triggered dirty draw.

Fix: Gate billed `SnapshotBuild::button` activations in both Settings → Recipes and Launcher → New sandbox through
`prompt::ActionFrame` (`when_shown`), capturing the drawn recipe name, `shown_missing`, enabled/action state, and (for
the launcher list) the drawn list order/composition so shifted rows are also rejected until presented. Add
unpresented-redraw tests alongside `settings/recipe_tests.rs:1128` and `launcher/recipe_build_tests.rs`.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`), Antigravity CLI `agy -p` (`gemini-4-neon` at xhigh effort) under
`persistent-review`.

- `launcher-recipe-build/l4` (finding, revised from candidate), group `launcher-recipe-build`, findings log line 16
- Independent drop check `DR4` (`186346ea-b210-4dc1-aaa2-ae81a005be57`): `DISAGREE` (Route 1 `DISAGREE`, Route 2
  `AMBIGUOUS`, Route 3 `DISAGREE`)
