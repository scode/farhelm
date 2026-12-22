# Settings recipe list renders recipe summary unescaped

Reviewed commit: f19534e241937f5171e2d39919b3fd779b0fc4f7

## TLDR

In Settings → Recipes, a container-image recipe's summary line draws the image reference and login user directly without
escaping invisible or direction-changing characters. A recipe imported from an untrusted configuration bundle can use
Unicode BiDi overrides or control characters to disguise which container image or login user a recipe runs, even though
Add host escapes the same summary (borderline `highest`/`other`).

## Details

Bucket: `highest` (borderline `highest`/`other`, recorded in the higher bucket under the unattended bucketing rule in
`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"). What keeps it in `highest`: this is an
established `CONTRACT/security.md` `R-07RYQ` display-escaping violation reachable via untrusted configuration-bundle
import (`config_bundle.rs:2446`) that can visually spoof a container image reference or login user in Settings →
Recipes. What would move it down to `other`: importing a configuration bundle already requires the user's explicit
confirmation, and Settings → Recipes is not itself a launch-confirmation prompt.

From the trailing review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Raw `.child(summary(view))` bypasses `HostText` escaping

Reviewer record `recipe-sandbox-sizing/f1` (finding, log line 11); location:
`crates/gui/farhelm-gui/src/settings/recipes.rs:766`.

- Reviewed commit: `f19534e241937f5171e2d39919b3fd779b0fc4f7` (verified present at
  `2698b7e7f6220b0c295c14e140a5323af50df4fc`)
- Suggested bucket: `highest` (borderline `highest`/`other`)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: `.child(summary(view))` at `crates/gui/farhelm-gui/src/settings/recipes.rs:766` predated `f19534e2` (added in
  `ce91a0876b`), while `f19534e2` modified `summary()` in the same file (`settings/recipes.rs:136-163`) and tested
  `ContainerImage` recipe config-bundle import (`config_bundle.rs`). A GUI-wide sweep in Turn 2 synthesis confirmed
  `settings/recipes.rs:766` is the sole unescaped display surface for `RecipeBase` fields.

In `crates/farhelm-proto/src/recipes.rs:835-845`, `check_recipe` checks `RecipeBase::ContainerImage { reference, user }`
only for non-emptiness and absence of NUL (`\0`), permitting arbitrary UTF-8 including BiDi overrides (such as `U+202E`)
and control characters. Configuration-bundle import (`crates/farhelm-helm/src/store/config_bundle.rs:2446`) validates
imported recipes through `Recipe::saved` → `check_recipe`, so an untrusted bundle can import such a recipe.

`crates/gui/farhelm-gui/src/settings/recipes.rs:136-163` builds `summary(view)` by interpolating `reference` and `user`
verbatim into a `String` (`format!("Base: container image {reference} as {user}")`). While Add host
(`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:544,629-635`) wraps `settings::recipe_summary(recipe)` in
`HostText::from_host(...)` and renders it via `host_text::element(&summary)` ("The summary quotes an image or snapshot
name the recipe's author typed, so it is host text"), Settings → Recipes (`settings/recipes.rs:762-767`) renders
`.child(summary(view))` raw, violating `CONTRACT/security.md` `R-07RYQ` ("Host-supplied text the GUI shows outside a
terminal is escaped so invisible and direction-changing characters are visible, accessible names included... This holds
wherever the text appears and however it reached the helm").

How to verify: Import (or save via API) a `ContainerImage` recipe whose `reference` or `user` contains `\u{202e}` or
`\x1b`, open Settings → Recipes, and inspect the painted text and accessible name compared to `HostText::from_host`
escaping.

Fix: Render `summary(view)` in `crates/gui/farhelm-gui/src/settings/recipes.rs:766` through
`host_text::element(&HostText::from_host(summary(view)))` (or construct a `HostSentence` calling `.host(...)` on
`reference` and `user`), and add a test covering BiDi and control-character escaping on the recipe list row.

### Provenance

Trailing code review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `recipe-sandbox-sizing/f1` (finding), group `recipe-sandbox-sizing`, findings log line 11
