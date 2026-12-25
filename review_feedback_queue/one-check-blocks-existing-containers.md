# One failed container host check cuts off the containers already running there

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A container host has sessions running in containers. Something changes that matters only for making new ones, for
example the machine's proxy settings cannot be read. The next check fails. From then on Farhelm refuses to reconnect to
the existing containers after a dropped connection, and also refuses Suspend, Resume and Delete. The agents still run,
but the user cannot reach them until the check passes.

## Details

Bucket: `high`. It is rare, and severe when it happens, since working sessions become unreachable. Nothing is lost, and
a connection that is already open is not cut.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`probe_inner` (`crates/farhelm-helm/src/environment/podman_probe.rs:1777-1960`) makes one result out of everything: the
operating system, Podman's version, rootless mode, cgroups, the proxy values and the user manager. A completed check
that failed replaces the earlier success, and `runtime` (1163-1218) then returns the failure.

Connecting goes through that gate (`crates/farhelm-helm/src/access.rs:462`), and so does every Podman command (`place`,
`crates/farhelm-helm/src/environment/podman.rs:242-262`).

Fix: separate 'this is the same machine and account, and Podman answers' from 'new containers can be made here'.
Existing containers should need only the first.

Confidence: confirmed from source, and unchanged on the main branch checked while recording. Which requirement most
often changes on a real host was not studied.

This contradicts R-CWJ7Q, which says that a host refused for new work can still serve its existing containers through
the place's command route. The documentation also says that they stay reachable.
`uninstalled-podman-blocks-recipe-delete.md` meets the same gate.
