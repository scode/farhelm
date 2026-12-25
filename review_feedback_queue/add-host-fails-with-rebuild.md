# Adding a sandbox during a recipe's rebuild fails with the rebuild, although the old snapshot works

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user changes a recipe's packages, presses Rebuild snapshot and meanwhile adds a host from that recipe. Setup waits
for the rebuild. The rebuild fails on a mistyped package, and so does the host, with the same text. The recipe still has
its previous working snapshot, and running setup again succeeds at once, but nothing says so. A session started from the
same recipe at that moment uses the old snapshot without waiting.

## Details

`ensure_snapshot` uses the recorded snapshot only when no build is running
(`crates/farhelm-helm/src/tensorlake/build.rs:573-582`). Otherwise it joins the build and stops at any recorded failure
before it looks at the old snapshot (`:616-618`), which a failed build leaves in place. A session launch needs only that
a snapshot exists (about `:1562-1575`). The docs promise that the previous snapshot stays in use when a build fails
(`website/src/content/docs/docs/using/tensorlake-sandboxes.md:153`).

To verify, read `ensure_snapshot` beside the session's path. A fix uses the previous snapshot when it fits the host,
either at once or after a failed join, and says so in the step.

Confidence: confirmed from source.

Suggested bucket: `other`. It needs a rebuild and an Add at the same time, and running setup again recovers.

Possible cover: R-1Q83D and R-5NZCP specify that setup joins a running build. Neither accepts failing when the old
snapshot fits. PR 5 of the plan `replaced-key-keeps-sandboxes` changes this function for a build that ends between two
reads, and says 'A build that setup joined still reports its failure' without giving a reason.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
