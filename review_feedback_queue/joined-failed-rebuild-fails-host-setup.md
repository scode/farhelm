# Adding a sandbox during a rebuild that fails also fails, although the old snapshot is usable

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If someone adds a sandbox host while a Rebuild of the same recipe is running and the rebuild fails, setup of the new
host fails with the rebuild's error. The recipe still has its previous good snapshot, and running setup again works at
once.

## Details

Bucket: `other`. Running setup again recovers at once and nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-1Q83D says setup of a registered host 'joins the rebuild instead and checks its result',
and R-5NZCP and R-8YH0K specify the joining. None says setup should fail when the kept snapshot fits, and R-ZT96Z says a
failed build 'leaves the previous snapshot in use'.

Location: `crates/farhelm-helm/src/tensorlake/build.rs:616`.

`ensure_snapshot` joins any running build, also when the recipe already has a snapshot (`build.rs:573`). When the build
ends it reads the row again and returns `last_failure` as the error (`build.rs:616-618`) before it looks at
state.snapshot. A failed rebuild keeps the old snapshot (R-ZT96Z: it stays in use), so the row holds a usable one. A
second call finds no running build and returns that snapshot;
`build_tests.rs`::`a_failed_smaller_rebuild_keeps_the_old_snapshot_and_the_refusal` checks that later call, and no test
covers the joined case.

Verify by reading `build.rs:566-628`. Fix: when the joined build failed and a snapshot remains, apply the disk check and
return it, and report the failure only when none remains.

Confidence: confirmed from source.

Possible cover: R-1Q83D says setup of a registered host 'joins the rebuild instead and checks its result', and R-5NZCP
and R-8YH0K specify the joining. None says setup should fail when the kept snapshot fits, and R-ZT96Z says a failed
build 'leaves the previous snapshot in use'.
