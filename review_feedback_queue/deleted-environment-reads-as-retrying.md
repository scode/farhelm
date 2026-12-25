# A sandbox or container deleted outside Farhelm reads "Connecting" and then "Unreachable, retrying" for good

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user deletes a sandbox in Tensorlake's console, or removes a container with Podman, and comes back to Farhelm. The
host reads "Connecting" for about a minute and then "Unreachable, retrying" for good. They reasonably wait for it to
return. Only the details, or the small line on a session's card, say that it was deleted outside Farhelm and that the
entry should be deleted.

## Details

Suggested bucket: `other`. The remedy exists one press away, and nothing is lost.

The provider's answer that the environment is missing becomes an ordinary failed attempt
(`crates/farhelm-helm/src/manager.rs:5997-6011`), so the host goes through all seven attempts and is then checked every
45 seconds. The words for an unreachable host are one phrase (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`,
about 43-74), used by Hosts, the rail and the attention list. The texts with the advice are at
`crates/farhelm-helm/src/tensorlake/hosts.rs:117` and `crates/farhelm-helm/src/environment/podman.rs:1682`. The test
`a_deleted_sandbox_is_unreachable_with_the_remedy` pins the seven checks.

Fix: settle on the first such answer, word the state as gone, for example "Deleted outside Farhelm", and offer Delete on
the row. Keep the slow background check in case the answer was wrong.

Confidence: confirmed from source.

Possible cover: R-BPR6W (`CONTRACT/tensorlake-hosts.md`) makes the host unreachable "with the advice to delete it" and
R-JPHQX fixes the words. Neither accepts the retry wording for this case or the advice staying hidden, and a change
touches both. The session card's false sentence that the session is still running is covered by
`unavailable-card-claims-session-running.md`.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
