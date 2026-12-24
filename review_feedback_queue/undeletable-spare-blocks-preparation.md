# A prepared checkout Farhelm cannot remove blocks all later preparation for that repository

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

For a repository with very deeply nested folders, Farhelm cannot delete an unused prepared copy. Every later cleanup
then stops at the remains. Farhelm stops preparing copies of that repository and stops tidying its download cache.

## Details

Bucket: `other`. Slower launches and growing disk use for repositories with unusually deep folders. No user work is
involved.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `checkouts-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-93NKP accepts the depth limit ('a retained partial-delete refusal') and R-CH45P may
accept the one leftover tree. Neither covers that the leftover blocks all later preparation and cleanup.

discard_child renames the spare to .\<repo>:trash-\<uuid> and calls remove_opened_tree (spare_checkouts.rs:611-622),
which refuses beyond 32 levels. The refusal is deterministic, so the trash directory survives every retry.
sweep_namespace visits names in directory order and propagates the first failure with `?` (:540, :557), so private names
listed after it are never reached. sweep_locations then bails (:222-227), and attempt() in service/spare_builder.rs
returns on it (:336-343) before prepare() and before cache consolidation. Shipped triggers for the first discard: 30-day
eviction at startup, turning spares off, changing the checkout root, or a cancelled or failed build. An old checkout
root that no longer exists reaches the same early return, so one fix in attempt() helps both.

R-3FFNQ (CONTRACT/checkouts.md) says the background attempt still consolidates the cache when no spare is needed. The
archived-checkout remover isolates failures per folder (R-9X76K); the spare sweep does not.

Verify: put a 33-level tree in a building directory beside a second dead claim and run discard_except and sweep; the
first keeps failing and the claim can remain. confined_spare_removal_keeps_mount_contents covers the refusal itself, not
its effect on siblings.

Fix: collect per-child failures and continue with the other names, and do not let leftover trash block prepare() or
consolidation.

Confidence: confirmed from source for the mechanism; how common such repositories are is not established.

Possible cover: R-93NKP covers the depth limit ('a retained partial-delete refusal'); R-CH45P may cover the single
leftover tree. Neither covers the blocking.
