# Sandbox setup that can never succeed still tells the user to run setup again

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When setting up a sandbox host fails for good, for example because Tensorlake terminated the sandbox, the error tells
the user to delete the host and add a new one and then, in the same sentence, to run setup again to continue. If the
sandbox is gone from Tensorlake altogether, the only advice given is to run setup again, which fails the same way every
time.

## Details

Bucket: `other`. Contradictory or useless advice on an uncommon failure; nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-4/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1214`.

`execute_tensorlake_add` builds every failure as format!("{}; run setup again to continue", error)
(`tensorlake_add.rs:1214`) and publishes it on the failed step and as the run's message (:1215-1226). Permanent failures
reach it:

1. `create_recorded` in `crates/farhelm-helm/src/tensorlake/hosts.rs` (:455), on a name collision: 'a sandbox named X
   already exists, but this host has no record of asking for it. Delete this host entry and add a new host. Deleting
   this entry leaves the existing sandbox untouched', followed by '; run setup again to continue'. A rerun hits the same
   collision.
2. The same function when the recorded sandbox is Terminated (:534): 'Tensorlake terminated this sandbox: `<reason>`.
   Delete this host and add a new one', followed by the same suffix.
3. A recorded sandbox ID that Tensorlake answers with 404: `tensorlake_steps` deliberately continues without a build
   (`needs_snapshot`, `tensorlake_add.rs:1388`), then `create_recorded` returns the bare API error because its
   replacement arm requires `sandbox_id` to be none (`tensorlake/hosts.rs:460`). The user sees 'Tensorlake has no such
   sandbox or snapshot (HTTP 404)...; run setup again to continue' (text at `tensorlake/api.rs:240`). R-10Y8Q forbids
   replacing a recorded sandbox, so no rerun can succeed, and nothing here says to delete the host.

R-37D2V says the collision refusal tells the user to delete this host entry first; R-0GZCQ asks for a concrete,
actionable error. Some temporary failures also repeat themselves ('...run setup again.; run setup again to continue',
from :1391).

The collision test (`provisioning/tensorlake_add_tests.rs:2362-2368`) only checks that the text contains 'Delete this
host entry', so it passes with the contradiction present.

Route: Add host, Tensorlake sandbox, then setup or a setup rerun in any of the three states. Read from source, not run.

How to verify: assert the whole message in that test, and add a rerun with a recorded ID the fake no longer has.

Fix: append the suffix only to failures a rerun can clear (a typed permanent refusal would do), and give case 3 the
delete-this-host wording that `missing` in `tensorlake/hosts.rs` already uses.

Confidence: confirmed from source.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. There is one more
failure that a rerun cannot fix: an image that Farhelm cannot use. At that commit the suffix is added at
`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1238`.

Setup on an existing sandbox can find that its image does not run systemd (`NO_SYSTEMD`,
`crates/farhelm-helm/src/provisioning/tensorlake_backend.rs:7`) or that it already contains Farhelm's own data
(`check_copied_state`, `:202`). The message says to use another image and then 'run setup again to continue'. A rerun
keeps the same sandbox, so changing the recipe has no effect. The user has to delete the host and add it again, and
nothing says so.

The plan `replaced-key-keeps-sandboxes` (PR 6) marks errors that name their own next step, but only those from
`create_recorded` and `ensure_prepared`. These two come from the installation that follows, so they would keep the
suffix. They need the same mark and the words 'Delete this host and add a new one'.

Three reviewers reported this suffix independently, and one suggested `high`, because the visible instruction and button
lead nowhere. Confidence: confirmed from source, not run.
