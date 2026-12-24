# The size test for saved test-trace metadata cannot detect a missing variant

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A developer who breaks the size check for saved test-trace metadata gets no test failure. A very long test name could
then leave a failed test's saved trace without its final outcome. No product user is affected.

## Details

Bucket: `other`. Test quality in maintainer tooling; the validation list is correct today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `common-teststate-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-testtrace/src/persistence.rs:1137-1166`,
`persistent_metadata_validation_covers_the_longest_final_variants`.

The test uses `Iterator::find` over `1..=MAX_METADATA_RECORD_BYTES` to get the smallest budget `validate_metadata`
accepts, then asserts that one byte less fails. `find` has already tried and rejected that value, so the assertion is
true by construction. `minimum > 1` is trivially true for a non-empty JSON record. It can only fail if no budget up to 4
KiB fits.

Its docstring says "Metadata validation covers every final outcome with maximum-width counters". Deleting
`ObservationFailed`, or setting the persistence-only counters in `maximum_loss` (`persistence.rs:460-470`) to 0, leaves
it green. The neighboring `persistent_metadata_has_a_separate_borrowed_validation_gate`
(`crates/farhelm-testtrace/src/lib.rs`) does not close the gap, because the extra `incomplete` field alone keeps the
persistent record larger. Those counters are why this second validation exists (`lib.rs:1196`, "persistence validates
its additional counters separately").

If the check regressed, `write_metadata` at finish (`persistence.rs:395-421`) would fail in `encode_bounded` and the
slot would keep only the initial record without an outcome. That regression is hypothetical: by source reading, today's
list is correct (the widest pair is `observation_failed` with `true`).

Verify: read the `find` closure and the last assertion together. Fix: independently encode `PersistentMetadata` for
every `ObservedOutcome` (and `None`) with both `incomplete` values and all counters at `u64::MAX`, take the maximum
length, and assert that `validate_metadata` accepts exactly that budget and rejects one byte less.

Confidence: confirmed by source.
