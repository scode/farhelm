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

## Review through e9b79ca5 (recipes-1/l12)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

Unverified after investigation. A click where Settings showed no Rebuild could start a billed snapshot build as a
preparation error expands.

Review report recipes-1/l12 on 94d1a632278e768b011749d6f2c3a477c6615a28 (#7416 amplifies an existing gap by preserving
individual line breaks).

Revision adds the production availability check, names the controlling exception and distinguishes confirmed guard
inputs from unverified native timing. CONTRACT/environments-recipes.md:624-629 R-VBYPY explains billing.
CONTRACT/helm-connection.md:85-99,331-337,371-378 and crates/gui/farhelm-gui/src/prompt/CONTRACT.md:209-241,251-256
R-DT3YT, R-TS3VJ and R-2TZ5M cover direct presses and explicitly include moved build buttons. Checked
crates/farhelm-helm/src/environment/build.rs:648-652,724-743,868-876. Preparation changes progress and failure
independently of place availability. Under crates/gui/farhelm-gui/src/, settings/recipes.rs:402-441 keeps Rebuild for an
idle build with a snapshot. settings/recipes/build.rs:239-276,288-290 reads availability and build lines, so a ready
account with no outstanding request can keep Rebuild enabled through preparation failure.
settings/recipes/prepared.rs:82-110 and settings/recipes.rs:267-273 now preserve multiline output above that button
(settings/recipes/places.rs:326-370). settings/recipes/build.rs:132-155,174-204,354-361 keys presentation on ordered
names, action, missing and pressability. No bounds or preparation height. prompt.rs:1607-1618 reuses the presentation
mark and focus.rs:443-452 checks it. vendor/gpui/src/window.rs:7254-7264,4408,4446-4452,7174-7186 permits a dirty key
redraw and new hitboxes before presentation. If pointer down lands in the newly occupied area during that interval, the
old mark admits it and the fresh check can still send Rebuild (places.rs:350-356, settings/recipes.rs:580-595,
settings/recipes/build.rs:425-444). Check against launcher/recipe_build_tests.rs:509-534 with unchanged rows and changed
preparation height. Require presented button bounds for pointer activation.

Suggested bucket: other, rare unintended billing. Confidence: likely. Source confirms the omitted position check.
Missing premise is actual pointer dispatch in the interval with a newly covered point in the viewport. A native frame
and input ordering trace with presented and drawn bounds would settle it. No runtime checks.

Possible cover: R-5NHH8 and R-XRNS6 allow early input generally, but R-YT23K preserves named guards and R-DT3YT
explicitly includes a moved paid build. R-NX2GG does not excuse an accepted billed operation.

Proposed drop: none.
