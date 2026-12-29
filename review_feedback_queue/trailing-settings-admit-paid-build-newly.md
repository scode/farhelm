# Settings can admit a paid build at a newly moved position before presentation

Reviewed commit: 4e583137632c9ac2a620100f6b2a960d2e5f0e68

## TLDR

A click aimed at other content can start a paid snapshot build after the rows shift.

## Details

Review misc-3/l1 at 4e583137632c9ac2a620100f6b2a960d2e5f0e68

Static analysis. crates/gui/farhelm-gui/src/settings/recipes/places.rs:230-248 records only recipe names and button
states (build.rs:130-153). places.rs:280-303 inserts an error line and suppresses host image lines on a failed places
read with retained rows. On recovery these reverse without necessarily changing any build action. An unchanged enabled
button below can move. prompt.rs:1534-1539 reuses the already admitted snapshot. A click at the new position after an
early draw before presentation passes places.rs:350-356. Stronger single-window route independent of storage failure: a
managed Ubuntu recipe with no image history gains or loses a container host line as its check changes availability
(R-JGP9G, crates/farhelm-helm/src/environment/podman.rs:266-293, hosts.rs:7062-7101, ui_channel.rs:332-344). This
inserts/removes a line above the paid action, with no change to the Tensorlake account. A key-up while dirty draws
before dispatch (vendor/gpui/src/window.rs:6960-6971,7254-7257). Mouse down can now hit that drawn frame at 7174-7176
before the next presentation at 2418/2433. div.rs:3154,3280-3297 preserves the press until release, which can be after
presentation. focus.rs:429-438 compares against the reused older mark. Compare the moved-row test with a retained
catalog where only the lines above change. Check the presented button bounds at pointer down or include layout changes
in the guard.

Suggested bucket: other, narrow timing and unwanted expense, no established loss of work. Confidence: likely, timing and
resulting hitbox inferred statically. Additional evidence: settings/recipe_place_tests.rs:1177-1207 exercises a retained
places read failure and recovery. settings/recipes/places.rs:98,144 and build.rs:270-279 retain the account and
eligibility. settings/recipes.rs:546-560 rechecks that account and build.rs:424-442 dispatches. The patch narrows an
existing problem but leaves this path.

Possible coverage: CONTRACT/helm-connection.md R-5NHH8 allows early input generally but R-YT23K preserves explicit
guards. Billing alone is not an exception to R-5NHH8. R-DT3YT expressly lists tests for a build moving under a pointer
and a preceding non-build row disappearing. This is the same moved-target consequence; the weaker reading that only
action data and row identity matter would leave geometry-only movement covered by early input. R-XRNS6 does not single
out builds.
