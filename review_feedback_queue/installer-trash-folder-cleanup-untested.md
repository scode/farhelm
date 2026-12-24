# No test shows that a killed install's leftover old versions are ever deleted

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If cleanup of an interrupted update's leftovers stopped recognizing old program versions, hidden copies of Farhelm would
pile up in `~/Applications` and no test would notice. The code reads correct today.

## Details

Bucket: `other`. A test gap; the code reads correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/installation/install/tests.rs:724`,
`cleanup_touches_only_this_modules_own_leftovers`.

`R-1172X` (`installation/INTERNALS.md`) says a killed run's staging and trash folders are cleared at the next run, and
cites this test. The test makes two trash folders, one with a wrong name and one with foreign contents, and asserts that
both stay. The only folder it expects to be removed is a staging one.

The staged-stop test (`tests.rs:566-632`) cannot supply the case: `prune()` renames versions into trash and deletes the
trash with no `Step` between (`install.rs:931-945`). The other user of trash is the fallback for volumes that cannot
swap, which the test volume does not take (`a_same_version_replacement_never_leaves_the_name_empty` asserts it is not
reached). A search of `scripts/test-install-sh.sh` and `scripts/test-uninstall.py` finds no use of the trash prefix.
Changing the contents rule of `Leftover::Trash` (`install.rs:1238`) to match nothing would leave these tests green.

Verify: read the test and search for `.farhelm-trash`. Fix: add a trash folder with the exact name shape holding a
version-named folder, and assert it is gone after the run.

Confidence: confirmed by source and search.
