# Launcher finished_builds prompts to choose a recipe disabled by account prerequisites

Reviewed commit: 251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a

## TLDR

When a recipe's snapshot finishes building while the New sandbox launcher is open without a usable Tensorlake API or SSH
key (or after a failed account read), the launcher still displays `Snapshot built for <name>. Choose it in Recipe.` even
though that recipe is disabled in the Recipe dropdown and cannot be chosen.

## Details

Bucket: `other` (misleading completion prompt in the launcher when account prerequisites block choosing the recipe; no
data loss or broken launch guard).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`, Antigravity CLI `agy -p`, `gemini-4-neon` at xhigh effort under
`persistent-review`). Source and contract analysis only.

### `Launcher::finished_builds` filters with `recipe_pickable` instead of `recipe_refusal`

Reviewer record `launcher-recipe-build/l3` (finding, closed from lead at log line 8); location:
`crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:265-282` (commit `251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a`,
still present at `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`).

- Reviewed commit: `251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a` (still present at
  `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source and contract analysis only; not executed in tests.

In `crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:265-282`, `Launcher::finished_builds` filters followed
recipes using `provider.recipe_pickable(recipe)` (line 279) and renders
`"Snapshot built for {name}. Choose it in Recipe."` (line 250). However, `ProviderUi::recipe_pickable`
(`crates/gui/farhelm-gui/src/environment_ui.rs:903-905`) checks only
`creation_refusal(recipe).is_none() && artifact_refusal(recipe).is_none()`, intentionally ignoring account
prerequisites. Meanwhile, the Recipe select in Launch mode (`crates/gui/farhelm-gui/src/launcher/destination_rows.rs`)
disables every option for which `words.recipe_refusal(recipe, account)` is `Some` (missing API key, missing or
unreadable SSH key, or unreadable/loading account, per `R-X40DV`).

If a build started earlier (from Settings, or before a key was cleared or became unreadable) finishes while the launcher
was showing it building, `finished_builds` directs the user to choose a disabled option in Recipe.

How to verify: Open New sandbox while a recipe is building, clear the Tensorlake API key (or make the SSH key unreadable
/ fail the account read), push the completed snapshot in `Recipes`, and inspect the rendered `launcher-recipe-builds`
notice alongside the disabled Recipe option.

Fix: Filter `finished_builds` with `provider.recipe_refusal(recipe, self.account.settings()).is_none()` (or omit
`Choose it in Recipe.` when account prerequisites still refuse the recipe).

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`), Antigravity CLI `agy -p` (`gemini-4-neon` at xhigh effort) under
`persistent-review`.

- `launcher-recipe-build/l3` (finding, closed from lead), group `launcher-recipe-build`, findings log line 8
