# The endpoint field on an SSH host suggests a loopback address without saying whose

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You run a model gateway on your own computer at `http://127.0.0.1:8080`. In the settings of a remote host you choose API
endpoint for Claude Code, and the empty field shows that very address, so you enter it. The save succeeds. Every new
session on the host then fails to connect, because there `127.0.0.1` is the remote machine. Nothing on the page says
where the address is used, or that the Tunnels page next to it can bridge the gap.

## Details

`URL_PLACEHOLDER` is `http://127.0.0.1:8080` (`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:89`). The
field's only help is the hover text "The endpoint's base URL" (`:854`); the page's `INTRO` (`:91`) and the agents' help
(`:149`, `:165`) do not say where the address is resolved. The recipe editor uses the same example but explains it: "can
point to a tunnel port, such as http://127.0.0.1:8080"
(`crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:369`, `:442`). The Tunnels page describes mapping a
port on the host to a service reachable from this machine (`hosts/settings/tunnels.rs:30`) without mentioning endpoints.

Fix: say under the field that the address is opened from this host, and that a service on this machine needs an entry
under Tunnels first. A non-loopback example would also do.

Confidence: confirmed from source for the wording; how many users run a gateway on their own computer is a judgment.
Suggested bucket: `other`: a confusing setup failure with an answer one page away. Possible cover: none found (R-4GJDX
and R-WTKZZ describe the fields only).

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
