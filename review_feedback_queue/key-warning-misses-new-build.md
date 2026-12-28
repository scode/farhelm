# A replacement key can be saved without warning about a new billed build recorded while the question waited

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A user can leave a key warning open, build another recipe with the old key, then save the replacement without hearing
that the new snapshot too may keep costing money and be beyond Farhelm's reach.

## Details

### Source from `key-ui/l3`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:690`

R-QAZZH (CONTRACT/tensorlake-hosts.md:155-157,653-655 and spec-lore/HISTORY.md:81-85) requires naming what the new key
was not confirmed to see. crates/farhelm-helm/src/tensorlake/key_check.rs:129-154 enumerates once. Under
crates/gui/farhelm-gui/src/settings/, editing.rs:975-984 keeps the question on its own page. recipes.rs:526-550 and
recipes/build.rs:321-337 allow another eligible recipe to build using acknowledged settings on its own operation key.
crates/farhelm-helm/src/tensorlake/build.rs:1022-1046,2583-2597 records a billed create under the old key. Returning to
the original question still calls tensorlake_key.rs:686-721 directly. Only the draft is compared, and
crates/farhelm-helm/src/tensorlake/config.rs:149-163 checks no inventory during save. The same gap exists during lookups
before an empty result at :647. Verify by tracing those calls with a new recorded entry between enumeration and PUT.
Bind the GUI save to the checked inventory and refuse/recheck additions atomically, asking again for newly unconfirmed
entries. Existing page-switch tests leave inventory fixed.

Suggested bucket: high, because an omitted billing warning can leave resources requiring account intervention. Records
survive, and the user explicitly replaces the key. No loss of work established.

Confidence: confirmed by source, no runtime observation.

Possible cover: R-VT9RJ permits direct saves without checking because records survive, but does not exempt the app's
warning from R-QAZZH.

Proposed drop: none

Synthesis confirms an independent route. settings/tensorlake_key_tests.rs:190-249 shows navigation with a saved key and
an outstanding question, settings/recipes/build.rs:183-195 enables a ready recipe with a place, and
crates/farhelm-helm/src/tensorlake/mod.rs:481-494 calls the config save directly. Neither an expired check nor legacy
record updates nor a skipped same-key check are needed. The omission persists even with all lookups fast and accurate
for the original inventory.
