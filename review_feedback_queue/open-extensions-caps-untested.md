# The limits on the list of file types to open can be removed without a test failing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The limit on how long the saved 'open these file types' text may be, and the limit on how many types it may list, could
be removed without any test noticing. Nothing goes wrong for users today.

## Details

Bucket: `other`. A test gap; the shipped checks are correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-direct-grid-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-proto/src/open_extensions.rs:188`.

`refuses_unmatchable_or_oversized_entries` in `crates/farhelm-proto/src/open_extensions.rs` says 'bounded text prevents
a preference write from filling the shared row with arbitrary input' and at :188 asserts that parse("x" repeated
`MAX_TEXT_BYTES` + 1) is an error. That input is one 513-byte entry, so with the raw-length check at :40-42 deleted it
is still refused by the `MAX_ENTRY_BYTES` check. `normalized_size_limit_round_trips` covers only the check on the
normalized text (:71-75); its raw input is asserted to be within `MAX_TEXT_BYTES` (:201). No test in the file builds
more than 32 distinct entries, so the `MAX_ENTRIES` check (:65-67) is unpinned too. Tests elsewhere:
`open_extensions_normalizes_refuses_and_preserves_empty` (`crates/farhelm-helm/src/preferences.rs:926`) covers
normalization, an inner-dot refusal, empty and null, not the caps; a search of the helm and GUI files that mention
`open_extensions` found no test of either cap.

Verify by reading which check each input meets first.

Fix: use an over-long input whose entries are each valid or empty (for example only commas, one byte past the cap) and
assert the message names the byte cap; add a pair at 32 and 33 short distinct entries.

Confidence: confirmed from source, not by running a changed build.

Possible cover: none.
