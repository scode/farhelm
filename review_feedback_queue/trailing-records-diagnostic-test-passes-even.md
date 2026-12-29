# The records diagnostic test passes even if every failed attempt loses its request ID in the history

Reviewed commit: 9b0a07a504707ce05dbde48df6494da40ee01b80

## TLDR

A regression dropping the IDs needed to investigate earlier attempts would pass the test meant to protect them.

## Details

Review agent-5/f1 at 9b0a07a504707ce05dbde48df6494da40ee01b80

xtask/src/records/remote.rs:388-400 gives both attempts the same ID and timestamp. At :509-527 the only ID assertion
matches the final summary. Omitting the request from the history format at :273-284 leaves every asserted string intact.
Give the attempts distinct times and IDs and check each complete history line, including its own ID. This gap concerns
formatting a populated history, independent of l4 where the history is missing entirely.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: none.
