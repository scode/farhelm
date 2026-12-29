# Following “Save failed. See Recipes.” leaves the offending tunnel below the fold

Reviewed commit: f2a010120c22efe71f3290db85f5e2f4c8cbdc7c

## TLDR

If you search during a closing save and then follow the failure notice back to Recipes, you still have to hunt for the
bad tunnel.

## Details

Review misc-7/l3 at f2a010120c22efe71f3290db85f5e2f4c8cbdc7c

CONTRACT/environments-recipes.md:52-55 R-Q5RRJ requires bringing the field into view whenever showing the failed form.
R-MBG7X correctly prevents interrupting the search. Under crates/gui/farhelm-gui/src/, settings/editing.rs:1212-1228
schedules the field reveal only for an immediate page change or a user who waited. Otherwise it retains the outcome. On
later sidebar navigation settings.rs:1142-1148 clears the pending scroll and starts at the top.
settings/editing.rs:1272-1275 clears the report when the page appears without scheduling a reveal. The existing
settings/recipe_leave_tests.rs:393-419 follows this path but checks the message and draft only. Compare its helper at
:323-339 placing the field below the fold and the visibility checks in the preceding test. On first return via the
sidebar, verify the failed draft still matches and schedule the same one-shot field reveal without moving focus. Do not
interrupt search or override a specific search target.

Suggested bucket: other, extra manual scrolling on a less common path. Confidence: confirmed from source, not executed.

Possible coverage: R-FCTN5 limits automatic navigation when the failure arrives. It does not explicitly waive R-Q5RRJ
when the user subsequently opens the failed form.
