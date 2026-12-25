# Deleting a container with many files may stop after 30 seconds with nothing shown

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user deletes a container that has large volumes or many files, or that sits on a slow disk. After 20 seconds the app
says that the deletion carries on. Ten seconds later Farhelm gives up on the Podman command. The container stays in the
list and nobody is told why. While Podman is still removing it, the host may say "the container is changing state;
Farhelm connects once it is running", which is wrong for something being deleted.

## Details

Bucket: `other`. The user can press Delete again, and nothing they wanted to keep is lost.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`remove_container` (`crates/farhelm-helm/src/environment/podman.rs:606-635`) runs `podman rm --force --volumes` with the
ordinary command limit of 30 seconds (line 32). Image work gets 1,800 (line 33). The reply limit is 20 seconds, so this
failure always comes after the reply and reaches only the helm's log. `status` (1668-1700) gives 'removing' the same
'changing state' words as 'stopping'.

Fix: give removal a longer limit, keep the late failure where the host can show it, and word the 'removing' state as a
deletion.

Confidence: likely. The limits and words are confirmed from source, also on the main branch checked while recording. Not
observed: a removal that takes over 30 seconds, and what state Podman leaves after its client is stopped.

Possible cover: R-0Z07M and R-19PR4 specify the bound and the log. They do not accept a removal that can never finish.
`late-whole-environment-delete-failure-only-logged.md` covers the logging on the session route and does not mention the
30-second limit.
