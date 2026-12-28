# Recipe cleanup indicator promises a retry on Rebuild for an unanswered preparation request that Rebuild skips

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Settings can lead a user to pay for another snapshot build expecting it to clean up an old temporary sandbox. Even after
restoring the original key, that build can leave the request untouched.

## Details

### Source from `key-storage/l14`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/environment/build.rs:240-247`

Under crates/farhelm-helm/src/, tensorlake/build.rs:1151-1192,1219-1228,2224-2232 can set aside an old preparation
create on a different key’s 404. environment/build.rs:240-247,572-596 reports pending cleanup.
crates/gui/farhelm-gui/src/settings/recipes/build.rs:154-160 and settings/recipes.rs:414-420 say the next build will
retry. But tensorlake/build.rs:960,1262-1268 passes only Build and skips Preparation creates regardless of key. Only
preparation or deletion passes that role (2224-2232,1828). Rebuild does not prepare, per
CONTRACT/environments-recipes.md:172-175. Qualify the retry text and tensorlake/INTERNALS.md:837-841 R-BXWM2 for
name-only entries. Preserve the role guard against looking up a concurrently used name. Compare
build_key_tests.rs:227-256, which always passes the matching role.

Suggested bucket: other, misleading cleanup guidance for a narrow recovery case. Confidence: confirmed by source.

Possible cover: sandbox-keys/f1 concerns sender identity, not which operation retries.

Proposed drop: none
