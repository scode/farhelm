# The OMP test for a missing reporter file would pass without the missing-file check

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm accepts an OMP session's conversation report only if its own reporter file is installed and unmodified. The test
for the case where the file is missing would still pass if Farhelm stopped checking for a missing file. No user harm
exists today.

## Details

Bucket: `other`. A test gap; the production check is present and correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-6/f4`. Source and contract analysis only, unless the text says
otherwise.

`omp_report_with_an_unverifiable_asset_file_fails_closed` (`crates/farhelm-supervisor/src/service/core.rs:26489-26590`)
says both halves, a diverged and a missing file, are pinned. The diverged half checks the message 'does not match this
build' and a notification. After the file is removed, both later calls check only that the call errs,
ErrorKind::Conflict on the first, an empty binding, and no notification. In vendor/omp.rs the asset match is followed by
omp_corridor over the recorded chain, whose refusal is also ErrorKind::Conflict, writes nothing and never notifies. The
reporter in this test is the test process itself, admitted through admit_unanchored, which is not an OMP runtime. So if
the Ok(None) case were changed to fall through, the corridor would refuse and every assertion after the removal would
still hold. The production check is present and correct today.

The same reading covers the last assertion, 'an unreadable reporter tells the user nothing': it does catch a
notification added for a missing file, but the test never makes the file unreadable, so the Err arm (a read error) is
not exercised by it.

Verify by reading the match on read_bounded_regular_file in vendor/omp.rs and the corridor call after it. Fix: check the
message on the missing-file refusal, as the diverged half does, or use the live runtime fixture (spawn_runtime) so the
corridor would accept the report; add a read-error case if that arm is meant to be covered.

Confidence: confirmed by source; not executed. Not every other test file was searched for one that pins the missing-file
refusal.
