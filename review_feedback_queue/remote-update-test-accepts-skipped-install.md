# The other-distribution provisioning test cannot tell whether Update replaced the program

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The automated check that updates Farhelm on a machine with a different Linux distribution would still pass if the update
left the old program in place. A regression where remote updates report success without updating would not be caught
there.

## Details

Bucket: `other`. Test coverage only; no product defect was shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-6/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning.rs:15612`

In `real_provisioning_case` the remote branch after UPDATE (comment starting at `provisioning.rs:15614`) asserts nothing
and argues that 'the hash guard would have skipped an identical one, so a completed run means bytes moved'. A run's
Completed status does not show that: the upload and install actions return `ActionOutcome::Skipped` when the host's hash
equals the payload's (`crates/farhelm-helm/src/provisioning/backend.rs:1649` and 1712), the run loop records
`StepStatus::Skipped` (`crates/farhelm-helm/src/provisioning/service.rs:3895`), and it then sets `RunStatus::Completed`
whatever mix of completed, skipped and degraded steps it saw (`service.rs:3916`). The test reads only completed.status
(15612), never the upload or install step's status. The later evidence (reconnect, the old session still operable) is
equally true when the old binary was restarted. So a payload source that kept serving the first binary, or an install
wrongly skipped, would pass on the remote leg. The self-directed shapes compare the installed file's hash (15626) and
are not affected.

Fix: on the remote leg assert that the upload and install steps are `StepStatus::Completed` rather than Skipped, or read
the installed file's hash through `SystemBackend::metadata_on_target`, as the uninstall leg already reads the host back
with `inspect_uninstall`.

Confidence: confirmed from source.
