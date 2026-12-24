# A container the user starts from a Farhelm-built image is offered for deletion as a Farhelm leftover

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm marks the containers it makes so it can offer to clean up lost ones. The same marks end up inside the images it
builds. If the user starts their own container from such an image, or from an image they saved from a container session,
Settings -> Containers lists it under 'Containers not on this helm' with a Delete button that removes it with its files.

## Details

Bucket: `other`. The user must start a container from a Farhelm-built image, then confirm deleting it by its own name
under a warning that everything in it goes, so the loss is what they agreed to. It could be argued as highest, because
Farhelm wrongly presents the user's own container as its leftover.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-DBW0W calls the labels ownership labels and requires both before asking to delete a
leftover; it does not consider labels inherited from an image.

Location: `crates/farhelm-helm/src/environment/podman.rs:1792`.

run() puts farhelm.helm, farhelm.role and farhelm.recipe on each container (`podman.rs:655-661`). commit() adds only
farhelm.artifact (729-737), and retirement requires farhelm.helm and farhelm.recipe on the resulting image
(`podman/build.rs:972-976`), so the code itself relies on a commit copying the container's labels into the image.
farhelm.role is copied the same way. A container started from that image without label options inherits all of them.
`list_owned` accepts any container whose helm label is this helm's and whose role is session, build or prepare
(`podman.rs:1792-1810`), and `delete_leftover` rechecks the same labels plus the absence of a row, recipe or running job
(1008-1040). Neither checks the reserved name, although every container Farhelm makes is named farhelm-sess-...,
farhelm-build-... or farhelm-prepare-... (`store/podman.rs:307`, `build.rs:784`). Removal is
`podman rm --force --volumes`.

R-DBW0W calls these labels `Farhelm's reserved Podman ownership labels` and treats them as proof of ownership; it does
not consider labels inherited from an image. R-DNXMR's list is for `Containers not on this helm`, which such a container
is not.

Mitigation: the row and the question show the container's own name, and the question warns that everything in it is
removed (`settings/containers.rs:311-316`), so the user has to confirm a name they may recognize. Nothing removes it
automatically.

Test gap: no test in `podman/tests.rs` or `podman/failure_tests.rs` lists a container with inherited labels and an
ordinary name.

Verify: give the listing fake a container named `my-debug` with the helm label and role `prepare`; it is listed and can
be deleted. Fix: also require the reserved name for the role in `list_owned` and `delete_leftover`, or clear
farhelm.role when committing (`--change LABEL farhelm.role=`), keeping the name check for images already built.

Confidence: likely. The missing name check and the reliance on copied labels are confirmed from source; that a container
inherits its image's labels is standard Podman behavior, not observed here.

Possible cover: R-DBW0W calls the labels ownership labels and requires both before asking to delete a leftover; it does
not consider labels inherited from an image.
