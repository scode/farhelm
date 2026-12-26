# Starting a second supervisor fails with a reference to an obsolete spec file

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host's row once told the user to start Farhelm there with a command, or they found it in the help. Later the host
shows as unreachable for another reason, such as the network, and they run the command again. It warns that it is
"starting read-only" and then says the old root spec "allows at most one supervisor per user per host". There is no such
file on their machine. Nothing says that Farhelm is already running there, that this is fine, or to look at the
connection instead.

## Details

The warning is at `crates/farhelm-supervisor/src/service/core.rs:6867-6873` and the refusal at `core.rs:8880-8888`. The
root spec file it names has also been replaced by the module spec tree. A user gets the command from the remedy on an
unreachable host's row (`remote_supervisor_remedy`, `crates/farhelm-helm/src/manager.rs:7589-7611`).

Fix: when `supervisor run` finds the state directory held, print one line and stop: "Farhelm is already running on this
machine, so there is nothing to start. If the host shows as unreachable, check its connection in the Farhelm app." Drop
the citation.

Suggested bucket: `other`, because few people start the service by hand while it runs, and the outcome is harmless.

Confidence: confirmed from source.

Possible cover: R-HNJRC (`CONTRACT/hosts-supported-setup.md`) calls a supervisor started by hand best effort and says
"refusing with a clear message is enough". This message is not clear, so the rule supports the finding.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
