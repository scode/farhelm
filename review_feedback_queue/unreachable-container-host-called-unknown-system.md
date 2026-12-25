# A container launch on an unreachable host says its operating system could not be identified

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A container host has just gone offline, or its SSH key was refused. The last check still said that it was usable, so the
user launches there. The launch fails with "could not identify the container host's operating system". This suggests a
problem with Linux on that machine. The real reason, for example that the connection timed out, is known to Farhelm and
left out.

## Details

Bucket: `other`. It appears only between the host's failure and the next check; the reason can be found in Settings.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`run` (`crates/farhelm-helm/src/environment/podman_probe.rs:1728-1772`) keeps the SSH cause for the desktop app's own
display and leaves the bare sentence as the error's message. `ready` (1071-1088) returns that bare message, which a
launch and a Rebuild show. After a Rebuild it is also kept as the host's failure reason.

The split is deliberate: a comment there says that only the local view may include the actual error. A fix can keep this
and still use true words: 'Farhelm could not reach this container host', or the desktop text where the reader is local.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-Q0BDK concerns where detailed evidence is shown. It does not accept a sentence that names the wrong
problem.
