# Moving a checkout to the trash breaks git worktrees made from it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a session in a managed checkout, the agent or the user makes a second working folder with
`git worktree add ../feature`, and another session works there. The first session is finished, so the user deletes it.
The question says that the checkout's folder moves to the trash and that no files are deleted. From then on every git
command in the second session fails, because its repository lived in the folder that moved. Nothing connects this to the
Delete.

If the user later removes that checkout from the trash to free space, commits made in the second folder and not pushed
are gone for good.

## Details

Bucket: `highest`, uncertain. The end of the route destroys the user's commits. That needs a second, confirmed action in
the trash, and before it moving the folder back or `git worktree repair` recovers everything, so `high` is defensible. I
could not settle which applies and chose the higher one.

A session counts as using a checkout only if its folder is the checkout or lies inside it (`managed_ancestor`,
`crates/farhelm-supervisor/src/working_copies.rs:1248`). A worktree beside the checkout does not count, so
`archive_last_reference` moves the folder (`crates/farhelm-supervisor/src/service/teardown.rs:1274`). A search for
"worktree" found nothing in the move, the trash remover, the Trash dialog or the Delete question.

A linked worktree's `.git` file holds the absolute path of its entry under the main repository's `.git/worktrees`, and
its commits are stored in the main repository. This is standard git behavior and was not run here. How often agents make
worktrees beside a managed checkout is not established. Worktrees inside the checkout are not affected in this way while
a session works in them.

Fix: before the move, look for entries under `.git/worktrees` whose folder exists outside the checkout. Then either keep
the checkout with a notice, or name the worktrees in a warning. Warn again before a permanent deletion from the trash.

Rules: R-05NVN (Delete leaves the repository alone), R-A06K5 and R-GQKEJ (no worktree workflow) and R-CAKMB (Farhelm
owns its checkout roots) explain why the code does not look. None says that breaking a worktree is accepted, and R-GQKEJ
says that any existing directory works for a session. A warning would need a change to R-05NVN.

Verify: in a test repository, add a worktree beside a checkout, move the checkout, and run `git status` in the worktree.

Confidence: likely; the move and the missing warning are confirmed from source. Found in the whole-product
user-experience review.
