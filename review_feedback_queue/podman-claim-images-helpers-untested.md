# No test shows that leftover images or helper containers keep a container host's claim in place

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that a host's hold on its container storage is not moved or handed to another host entry while images
or helper containers there still need cleanup. The one test cited for that promise only tries it with a session
container, so breaking the image and helper half would go unnoticed.

## Details

Bucket: `other`. A test gap; the shipped code is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-config-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-H69T6 states the behavior and names the test; it does not cover the gap.
(CONTRACT/environments-containers.md R-H69T6)

Location: `crates/farhelm-helm/src/store/podman.rs:888`.

`CONTRACT/environments-containers.md` R-H69T6 covers 'containers, images or helpers' and is enforced only by
`podman_place_claim_follows_the_supervisor_only_when_unused`. That test pins the claim with
`register_pending_session_container` (`store/podman.rs:888`) and never saves recipe state for the place. The two guards
are `store/podman.rs:453` (a claim that would move) and :477 (a twin that would take it), both through
`referenced_place_reason` (:350-385), whose second half reads recipe images and helpers. That half is tested only for
host removal and retarget (`environment/podman/tests.rs:1564`,
`recipe_artifacts_keep_their_place_reachable_until_cleanup`). `moved_place_refuses_build_and_preserves_recipe_artifacts`
(`tests.rs:1925`) saves images but never settles a claim for the moved identity, and no claim test in
`environment/podman_probe.rs` saves recipe state. If either claim guard counted only containers, no test found would
fail, and the images would be left behind a claim for another account. The code is correct today.

Verify by searching the claim tests for recipe state.

Fix: repeat the Changed and Twin assertions with only a retired image, then only a helper, recorded for the place.

Confidence: confirmed from source; nothing was run.

Possible cover: R-H69T6 states the behavior, not the gap.
