# Clearing a Settings search returns to Recipes without refreshing credential choices

Reviewed commit: fbf53fd977d2aab673a090894996b3bf4808a89b

## TLDR

Credentials changed elsewhere while search covers a recipe can stay missing or still look available when the editor
comes back.

## Details

Review environment-1/l9 at fbf53fd977d2aab673a090894996b3bf4808a89b

Static check resolves this lead. Under crates/gui/farhelm-gui/src/, settings/search.rs:787,1009 and
settings.rs:1387-1398 hide Recipes when search becomes active. Clearing by editing back to empty restores the same page
and editor directly (:2300,2350-2354), skipping :1211-1215, unlike opening a result (:1417-1419). Only shown_again in
settings/recipes.rs:575-578 refreshes the retained editor. Refresh on the active-to-inactive transition too, avoiding a
second read when opening a result. Compare settings/recipe_credential_tests.rs:257 which always presses a section
button. Further source check confirms Escape also skips the refresh. settings/search.rs:923-926,1003-1011 directly
clears and recomputes the query without a change event. settings.rs:2314-2325 restores the page and
settings/editing.rs:1409-1411 only marks refusals seen. Handle both routes.

Suggested bucket: other. Confidence: confirmed for skipped refresh, stale options require a concurrent catalog change.

Possible coverage: settings/credentials/CONTRACT.md R-C5M7F says “whenever Recipes is shown”. No search exception.
