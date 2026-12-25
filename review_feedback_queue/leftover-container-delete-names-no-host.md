# A leftover container is deleted for good knowing only its generated name

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After an interrupted launch, Settings, Containers lists the containers that were left behind. Each row is a generated
name such as `farhelm-sess-k7q2-rust-1a2b` with a Delete button. The question that follows repeats the name and warns
that every session, file and unpushed change will be permanently removed. Nothing says which machine the container is
on, whether it held a session or only helped to build an image, when it was made, or whether it is running. The user has
to delete blind, leave it there, or log in to each host and look with Podman.

## Details

Bucket: `high`. The action cannot be undone and the user lacks the facts needed to decide. It would be `highest` if a
container holding real work were shown to be deleted because of this. No such case was established, and the question
does state the consequence.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`leftover_row` (`crates/gui/farhelm-gui/src/settings/containers.rs:434`) draws only `row.name`, and `ask` (287-335) puts
only the name in the question. The reply already carries more: `ContainerLeftoverView` has `place` (the host), `role`
(`session`, `build` or `prepare`) and `host` (`crates/farhelm-proto/src/environment.rs`, around line 486), filled in by
`Podman::leftovers` (`crates/farhelm-helm/src/environment/podman.rs:1112`). The recipe label is read during discovery
and dropped in `list_owned` (1764-1810). Creation time and state are not in the view.

Names do not help. A session container's name holds the helm's tag, a recipe slug and four random characters
(`sandbox_name`, `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:146`), and a build helper's holds its role, the
tag and a UUID (`podman/build.rs`, `helper`). Neither names the machine, so leftovers of one recipe on two hosts look
alike. A build helper, which holds no user work, gets the same warning about unpushed changes as a session container.

The matching Tensorlake list shows state, 'from another helm' and the creation time
(`settings/tensorlake_sandboxes.rs:446-457`, R-PQ18N), and Hosts names a container '<recipe> container on <host>'
(R-G5AX6).

Fix: show the host's name, the recipe and in plain words what the container was for, in both the row and the question.
Leave the unpushed-work warning out for a build helper. Add creation time and state to the view as the sandbox list has
them.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-DNXMR requires the list and a confirmed Delete 'following the sandbox-leftovers pattern', which
supports this finding. The planned `containers-leave-nothing-behind` names hosts that were not asked or failed, and
leaves the rows alone. The heading's misleading words are recorded separately in
`leftover-heading-says-not-this-helm.md`.
