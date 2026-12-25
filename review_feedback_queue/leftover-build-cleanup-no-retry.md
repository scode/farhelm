# A snapshot or build sandbox that Farhelm failed to delete has no retry and no word about cost

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A rebuild succeeds, but deleting the old snapshot fails once. The recipe row says in muted text that Farhelm 'couldn't
delete an old temporary sandbox or snapshot yet' and will try again on the next build or when the recipe is deleted. The
user has a good snapshot and no reason to build again, perhaps for weeks. The line does not say that the leftover may
cost money, and there is nothing to press.

## Details

The line is at `crates/gui/farhelm-gui/src/settings/recipes.rs:414-420`, in the muted tone. The shared type says that
the leftover bills until the next build or the recipe's deletion removes it (`RecipeView::cleanup_pending` in
`crates/farhelm-proto/src/recipes.rs`). A failed deletion stays recorded
(`crates/farhelm-helm/src/tensorlake/build.rs:833-845`) and is tried again by the next build, by a recipe deletion and,
for old snapshots, by the next preparation, which the line does not mention. Settings' list of sandboxes that no host
here owns leaves out every saved recipe's build sandbox (`crates/farhelm-helm/src/tensorlake/orphans.rs:145-172`), so
the user does not find it there either.

To verify, read those places. A fix says what is left and that it may be billed, and adds a Retry cleanup button that
runs only the deletion.

Confidence: confirmed from source. That Tensorlake charges for the leftover snapshot rests on Farhelm's own texts.

Suggested bucket: `other`. It takes a failed deletion, an old snapshot probably costs little, and an abandoned build
sandbox is suspended after 15 minutes.

Possible cover: R-0JKHE specifies when leftovers are deleted and that the row says so. It gives no reason for leaving
out the cost or a retry. R-7JSJ7 is about sandboxes that no recipe owns.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
