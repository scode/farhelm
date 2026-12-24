# A dropped connection during sandbox setup is reported as an image that already contains Farhelm

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Before installing, Farhelm checks that a sandbox carries no copied Farhelm data. If the connection fails during that
check, the user is told that their image already contains Farhelm data and to use another one. The image is fine; trying
again is the right step.

## Details

Bucket: `other`. The check fails closed and only the advice is wrong; trying again works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-5/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: FILTER.md's rare, self-correcting glitches filter is close: the connection must drop
during one command, and setup then fails safely with a misleading message. It is not clear that it matches, because the
wrong diagnosis is stored with the failure until another attempt and sends the user to change a good image.

Location: `crates/farhelm-helm/src/provisioning/tensorlake_backend.rs:202`.

`check_copied_state` (`tensorlake_backend.rs:196-204`) runs a two-part file test through `require_shell` with the
'already contains Farhelm supervisor state' sentence as its context. `require_shell` uses that context for every nonzero
status (`crates/farhelm-helm/src/provisioning/backend.rs:1250-1274`), and `resolve_remote_status` returns SSH's own 255
as an ordinary status (`backend.rs:2020-2027`). So exit 1 (the state exists) and exit 255 (the connection failed) give
the same diagnosis; the status and ssh stderr only follow it as detail. Reached from snapshot preparation during Add
host or a sandbox launch (`crates/farhelm-helm/src/provisioning/snapshot_preparer.rs:94-96`), and from setup of a
sandbox with no recorded install (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1821-1825`). R-0GZCQ requires
a concrete, actionable error. The tests inject this refusal through the fake backend's own message, so they never run
the real command or its status handling. Verify: give SystemBackend a launcher whose child exits 255 and call
`refuse_copied_supervisor`. Fix: print a distinct status for 'state exists' and report anything else as a failed check.

Confidence: confirmed from source; not executed.

Possible cover: `FILTER.md`'s rare, self-correcting glitches filter is close: the connection must drop during one
command, and setup then fails safely with a misleading message. It is not clear that it matches, because the wrong
diagnosis is stored with the failure until another attempt and sends the user to change a good image.
