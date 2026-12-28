# When both providers need confirmation, the recipe cleanup reply hides Podman’s outstanding capture

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Deleting a recipe can ask about Tensorlake alone even though a container image also needs a decision. The user learns
that only on retry.

## Details

### Source from `key-storage/f1`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/environment/recipes.rs:1461-1465`

Under crates/farhelm-helm/src/, environment/podman/failure_tests.rs:2043-2056 establishes both failures and checks the
first header only. environment/mod.rs:905-942 orders Tensorlake first and wraps the error with both names.
environment/recipes.rs:1461-1465,1508-1520 discards that context for the marked response and warning, returning only
Tensorlake’s reason and entries. This contradicts environment/CONTRACT.md:271,1132-1139 R-GR406 and
environment/INTERNALS.md:89 R-KHSX4. Preserve both provider names in the explanation while keeping the consent list
specific to Tensorlake. Check the first response body in that test. Synthesis traced the visible result through
crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:299-311 and environment_ui.rs:1248-1272. The prompt uses
just the returned reason and entries. The next request reaches environment/recipes.rs:1444-1446 and asks about the
capture. Both answers survive at leaving.rs:346-371,392-398, limiting the impact to diagnostics.

Suggested bucket: other, incomplete diagnostics with a retry path. Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
