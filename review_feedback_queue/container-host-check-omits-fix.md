# Container host check failures do not say how to fix them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user adds a host as root@server and reads "Podman is not rootless". They have installed Podman exactly as told. The
remedy, to add the host with an ordinary account, is not mentioned. Another user has Podman in a directory that only
their login shell knows, and reads "could not find Podman on this host", although `podman` works when they log in.

## Details

Bucket: `other`. Setup messages that a person new to Podman cannot act on; the documentation helps in part.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

The sentences are in `validate_info` (`crates/farhelm-helm/src/environment/podman_probe.rs:2014-2050`) and `probe_inner`
(1777-1960). Podman is looked for with `sh -c 'command -v podman'` (1811 and before), which uses the short PATH of a
non-login SSH command.

Fix: add the next step to each. For root: 'Farhelm needs rootless Podman. Add this host with an ordinary account in
place of root.' For a missing Podman: say how to install it, and that it must be on the PATH of non-interactive
commands, for example in /usr/bin.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-CWJ7Q asks that the reason be shown. The reasons are shown, but do not help. The lingering warning on
newer versions already pairs its reason with an action.
