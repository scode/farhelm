# A recipe switched to a container image keeps a snapshot nothing can remove

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user built a Tensorlake snapshot and then changed the recipe's base to a container image. The snapshot stays in
their Tensorlake account, where Farhelm's own texts say that snapshot storage bills. To remove it they have to delete
the recipe and type it in again, or switch the base back and pay for another build, which leaves a snapshot again.

## Details

Bucket: `other`. The switch is uncommon and the cost is probably small.

This is what remains of a finding whose first part, the advice to rebuild a snapshot that can't be rebuilt, was triaged
and fixed (the triage outcome with this file's name). The whole-product user-experience review at the reviewed commit
added this part after that triage, and nobody has decided it.

A snapshot is removed only when a later build replaces it or when the recipe is deleted, and this base can no longer be
built on Tensorlake. If an older cleanup is pending, the row also promises that Farhelm will try again 'on the next
build', which cannot happen for this base (`snapshot_status` in `crates/gui/farhelm-gui/src/settings/recipes.rs`).
`leftover-build-cleanup-no-retry.md` is about the same cleanup line, but not about container bases.

A fix says that the snapshot is left from the previous base and is not used, and offers to delete it. R-8T4SM says that
a base change keeps the snapshot until a rebuild replaces it, and R-M56KF withholds Tensorlake actions for a container
base. Neither accepts a snapshot that nothing can remove.

Confidence: confirmed from source, not run. That the snapshot bills rests on Farhelm's own texts.
