# A checkout launch fails when Git is set to refuse unsigned merges and a ready checkout is used

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user can tell Git to refuse merging commits without a trusted signature. Farhelm updates its ready checkout with a
merge, so that setting applies to it. When upstream has a newer commit that is not signed by a key the user trusts, the
new session ends in an error with a filled folder, and Restart is refused. A plain clone never applies this check.

## Details

Bucket: `other`. Needs an uncommon opt-in Git setting, fails visibly and loses nothing. Creating again works until the
next ready checkout.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-launch-2/f3`, `checkouts-3/f4`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-N5ZT0 prescribes the command and doesn't mention the setting. R-DZ855 and R-R11AS say
what is kept after a failure past the move, not that this should fail.

Location: `crates/farhelm-supervisor/src/spare_take.rs:182-187`

After moving every entry into the session's folder, take_with_rename runs
`git -c gc.auto=0 -c maintenance.auto=false merge --ff-only <tracking>`
(crates/farhelm-supervisor/src/spare_take.rs:182-187). git_preparation_command
(crates/farhelm-supervisor/src/launch.rs:3119) removes repository-location variables but deliberately keeps the user's
configuration, and nothing passes --no-verify-signatures: a grep of crates/ and CONTRACT/ for verifySignatures and
verify-signatures finds nothing. Git's manual (git-merge) says merge.verifySignatures=true is equivalent to
--verify-signatures, and for that option: "If the tip commit of the side branch is not signed with a valid key, the
merge is aborted." It makes no exception for a fast-forward. The nonzero exit becomes an error in
run_preparation_child_process (launch.rs, about :3342). The move is already done, so the fallback clone in
run_checkout_preparation (launch.rs, about :2992) is not reached.

Route: ready checkouts are on by default (crates/farhelm-helm/src/store.rs:883). The user has
merge.verifySignatures=true in the Git configuration the launch sees, and creates a session with a checkout of a
repository that has a ready checkout and a newer upstream tip without a trusted signature. When upstream has not moved
there should be nothing to merge and so nothing to verify; that part was not checked in Git's source.

How to verify: read the command and its environment; then run git merge --ff-only with that setting against an unsigned
newer tip. Fix: add --no-verify-signatures to this command, since it completes a clone and is not a merge the user asked
for.

Confidence: likely. The command and its handling are confirmed from source; Git's behavior rests on its installed 2.43
manual and was not run.

possible_cover: R-N5ZT0 (crates/farhelm-supervisor/src/checkouts/INTERNALS.md) prescribes this exact command and does
not mention the setting. R-DZ855 (CONTRACT/checkouts.md) says what is kept after a failure past the move, not that this
should fail. The same step can also fail on files the user's Git hook changed; that is a separate finding with a
different fix.

From recollection of Git's `builtin/merge.c`, not read or run here: heads already contained in HEAD are dropped before
the signature check, so an up-to-date merge should pass while a fast-forward is still checked. To verify, use the
`SpareFixture` in `launch.rs` with `merge.verifySignatures=true` in its `.gitconfig` and an unsigned upstream commit.
`-c merge.verifySignatures=false` is an alternative fix, in the style of the existing gc and maintenance overrides.
R-N5ZT0 gives the command text and would need the edit.
