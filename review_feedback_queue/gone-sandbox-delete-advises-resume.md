# Deleting a session of a sandbox that no longer exists warns about destroying its files

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user deletes a sandbox in Tensorlake's dashboard, or removes a container with Podman. Its session stays in Farhelm,
and the host says that the machine was deleted outside Farhelm and that its entry can be deleted.

When the user deletes the session, the question says that Farhelm can't reach the sandbox, that all its files, unpushed
changes and snapshots will be destroyed, and that resuming it first avoids this. The user hesitates over a harmless
cleanup, or concludes that the sandbox still exists somewhere.

## Details

Bucket: `other`. Nothing is lost; the question contradicts what the host says.

Both providers recognise the missing machine (`crates/farhelm-helm/src/tensorlake/hosts.rs:112`,
`crates/farhelm-helm/src/environment/podman.rs:1680`) and make the host unreachable with an error text that says so. The
window sees only "not connected", so `lane` (`crates/gui/farhelm-gui/src/session_list/environment_delete.rs:127`) picks
the Delete of the whole environment with its one fixed warning (`whole_delete_warning`,
`crates/gui/farhelm-gui/src/environment_ui.rs:1335`). The Delete itself works, because a machine that is already gone
counts as deleted.

Rules: R-BPR6W (`CONTRACT/tensorlake-hosts.md`) covers the host's advice. R-HE8FA
(`CONTRACT/environments-sandbox-sessions.md`) specifies the warning for a suspended or disconnected sandbox.

Fix: push the fact that the machine is gone as a value of its own, and word the question for it, for example "This
sandbox no longer exists. Deleting removes its sessions from the list, and any snapshots Tensorlake still holds." The
snapshots matter: Tensorlake can still hold some, so the question must not say that nothing remains.
`reconnecting-environment-delete-gives-wrong-advice.md` is about the same warning while the machine does exist.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
