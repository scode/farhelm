# A recipe switched to a container image tells the user to rebuild a snapshot that cannot be rebuilt

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After you change a recipe that has a Tensorlake snapshot to a container image base, its row says "Base changed since
this snapshot was built; rebuild it to apply the change", then says the base cannot run on Tensorlake and offers no
rebuild button.

## Details

Bucket: `other`. Misleading words with no harm beyond confusion.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-2/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-1Q83D (CONTRACT/environments-recipes.md) requires the warning that the base changed, for
any base, but not the instruction to rebuild.

Location: `crates/gui/farhelm-gui/src/settings/recipes.rs:347`.

snapshot_status (crates/gui/farhelm-gui/src/settings/recipes.rs:347-364) pushes the base-changed and packages-changed
warnings, both worded as an instruction to rebuild, whenever the recipe differs from the snapshot, without asking
snapshot_place_runs(view). At recipes.rs:421-428 it adds the unsupported-base line and sets action = None. The helm
refuses such a build too (R-M56KF). The old snapshot stays on the recipe after a base change by design (R-8T4SM), so
every such switch reaches this. R-1Q83D requires the row to warn that the base or packages changed, for any base, so the
warning itself is right; only its rebuild instruction is wrong. The disk line is limited to Tensorlake-capable bases by
the same rule. The test container_bases_explain_their_provider_and_offer_no_tensorlake_build
(crates/gui/farhelm-gui/src/settings/recipe_tests.rs:156) builds this state and asserts only that the disk line is
absent and the unsupported line present, so it does not notice.

Verify: read the lines for that fixture.

Fix: for an unsupported base drop the rebuild clause from both lines.

Confidence: confirmed from source, not run.

Possible cover: R-1Q83D covers the warning but not the instruction.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. Besides the rebuild
advice that cannot be followed, the old snapshot itself is stranded.

The user built a Tensorlake snapshot and then changed the recipe's base to a container image. The snapshot stays in
their Tensorlake account, where Farhelm's own texts say that snapshot storage bills. A snapshot is removed only when a
later build replaces it or when the recipe is deleted, and this base can no longer be built on Tensorlake. So the user
has to delete the recipe and type it in again, or switch the base back and pay for another build, which leaves a
snapshot again. If an older cleanup is pending, the row also promises that Farhelm will try again 'on the next build',
which cannot happen for this base (`crates/gui/farhelm-gui/src/settings/recipes.rs:414-428`).

A fuller fix says that the snapshot is left from the previous base and is not used, and offers to delete it. R-8T4SM
says that a base change keeps the snapshot until a rebuild replaces it, and R-M56KF withholds Tensorlake actions for a
container base. Neither accepts a snapshot that nothing can remove.

Confidence: confirmed from source, not run. That the snapshot bills rests on Farhelm's own texts. The bucket stays
`other`: the switch is uncommon and the cost is probably small.
