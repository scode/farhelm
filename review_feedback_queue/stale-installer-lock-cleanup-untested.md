# The test cited for clearing a killed install's lock folder never creates one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A killed install leaves a lock folder behind, and the next run clears it. If a change broke that, users would be stuck
until they removed a hidden folder by hand, and the tests that claim to cover it could still pass. Nothing is wrong
today.

## Details

Bucket: `other`. A test gap over behavior that reads correct today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/installation/install/tests.rs:864`,
`locks_held_by_others_refuse_before_anything_changes`.

The doc comment says "a lock folder a newer tool left behind when it died is cleared", and the test is cited under
`enforced_by` for `R-3WG6J` (`installation/CONTRACT.md`) and `R-1172X` (`installation/INTERNALS.md`). Its body checks
only a held kernel lock and an unmarked folder.

The marked case is covered at unit level by `mod.rs::the_compat_lock_folder_follows_the_marking_rules`, but behind
`if marked == Some(true)`, with no assertion or skip message otherwise. `mark()` errors are ignored in production too
(`mod.rs:328`), so a `mark()` that always fails, or a temporary volume without user extended attributes, turns that part
into a pass. A search of `scripts/test-install-sh.sh` and `scripts/test-uninstall.py` for the lock folder's name,
"marked" and "xattr" found only checks that the folder is gone after a run and that an unmarked folder is refused.

Verify: read both bodies; making `mark()` return an error would leave both green. Fix: in the install test, take the
folder, forget it, assert it is marked (failing loudly if the volume cannot mark), then assert that the install succeeds
and the folder is gone.

Confidence: confirmed by source for the two Rust tests. The scripts were searched, not read in full.
