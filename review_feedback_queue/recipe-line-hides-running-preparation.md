# While a stale container image is prepared again, Settings and the launcher say it will run at the next launch

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A container host's recipe image is out of date and Farhelm is preparing it again, because you pressed Rebuild or
launched a container. The whole time, Settings, Recipes says "Preparation is more than 24 hours old. It runs again at
next launch" instead of "Preparing…". New container shows the same sentence with no sign that work is running.

## Details

Bucket: `other`. Misleading status with no loss; in Settings the step name partly offsets it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-settings-env-3/f1`, `gui-settings-env-2/l8`, `gui-launcher-env-2/f2`. Source
and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-Y8CT1 (crates/farhelm-helm/src/environment/CONTRACT.md) keeps a refusal apart from build
failure and freshness and does not say which of freshness and a running job shows; R-2D97P and the code docs accept no
false statement either. The queued trailing-stale-unavailable-place-promises-renewal.md is the same sentence on an
unavailable host, not on a running job.

Location: `crates/gui/farhelm-gui/src/settings/recipes/places.rs:331`.

Recipes::image_line (crates/gui/farhelm-gui/src/settings/recipes/places.rs:331-338) picks the status words by matching
place.reason.or(place.unavailable_reason) first, and only without either checks place.building. The helm fills reason
with failure.or(freshness) without regard to building (crates/farhelm-helm/src/environment/build.rs, place_view:
freshness is computed from stale, then `reason: failure.or(freshness)`, `building`). A Rebuild publishes both images
only at the end, so the previous prepared image, and with it the stale reason, stays recorded for the whole job. A stale
image is an ordinary reason to press Rebuild, and a launch that prepares a stale image takes the same path. The same
precedence shows a previous failure until the job passes its fresh place check and clears last_failure
(crates/farhelm-helm/src/environment/podman/build.rs:366-376), and shows an unavailable reason over running work. The
button is disabled by place.building, but rebuild_help (crates/gui/farhelm-gui/src/settings/recipes/places.rs:357-374)
then gives the ordinary rebuild_help text. The sentence is also the row's accessible name (Role::Status), so assistive
technology hears the same. R-7Y32C requires each place row to show build status. The account's prepared line does the
opposite and gives running work precedence over the stale snapshot (prepared.rs, prepared_status).

The launcher has the same order: `Launcher::place_note` (crates/gui/farhelm-gui/src/launcher/view/placement.rs, the
match near line 265) shows `build.reason` before it looks at `build.building`, so its "Preparing…" words are unreachable
whenever the pushed row has a reason, and it shows no step either. Its test `the_note_follows_the_recipe_place` pushes
rows with building false and reason null only (crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs,
push_web_place). Settings' tests push `building: true` with no reason
(crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs:488, 527, 806). No test covers the combination.

How to verify: source reading only, not executed. Push a Podman place with building true, reason 'Preparation is more
than 24 hours old. It runs again at next launch' and a step; the line contains no 'Preparing…'.

Fix: when `place.building`, use the building words first in both GUI matches (and give the disabled button a reason),
keeping a stored failure or stale reason only when nothing runs. Or have the helm's `place_view` leave the freshness
reason out while a job runs, which covers both surfaces. Add a test with building and reason both set.

Confidence: confirmed from source; not executed.

Possible cover: none that accepts it. R-Y8CT1 keeps a refusal apart from build failure and freshness, and does not say
which of freshness and a running job is shown. R-P2A7C sets the order only for the prepared-snapshot line. R-2D97P
(CONTRACT/launcher-flow.md) only requires the launcher's note to say whether the recipe is ready there or builds on
first launch. The places.rs module doc says the disabled-button reason appears in hover help even with a stored build
failure, and the doc comment on place_note describes the order as reason first.
