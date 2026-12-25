# A container image's own PATH and environment settings are missing in its sessions

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user bases a recipe on their team's image, which puts tools in /opt/tool/bin and sets PATH and other variables in its
Containerfile. With `podman run` everything works. In a Farhelm session the agent reports that the commands do not
exist. Neither the recipe form nor the documentation says that such settings are ignored, so the user suspects the
image.

## Details

Bucket: `high`. Bringing an image with tools in it is the purpose of a container recipe, and setting PATH this way is
common.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

Sessions run under a systemd user service in the container. The service's PATH is built by Farhelm from the fixed base
in `crates/farhelm-helm/src/units.rs:43` (`/usr/local/bin`, `/usr/bin`, `/bin`) and what the login shell reports. The
image's own environment belongs to the container's first process. Farhelm passes only the proxy variables on, through
`environment.d` (`crates/farhelm-helm/src/environment/podman.rs`, around 772-870).

Fix: read the image's environment while building, and write the variables that are safe to pass on into the same place
as the proxies, with PATH joined to Farhelm's own. At the least, say in the form's note that ENV settings are not used
and that they belong in `/etc/profile.d` or the shell's startup file.

Confidence: likely. PATH is confirmed from source, also on the main branch checked while recording. For other variables
the premise is the project's own internal rule R-ARS4Z, that the environment of a container's first process does not
reliably reach its user manager. No container was run.

Possible cover: R-ARS4Z explains the mechanism for proxies and does not accept the loss of the image's variables.
