# The notification about Pi and OMP conversation tracking hides the cause and the remedy

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Pi and OMP sessions need a small helper file that Farhelm installs on the host. If that file cannot be written, for
example because the disk is full, the user gets "Farhelm could not set up its conversation reporter for this launch, so
Restart will not be able to resume this conversation." The user is not told what failed or what to do, although Farhelm
knows the reason and fixing it would make the next launch work.

## Details

The error is caught, written to the supervisor's log and dropped at
`crates/farhelm-supervisor/src/service/core.rs:16316-16329`. The skip raised at `core.rs:3403-3411` carries no reason,
and the text at `crates/farhelm-supervisor/src/service/notifications.rs:258` is fixed. For Grok and Antigravity the same
kind of failure does include its reason (`notifications.rs:296-303`).

A second notification covers a helper file whose contents differ from the version Farhelm ships
(`notifications.rs:349-357`). It names no file. New launches do not cure it, because a file with other contents is never
overwritten (`crates/farhelm-supervisor/src/pi_extension.rs`, `materialize_asset`); only an empty or cut-short one is. A
missing file is written again, so by source, deleting that file and launching again should help, and the user is not
told.

To verify, make the helper file's folder unwritable for a test supervisor and start Pi.

Fix: carry the reason into the first notification, as is done for Grok and Antigravity. In the second, name the file and
say what to do with it, or let Farhelm put its own file back.

Suggested bucket: other. The session runs and only its Restart is lost. Confidence: confirmed from source for the words
and the dropped reason; the remedy for the differing file was read and not tried.

Possible cover: R-S25PS asks a notification to say what the user can do, and allows naming only the loss when nothing
can be done. R-KX083 specifies the OMP notification without mentioning a remedy. An empty or cut-short file is repaired
at the next launch since triage outcome `torn-pi-omp-extension-never-repaired.md`, which did not change these words for
other causes.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
