# A stopped container cannot be resumed while its host's own Farhelm is not connected

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm lets the user launch a container session on a machine where Farhelm itself is not running, is a version it
cannot talk to, or now belongs to another Farhelm, as long as Podman there works. If that container later stops, for
example after a reboot, Farhelm does not start it and offers no Resume. It says it is waiting for the container host to
reconnect, which may never happen, although it is talking to that machine's Podman at that moment.

## Details

Bucket: `high`. A stopped container session cannot be resumed from Farhelm for as long as the host's own Farhelm stays
unavailable, although its Podman answers. Files are kept and there are ways around it, so other is arguable; how common
such hosts are is not established, so the higher bucket is used.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-2/l5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-JXX48 and R-3B3G0 state the gate ('only while its container host is connected') without
a reason, and do not say whether a host that answers through Podman but has no connected Farhelm counts as disconnected.
They conflict with R-EC0HD, R-31EF2 and R-A7PQ3.

Location: `crates/farhelm-helm/src/manager.rs:5383`.

Is it intended? The gate is deliberate; its effect on a host whose Farhelm stays unavailable is not addressed anywhere
the reviewer looked.

- `manager.rs`, Stopped arm (from 5371): `place_connected` requires the container host's supervisor state to be
  Connected. Its comment says `Only a missing place connection hides Resume`.
- R-JXX48: one automatic start `for Podman only while its container host is connected`;
  `waiting_for_place means the required place host is disconnected`. `manager/CONTRACT.md:391-393` repeats that only
  place availability decides it. R-3B3G0: `while connected to its container host`. None gives a reason, and none says
  that a host reachable through Podman but without a connected Farhelm counts as disconnected.
- `stopped_container_waits_for_its_place_connection_before_starting` (`manager.rs:17885`) asserts the gate with an
  Unreachable place: `an unavailable place authorizes no start`. In that fixture the provider is scripted, so it does
  not notice that the Stopped answer had to come from the same host.

Why it is wrong: R-31EF2 covers container hosts `including on hosts without Farhelm installed`. R-EC0HD says an
admission refusal `still allows existing containers to use the place's command route`, and R-CWJ7Q says such a host can
still serve its existing containers. R-A7PQ3 (`environment/INTERNALS.md`) names the case outright:
`A matching actor is unreachable when the host only runs Podman, and that is not a mismatch.` `podman_probe.rs`'s own
tests treat a host without a supervisor as usable for new containers:
`ordinary_identity_mismatch_refuses_container_admission` uses `place-without-supervisor.test`, unreachable, and expects
fresh() to succeed. The launcher offers a container host on its Podman check alone
(`crates/gui/farhelm-gui/src/launcher/request.rs:172-187`; `destination_rows.rs:72-73`, 129-130), and only Duplicate,
IdentityMismatch and IdentityUnverified refuse new container work on the helm (`podman_probe.rs`,
`ordinary_identity_refusal` 1514-1527).

Effect: the GUI withholds Resume in Hosts and in the session list (`hosts/offers.rs`, `lifecycle_of` and resumable;
`session_list/environment.rs`), treats a launch on the container as unavailable (`launcher/launch/wake_state.rs`), and
says `Waiting for its container host to reconnect` (`environment_ui.rs:1485-1489`); the helm's refusals say
`Wait for the container host to reconnect` (`environment/mod.rs`, `stopped_refusal`). The start itself needs no such
connection: `change_with_manager` and `Podman::change` use only the place's Podman route.

Fix: gate on the place's Podman route having answered (the Stopped answer already proves it), or let Resume through when
it has, and align R-JXX48.

Confidence: confirmed from source for the gate, the admission and the withheld Resume, not observed in execution; not
established is how a host without Farhelm first gets into the list through the GUI, though VersionSkew and
OwnedElsewhere arise on ordinary hosts.

Possible cover: R-JXX48 and R-3B3G0 state the gate ('only while its container host is connected') without a reason, and
do not say whether a host that answers through Podman but has no connected Farhelm counts as disconnected. They conflict
with R-EC0HD, R-31EF2 and R-A7PQ3.
