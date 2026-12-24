# Stale container place promises renewal at next launch even when unavailable or removed

Reviewed commit: 3a1895c26d9bce518734dd87b1cd208bce3e6431

## TLDR

In Settings → Recipes, a container host that has a stale prepared image but is currently unavailable (for example, the
Podman check failed or the host was removed while cleanup is still pending) still displays "Preparation runs at next
launch" or "It runs again at next launch" on its row, promising a launch renewal that cannot happen there.

## Details

Bucket: `other` (misleading status wording on an unavailable container host row; Rebuild stays disabled and launches are
still refused by the helm).

From the trailing review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `RecipeBuilds::place_view` omits `unavailable_reason.is_none()` in the `freshness` branch

Reviewer record `recipe-place-readiness/f1` (finding, log line 1); location:
`crates/farhelm-helm/src/environment/build.rs:580-599`.

- Reviewed commit: `3a1895c26d9bce518734dd87b1cd208bce3e6431` (verified present at
  `2698b7e7f6220b0c295c14e140a5323af50df4fc`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: For Tensorlake places, Settings → Recipes reads `details.prepared.stale_reason` in
  `prepared::prepared_status` rather than `RecipePlaceView.reason`, so the user-visible impact is on Podman host rows
  (and any caller reading `RecipePlaceView.reason`).

In `crates/farhelm-helm/src/environment/build.rs:580-599` (`537-558` at `3a1895c2`), `RecipeBuilds::place_view` splits
each `PreparedStaleReason` into `(fact, next)` and formats `format!("{fact}. {next}")` whenever `if supported`, omitting
`{next}` only when `!supported`. Directly above at line 552 (`498` at `3a1895c2`), the same commit tightened the
failed-Rebuild fallback wording to require `if supported && unavailable_reason.is_none()` so neither an unsupported base
nor an unavailable or removed place promises that new sessions will use the previous image.

Because the `freshness` block omits `&& unavailable_reason.is_none()`, when a Podman host has a stale prepared image and
is unavailable or removed (`unavailable_reason.is_some()`), `RecipePlaceView.reason` becomes e.g.
`"Preparation is more than 24 hours old. It runs again at next launch"`, and Settings → Recipes
(`crates/gui/farhelm-gui/src/settings/recipes/places.rs:385`,
`place.reason.as_ref().or(place.unavailable_reason.as_ref())`) displays that promise on the row in place of
`unavailable_reason`. Keeping only `{fact}` preserves `R-Y8CT1`'s artifact freshness explanation without falsely
promising renewal at next launch.

How to verify: Inspect `crates/farhelm-helm/src/environment/build.rs:550-605` and
`crates/gui/farhelm-gui/src/settings/recipes/places.rs:385`, or add a unit test calling `place_view` with a stale Podman
prepared image and `unavailable_reason = Some(...)`.

Fix: Change `if supported` to `if supported && unavailable_reason.is_none()` when formatting `freshness` in
`crates/farhelm-helm/src/environment/build.rs:595`, and add a unit test covering an unavailable place with a stale
prepared image.

### Provenance

Trailing code review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `recipe-place-readiness/f1` (finding), group `recipe-place-readiness`, findings log line 1

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-3/f4`.

### The row also hides why the host is unavailable

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631. Confidence: confirmed from source; not executed.

Fixing the helm's wording leaves a second half in the app. `image_line`
(`crates/gui/farhelm-gui/src/settings/recipes/places.rs:331`) uses
`place.reason.as_ref().or(place.unavailable_reason.as_ref())`, so a stale message or a stored failure hides the
unavailable reason, which then shows only as hover help on the disabled Rebuild button. R-7Y32C
(`CONTRACT/environments-recipes.md`) lists "any reason it is unavailable" among what each row shows. R-Y8CT1
(`crates/farhelm-helm/src/environment/CONTRACT.md`) keeps the two apart so that an unavailable row can "still explain
both its build failure and its artifact freshness", so the row is meant to show the refusal and the other fact. The
Tensorlake account's row shows both (`crates/gui/farhelm-gui/src/settings/recipes/build.rs`, `SnapshotBuild::new`).

The combination is ordinary: a host with artifacts keeps its line while unavailable (R-JGP9G), and one left unavailable
for a day reaches the 24-hour limit by itself.

Tests: `an_unavailable_place_explains_its_disabled_rebuild`
(`crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs`) pins the failure-hides-unavailable half, with the hover
help carrying the reason (R-S3PE0). `crates/farhelm-helm/src/environment/podman/failure_tests.rs` (around 1088-1103)
checks that an unavailable place does not promise the previous image. No helm test that was read pairs a stale image
with an unavailable place.

Fix: show the unavailable reason in the line beside the failure or stale message, as well as dropping the "next launch"
half in the helm. The same line also puts the stale message before a running preparation, so one change could settle the
whole order.
