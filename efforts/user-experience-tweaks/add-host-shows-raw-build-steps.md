# Adding a sandbox shows internal names for the build steps and not which step failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user adds a sandbox from a new recipe and watches Hosts for several minutes. It reads 'Snapshot build: Cleaning',
then 'Connecting', then 'ClaudeCode'. The recipe list describes the same build as 'installing Claude Code (step 6 of
9)'. If the build fails, the host shows only a reason such as 'the command did not finish within 10 minutes', without
saying what was being done.

## Details

`ensure_snapshot` prints the step's internal name (`crates/farhelm-helm/src/tensorlake/build.rs:605`). A failure passes
on only its message and drops the step (`:616-618`), and the preparation does the same at about `:1610`. Plain labels,
numbers and the count exist (`crates/farhelm-proto/src/recipes.rs:482-516`), and the preparation's progress line already
uses their equivalents (`build.rs:1586-1592`).

To verify, read those lines. A fix uses the label, number and count for progress and puts the step's label before a
failure.

Confidence: confirmed from source.

Suggested bucket: `other`. The wait is long and common, but the recipe's row has the full wording.

Possible cover: R-1927H specifies the wording for the recipe's row only.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
