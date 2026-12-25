# When the machine that runs a container is off, the message never names that machine

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Sessions run in containers on a remote Linux machine. That machine is switched off, or the laptop is off the VPN. The
session card names the container, says that it is not responding, and gives the reason "the connection attempt did not
complete within 20s: checking host status". "Host" here means the container. The user looks for a fault in the container
or in Podman instead of switching on the machine.

## Details

Suggested bucket: `other`. The user is sent to look at the container, but the machine's own entry shows that it is
unreachable too.

Before each attempt the helm asks the provider for the container's status, inside the attempt's 20 seconds
(`crates/farhelm-helm/src/manager.rs:5928-5945` and 205). For Podman this runs a command on the machine over SSH with a
limit of 30 seconds (`crates/farhelm-helm/src/environment/podman.rs:32`), and no `ConnectTimeout` is set, so with a
silent machine the attempt's limit always comes first. `timeout_detail` then returns the fixed words
(`crates/farhelm-helm/src/manager.rs:4577-4580`). The better sentence, "Farhelm could not ask the container host whether
the container is running" (`crates/farhelm-helm/src/environment/podman.rs:1706`), appears only when SSH fails quickly.

Fix: for a container on another machine say "Build machine, which runs this container, did not answer", using that
machine's display name and, where it is known, its own connection state. A manager test pins the fixed words.

Confidence: confirmed from source for the limits and the wording.

Possible cover: R-6Y9YG asks for the last observed stage on expiry and does not address which machine is meant.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
