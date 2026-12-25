# After an interrupted container build or launch, retries are refused for up to 15 minutes without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user quits Farhelm, or it restarts, while a container recipe is being built. When they launch again they get "an
interrupted image helper may still be starting; its ownership was retained". Rebuild and deleting the recipe say the
same. It works again 15 minutes after the interrupted attempt began, but nothing says that there is a wait or how long
it is. Deleting a session's container after an interrupted creation is refused in much the same way.

## Details

Bucket: `high`. It blocks launching with that recipe on that host and gives no hint. `other` can be argued, because it
clears by itself.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`reconcile_helpers` (`crates/farhelm-helm/src/environment/podman/build.rs:887-940`) refuses until `CREATE_SETTLE_SECS`,
15 minutes, after the recorded start. The container case is in `crates/farhelm-helm/src/environment/podman.rs`:
`destroy` (1751) and `create` (1505), whose messages also leave out the wait.

The wait itself is justified: an unanswered create command could still produce a container after Farhelm has looked for
it, and tests pin that. In one case it is not needed. `helper` (`podman/build.rs:773-848`) records the name and the
start time before it downloads the base, so quitting during the download starts the same wait although no create command
was ever sent.

Fix: say what happened and when to try again, for example 'An earlier build of this recipe was interrupted. Farhelm can
clean it up at 14:35; try again then.' Record the start of the create after the download, so that an interrupted
download causes no wait.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-G6YCY describes a similar wait for Tensorlake build sandboxes and does not cover containers or these
words.

An interrupted image pull is a common way into this state. The record of the helper container is made before the pull
starts (`crates/farhelm-helm/src/environment/build.rs:773` and 806), so a pull that breaks off, or a restart of the
computer during it, blocks the recipe although no container was ever asked for. Recording whether the create was sent
would free that case at once. `reconcile_helpers` runs at the start (443) and again on the failure path (386), so the
same text can appear twice in one message. The test
`interrupted_helper_send_retains_name_and_revalidates_collision_labels` pins only the case where the create was sent.

Delete container meets the same wait after a connection was lost while a container was being created. It answers "an
unanswered container create may still be running; the row was retained" (`destroy`,
`crates/farhelm-helm/src/environment/podman.rs:1716-1757`) for up to 15 minutes and never says to wait. The comparable
text for a sandbox says to try Delete sandbox again in a few minutes. The words should give the time when Delete will
work. R-S1AE1 keeps such entries for an explicit deletion and does not address the refusal.
