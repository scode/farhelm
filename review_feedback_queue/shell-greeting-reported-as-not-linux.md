# A greeting printed by the shell makes a Linux host "not Linux"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some people's `.bashrc` prints a greeting even for non-interactive commands. When such a machine is checked for
containers, the greeting is mixed with the answer, and Farhelm says "containers require a Linux host" about a Linux
machine. The user has no way to guess that an echo in a startup file is the cause.

## Details

Bucket: `other`. It is a rare setup, and only containers are blocked.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`probe_inner` compares the whole output of `uname -s` with 'Linux'
(`crates/farhelm-helm/src/environment/podman_probe.rs:1777-1792`) and shows the bare sentence when it differs, without
the output that was received.

Fix: when the output has more than one line and ends with 'Linux', say that the machine's shell startup file prints text
and that this must be stopped for non-interactive commands. Otherwise show what was received.

Confidence: likely. The comparison is confirmed from source, also on the main branch checked while recording. Whether an
existing connection to such a host stays up was not checked by running it.

Possible cover: R-H3RQE concerns the same kind of text during a host's connection and applies to Hosts only.
