# A leftover container on a machine added twice is listed twice with identical rows

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If two host entries reach the same machine and account, one leftover container shows as two rows with the same name. The
rows do not name the host, so it looks like two containers to delete.

## Details

Bucket: `other`. A confusing duplicate row with no loss; deleting either row removes the one container and the other
goes away.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-31EF2 limits new containers and image builds to one entry per machine and account, not
this listing.

Location: `crates/farhelm-helm/src/environment/podman.rs:1087`.

leftovers() asks every place whose cached check succeeded (`podman.rs:1058-1061`). A second entry for the same machine
and account is refused new work but keeps a successful cached result
(`crates/farhelm-helm/src/environment/podman_probe.rs:1462-1500`, `runtime_observed` 1090-1101), so both entries are
asked and both return the container. The loop over discovered places (`podman.rs:1087-1121`) drops a second route only
for containers a host row records (`binding.place_host` != place, 1101); an unrecorded container is pushed once per
route, with no dedupe by container ID. The GUI row draws only the name
(`crates/gui/farhelm-gui/src/settings/containers.rs:447`). Deleting either row removes the container, and the list is
read again after a successful Delete (`containers.rs:371`), so the extra row then goes away. The existing test
`the_listing_asks_its_container_hosts_concurrently` (`crates/farhelm-helm/src/environment/podman/tests.rs:2207-2258`)
models exactly this, one container ID behind two entries with one identity, and asserts two rows, so it fixes the
behavior in place while claiming to test only concurrency. Not reproduced; source analysis. Fix: keep one row per
container ID when the places share a machine and account, preferring the entry that holds the claim, and give that test
two distinct identities and IDs.

Confidence: confirmed by source; needs a duplicate host entry whose check succeeded.

Possible cover: R-31EF2 limits new containers and image builds to one entry per machine and account, not this listing.
