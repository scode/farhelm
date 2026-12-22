# Launcher fabricates No snapshot yet and unavailable account when RecipePlaces fails with no cached rows

Reviewed commit: 251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a

## TLDR

When New sandbox is open and the helm's recipe-build-status read fails before any status has been cached, the launcher
still draws every unbuilt recipe claiming `Tensorlake · No snapshot yet` and `The Tensorlake account is unavailable.`
with a disabled Build button — even though the Tensorlake account is healthy and a build may already be running or
failed.

## Details

Bucket: `other` (misleading status/remedy attribution in the launcher when `RecipePlaces` fails before its first push;
Build stays disabled so no unintended build runs).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`, Antigravity CLI `agy -p`, `gemini-4-neon` at xhigh effort under
`persistent-review`). Source and contract analysis only.

### `Launcher::recipe_builds` misses Settings' `!stale || account.is_some()` guard

Reviewer record `launcher-recipe-build/f3` (finding, log line 21); location:
`crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:144-162` (commit `251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a`,
still present at `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`).

- Reviewed commit: `251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a` (still present at
  `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source and contract analysis only; not executed in tests.

In Settings → Recipes (`crates/gui/farhelm-gui/src/settings/recipes/places.rs:235-238`), `Recipes::place_lines` guards
`if !stale || account.is_some()` before calling `snapshot_lines` ("No retained account after a failed read is not
evidence that the recipe has never been built").

In Launcher → New sandbox (`crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:144-162`),
`Launcher::recipe_builds` handles `RecipePlaces::Unreadable(reason, _)` by iterating `self.recipes_to_build(cx)` and
calling `self.missing_build(recipe, place.as_ref(), cx)` even when `settings::snapshot_place(&recipe.name, cx)` returns
`None` (no retained `RecipePlaceView` row, such as when the initial `RecipePlaces` read fails). `SnapshotBuild::new`
(`crates/gui/farhelm-gui/src/settings/recipes/build.rs:146-189`) then substitutes `&NOTHING_BUILT` (`snapshot: None`,
`build: BuildView::Idle`) and — whenever `account` is `AccountCheck::Ready` (`build.rs:166-176`) — appends
`"The Tensorlake account is unavailable."` alongside `"Tensorlake · No snapshot yet"` and a disabled Build snapshot
button. This contradicts `recipe_build.rs:150` ("Before the first push of the places nothing is known about any build,
so no row is drawn"), diverges from Settings' guard at `places.rs:235-238` (`R-KJ5VF`, `R-BVTTT`), and misattributes a
failed `RecipePlaces` read to the Tensorlake account.

How to verify: Open New sandbox with a healthy Tensorlake account (`AccountCheck::Ready`) and an unbuilt recipe when
`Collection::RecipePlaces` transitions directly to `RecipePlaces::Unreadable(reason, None)` with no retained rows;
observe fabricated `"Tensorlake · No snapshot yet"` and `"The Tensorlake account is unavailable."` rows.

Fix: In `Launcher::recipe_builds`, skip constructing a `SnapshotBuild` row when
`unreadable.is_some() && place.is_none()` (mirroring `places.rs:235-238`), while still rendering
`launcher-recipe-builds-stale` (and `launcher-open-recipes`) whenever `unreadable.is_some() && !recipes.is_empty()` so
the failed status read remains visible.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`), Antigravity CLI `agy -p` (`gemini-4-neon` at xhigh effort) under
`persistent-review`.

- `launcher-recipe-build/f3` (finding), group `launcher-recipe-build`, findings log line 21
