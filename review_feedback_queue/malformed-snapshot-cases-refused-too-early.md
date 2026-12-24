# Five cases of the damaged-terminal test never reach the check they name

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The test that says a damaged saved terminal is refused rather than guessed at does not exercise five of the kinds of
damage it lists. If one of those checks were removed, a damaged saved terminal could come back with wrong colors and
this test would still pass. No wrong behavior exists today.

## Details

Bucket: `other`. A test gap; the shipped checks are present and correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-terminal-emulator/tests/snapshot.rs:799`, `malformed_v1_blobs_are_refused`.

The test builds each case by hand and asserts only `SnapshotError::Malformed`. `decode` first reads the fixup count
through `Reader::count` (`src/snapshot/v1/wire.rs`) with `MIN_CELL_FIXUP_BYTES` = 22 or `MIN_CURSOR_FIXUP_BYTES` = 28
(`src/snapshot/v1/mod.rs`) and refuses a count whose records cannot fit in the bytes left. Five cases stop writing right
after the bad value, so they are refused as "a count larger than the blob" before the cell or cursor is read:

- "unknown named color" leaves 16 bytes, "unknown color kind" 14, "not a character" 13 and "unknown cell flag" 19, all
  under 22;
- "boolean of 2" leaves 2, under 28.

The author guarded against this elsewhere: the seventeen-marks case is built as "a whole record, so that only the count
can be what is refused". There is partial cover: "a wrap flag of 2" is a whole record and does reach `Reader::bool`, and
`every_flag_has_a_bit` in `wire.rs` checks `bits_to_flags(1 << 15)`.

Verify: add up the bytes each builder call writes after the count. Fix: write whole records in the five cases, and
assert the message, or that the same record with a valid value restores.

Confidence: confirmed by source; the test was not run.
