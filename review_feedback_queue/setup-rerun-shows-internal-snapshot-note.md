# Running a sandbox's setup again shows a step note in internal words

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A sandbox's setup fails after the sandbox was already asked for, and the user runs setup again. Under the snapshot step
they read 'recover the host's recorded prepared-snapshot create'. It looks like an instruction, and nothing on the
screen does it. What it means is that the sandbox already exists or was already requested, so no snapshot is needed.

## Details

The text is set at `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1604-1610` with the step marked as skipped.
The Hosts panel draws every step's message, whatever its status (`Surface::lines` in
`crates/gui/farhelm-gui/src/hosts/progress.rs`). The sibling path in the same file says 'the host's sandbox already
exists; no snapshot build is needed'.

A fix uses wording of that kind here.

Confidence: confirmed from source.

Suggested bucket: `other`. It is confusing text on a recovery path that otherwise works.

Possible cover: None found.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
