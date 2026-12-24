# One interrupted container image save stops all later cleanup of old images for that recipe

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If saving a container image is interrupted once (the connection to the container host drops, or the app is quit at that
moment) and the image never appears, Farhelm stops removing old images for that recipe on that host. Later refreshes and
failed rebuilds each leave more images on the host's disk, and there is no cleanup short of deleting the recipe.

## Details

Bucket: `high`. Large container images pile up on the user's host without bound after one interruption, and the only
sign is a cleanup message. No user-owned data is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-FXS85 covers keeping the unanswered capture's tag. It says nothing about other images
staying. R-APDPJ and R-JG8M4 promise the removals that are skipped.

Location: `crates/farhelm-helm/src/environment/podman/build.rs:1030`.

commit() writes a pending tag to `retired_images` before sending `podman commit` (`podman.rs:721-726`) and keeps it when
the reply is lost or ambiguous (742-760). `retire_images_unlocked` walks `retired_images` in order
(`podman/build.rs:969`). When it meets a tag Podman reports absent and `forget_missing_captures` is false, it records
`absent_capture` and returns Err at once (1024-1031). Newer images are appended after existing entries (`build.rs:553`,
556; `podman.rs:763-769`), so everything after the stuck tag is never reached, on this pass or any later one: the tag
stays first, and only recipe Delete passes true (`clean_images`, `build.rs:1078`; every other caller goes through
`retire_images`, 945-948).

Effects: (1) an ordinary launch preparation runs when the prepared image is over 24 hours old or Farhelm's version
changed (R-CNX5B), commits a new image and retires the old one, so one more superseded image is stranded each time. The
launch still succeeds, with `last_failure` `superseded image cleanup did not finish` (570-582). (2) A later Rebuild that
fails after capturing images leaves those staged images too, because its failure cleanup calls the same function
(390-394). R-JG8M4 says `the staged images are removed`.

R-FXS85 is about keeping the tag; it does not say other images may stay. R-APDPJ says superseded Farhelm-built images
are removed once no container uses them. Other early returns in the loop (label mismatch at 972-976, a refused
`image rm` or an image still present at 1008-1023) block the rest the same way. Recovery needs recipe Delete with
consent to forget the capture, and Delete is refused while hosts use the recipe.

Test gap: the tests that plant an absent tag plant it as the only retired image and check only that it is kept or
forgotten (`podman/tests.rs:1007-1041`; `podman/failure_tests.rs:1955-1980` and 2060-2165). None puts another image
after it.

Verify: put an absent tag ahead of an existing unused owned image ID in `retired_images` and run a successful lazy
preparation; the second image is never sent to `image rm`. Fix: on an absent tag, record `absent_capture`, keep the tag,
continue with the remaining images, and return UnconfirmedImageCapture after the loop; collect per-image errors the same
way.

Confidence: confirmed from source for the loop and the ordering; the trigger (a lost commit reply) is a case the code
itself handles.

Possible cover: R-FXS85 covers keeping the unanswered capture's tag. It says nothing about other images staying. R-APDPJ
and R-JG8M4 promise the removals that are skipped.
