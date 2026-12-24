# Settings can say no leftover containers were found without having asked a container host

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After Farhelm starts, opening Settings -> Containers can report 'None found' under 'Containers not on this helm'
although a container host still holds leftover Farhelm containers. The host is silently skipped because its background
check has not finished, or because its last check failed. The list is not read again when the check finishes, so the
user is told there is nothing to clean up until they press Refresh.

## Details

Bucket: `other`. Cleanup information is wrong until the user presses Refresh; nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-environment-3/l4`, `gui-settings-env-1/f2`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-ABRRK (environment INTERNALS.md) says leftovers are found 'at usable cached places and
at every place an environment row references'. That describes where the helm looks, not a false 'None found'. R-TV9YX
(CONTRACT/environments-containers.md) says the list 'asks every container host at once', and the product part governs on
a disagreement (R-STXSN).

Location: `crates/farhelm-helm/src/environment/podman.rs:1059`.

`Podman::leftovers` (`crates/farhelm-helm/src/environment/podman.rs:1051-1064`) asks a host only if
`PodmanPlaces::runtime_observed` is true, or if an environment row or a recipe record references it (1062-1073).
`runtime_observed` (`crates/farhelm-helm/src/environment/podman_probe.rs:1090-1101`) reads only the in-memory check
cache, which is empty after every start and holds an error after a failed check. The settings page starts a round by
reading the leftovers first and only then asking for the checks
(`crates/gui/farhelm-gui/src/settings/containers.rs:187-196`), and follow() re-runs only the checks, never the list
(200-209). The other list reads are on Refresh and after a Delete (371). An empty successful answer is drawn as 'None
found' (536). The page's own doc says 'Only a successful listing can report that no leftovers were found', and the
server fails the whole listing when an asked host errors because 'a partial list would claim that the hosts it could not
ask have no leftovers' (`podman.rs:1046-1050`), but a skipped host makes exactly that claim with no sign. Route: start
the app with a registered container host that has no environment row or recipe record, do not open the launcher, open
Settings -> Containers. Existing GUI test `containers_tests.rs:147-183` pins 'None found' for an empty reply and one
read per opening, so it does not catch this. Not reproduced; source analysis only. Fix: list hosts with a stored place
claim too, or have the reply name the hosts not asked, or re-read the list when a check started by the round finishes.

Confidence: confirmed by source for the skipped host and the missing re-read; how often an unreferenced leftover exists
was not established.

Possible cover: R-ABRRK (environment `INTERNALS.md`) says leftovers are found 'at usable cached places and at every
place an environment row references'. That describes where the helm looks, not a false 'None found'. R-TV9YX
(`CONTRACT/environments-containers.md`) says the list 'asks every container host at once', and the product part governs
on a disagreement (R-STXSN).

The app can't tell a skipped host from an empty one. `Podman::leftovers` returns only a list of `ContainerLeftoverView`,
whose fields are `id`, `name`, `place`, `role` and `host` (`crates/farhelm-proto/src/environment.rs:457`). So a fix has
to add the skipped hosts to the reply, or read the list again after each host's check. On first opening, the host then
turns Ready on the same page while the false 'None found' stays next to it.

After a failed check, Refresh does not help and can make things worse. If a host goes offline and a check records that,
Refresh returns a successful list without that host's leftovers, which replaces the rows shown before. The user sees
them disappear without an error. A host that is asked and fails makes the whole listing fail visibly, so only a host
that was never asked is silent.
