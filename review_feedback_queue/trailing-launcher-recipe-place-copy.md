# Every store update now deep-copies the full place list per unbuilt recipe, even for a hidden launcher

Reviewed commit: 6e5b37ca5b6423183ab08235e0dab403db733fc2

## TLDR

Large recipe catalogs can slow the app during unrelated session updates, even while a sandbox launch form waits behind a
notice.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `templates-1/f1` at `crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:164`.

crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:81-85,160-184 runs missing_builds on each session store
notification with previously drawn rows, before checking whether the launcher has a layer. session.rs:450-477 observes
the whole store. recipe_build.rs:131-145 calls settings/recipes/places.rs:96-107 for each eligible missing recipe. Each
call clones all place rows (70-91), then searches, and recipe_build.rs:166-168 scans the results again per drawn name.
This was drawing work before, now repeated on the GUI thread for each update independent of drawing.
launcher/launch.rs:1255-1264 retains waiting launchers. Verify by counting full collection clones for N unbuilt recipes
with N account places on an unrelated push. Index the one read by recipe, use a set for membership, skip hidden forms
and only recompute for relevant changes.

Suggested bucket: other, avoidable quadratic GUI work with catalog size.

Confidence: confirmed source complexity, no timings observed.

Possible cover: none

Proposed drop: none
