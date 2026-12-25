# A proxy set only in the shell's startup file is not used for containers, and nothing says so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user behind a company proxy has set it in their shell's startup file, as most guides say. Sessions on the machine
itself work. A container recipe on the same machine fails to download anything. Farhelm reads the proxy for containers
from another place, the account's systemd user manager. No screen says that it looked there, or that it found nothing.

## Details

Bucket: `other`. It affects only machines that need a proxy, and has a fix that the user has no way to guess.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`read_proxy` (`crates/farhelm-helm/src/environment/podman_probe.rs:1964-2010`) reads only the environment of the user
manager. Ordinary sessions also run the user's shell startup files (R-06JRG).

Fix: show on the container host's line which proxy containers will use, or that none is set. When a build's download
fails and no proxy was found, say where to set one, for example a file in `~/.config/environment.d/`.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-XJNJ2 names the user manager as the source. It does not say that the difference from ordinary sessions
is accepted.
