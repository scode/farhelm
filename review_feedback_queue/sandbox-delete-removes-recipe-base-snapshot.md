# Deleting a sandbox also deletes the user's own snapshots of it, even a recipe's base

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user makes their own snapshot of a Farhelm sandbox with Tensorlake's tools and uses it as a recipe's base. When they
later delete that sandbox in Farhelm, the snapshot is deleted too. The confirmation says that snapshots go, but not that
a recipe depends on one. The recipe's next Rebuild then has no base.

## Details

Bucket: `highest`. A snapshot the user made, possibly a recipe's only base, is destroyed. Uncertain: both confirmations
say that snapshots go, which argues for other, but neither says that a recipe uses one as its base, so the higher bucket
is used.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-tensorlake-2/l7`, `helm-tensorlake-3/l9`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-ZSN74 (CONTRACT/tensorlake-hosts.md) says 'Removing a recorded sandbox terminates it and
deletes all its snapshots', with the reason 'Suspend snapshots outlive their sandbox and keep billing.' R-AGMPB
(CONTRACT/environments-recipes.md) says 'Delete asks plainly before terminating an unowned sandbox and deleting its
snapshots.' The deletion itself is specified and disclosed; the reason covers suspend snapshots only, and neither rule
considers a user-made snapshot or one in use as a recipe's base.

Location: `crates/farhelm-helm/src/tensorlake/hosts.rs:683`.

`hosts.rs:683-687` selects every snapshot whose `sandbox_id` is the host's, with no exception for recipe bases (the
recipe sweep in `build.rs` keeps recorded snapshots). A recipe built from that base keeps its built snapshot, but its
next Rebuild has no base.

Confidence: confirmed by source for the deletion; the user-made snapshot is a step taken outside Farhelm.

The same happens when deleting a leftover under Settings, Tensorlake, Sandboxes not on this helm: `sweep_orphan`
(`crates/farhelm-helm/src/tensorlake/orphans.rs:293`) deletes every snapshot whose `sandbox_id` is the leftover's.
`delete_orphan` checks only sandbox names (`known_sandboxes`), so it neither spares nor mentions a snapshot that a
recipe on this helm names in `RecipeBase::TensorlakeSnapshot`. The recipe keeps its already built snapshot (R-8T4SM), so
existing hosts and new sandboxes go on working until a Rebuild.

What the user is told: the host question reads 'Delete the whole sandbox? Every session, running process, file,
checkout, unpushed change and snapshot in it will be permanently removed. This cannot be undone.' (pinned at
`crates/gui/farhelm-gui/src/hosts/environment_tests.rs:311`). The leftover question says 'Its files, sessions and
snapshots will be deleted.' (`crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:338`).

To verify, snapshot the leftover in the `orphans.rs` fixture, save a recipe with that ID as its base and delete the
leftover. Fix: before either sweep, keep snapshots that a recipe on this helm uses as its base, or name that recipe in
the question.

Possible cover: R-ZSN74 (`CONTRACT/tensorlake-hosts.md`) says 'Removing a recorded sandbox terminates it and deletes all
its snapshots', with the reason 'Suspend snapshots outlive their sandbox and keep billing.' R-AGMPB
(`CONTRACT/environments-recipes.md`) says 'Delete asks plainly before terminating an unowned sandbox and deleting its
snapshots.' The deletion itself is specified and disclosed; the reason covers suspend snapshots only, and neither rule
considers a user-made snapshot or one in use as a recipe's base.
