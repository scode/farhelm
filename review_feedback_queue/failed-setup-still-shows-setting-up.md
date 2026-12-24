# After a sandbox's first setup fails, its host still says it is being set up and retrying

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the first setup of an added sandbox fails before Farhelm has checked the sandbox, the host's details still say
Farhelm is setting it up, under the status 'Unreachable, retrying'. Neither is true: setup has ended and Farhelm will
not connect until the user runs setup again. The failed run does show its own message, so the screen says both.

## Details

Bucket: `other`. Misleading status and a Retry that does nothing, but the failed run in the same row shows the real
error and the remedy.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-tensorlake-4/l2`, `helm-tensorlake-5/f9`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-W601X (tensorlake INTERNALS.md) says 'an initial failure keeps the explicit hold too'.
It says nothing about the text shown.

Location: `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1204`.

Start of setup holds the connection with `HostState::Unreachable` and `last_error` 'Farhelm is setting up this
Tensorlake sandbox' (`tensorlake_add.rs:1159-1163`). The failure path releases the hold only if both install coordinates
are saved (:1204-1212), so an earlier failure keeps the hold, and nothing on this path publishes another state. Keeping
the hold is intended (the comment there); the stale words are the defect. The GUI prints the phase as 'Unreachable,
retrying' (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, words) and `last_error` verbatim as the evidence line
(:514-519), with no remedy (:692). The row's details use it (`crates/gui/farhelm-gui/src/hosts.rs:990`) whatever the
run's status. After a helm restart the durable gate replaces it with a correct sentence
(`crates/farhelm-helm/src/manager.rs:5914`, `initial_setup_refusal`), so only the running helm is wrong.

Route: Add host -> Tensorlake sandbox -> confirm, with a create or build that fails; then open the host's details in
Hosts.

Test gap: the copied-state test in `crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs` (around :3832)
releases the hold by hand before checking the state, so in the part the reviewer read nothing asserts what is shown
while the failure hold remains.

Fix: on failure with coordinates missing, replace the held state's message with `initial_setup_refusal()`, or release
the hold and let the durable gate at `manager.rs:5914` publish it; that gate refuses before any dial.

Confidence: confirmed from source, not observed running.

Retry does nothing in this state and still reports success. Under a hold the actor's publications are dropped
(`manager.rs:7398-7403`), and the actor only parks: it reads the next nudge and loops back to the same hold
(`manager.rs:4917-4929`). `nudge_now` sends that nudge and returns a ticket without clearing the hold
(`manager.rs:3833-3895`), and the GUI keeps offering Retry (`hosts/offers.rs`). Only a running setup replaces the phase
words (`hosts/progress.rs`, status()), so a failed run shows the stale ones. The failed step list, with the real error
and 'run setup again to continue', is in the same opened row.

The tests that look at this text after a failed setup (`tensorlake_add_tests.rs:3835`, 3846) call `release_hold`
themselves (3834) or restart the helm first. After a restart the host shows 'initial Tensorlake setup has not passed the
supervisor state check; run setup again to continue' (`crates/farhelm-helm/src/environment/mod.rs:379`).

Possible cover: R-W601X (tensorlake `INTERNALS.md`) says 'an initial failure keeps the explicit hold too'. It says
nothing about the text shown.
