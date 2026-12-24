# The test for the 16 MiB limit on the ready-checkout record would pass without the limit

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm refuses to read an oversized record of its ready checkouts. The one test for that makes a file that is also
broken JSON, so it is refused either way and the test cannot notice the limit going missing.

## Details

Bucket: `other`. Test only; the shipped limit is correct today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `checkouts-3/f8`. Source and contract analysis only, unless the text says
otherwise.

oversized_record_and_incomplete_namespace_scan_fail_closed grows a valid spare.json with set_len(MAX_RECORD_BYTES + 1),
which pads it with NUL bytes, and asserts only sweep(...).is_err() plus unchanged files. NUL is not JSON whitespace, so
serde_json::from_slice at spare_checkouts.rs:190-191 rejects the padded bytes as trailing characters, before any
location is cleaned. Deleting the check at :187-189, or the take() bound at :186, therefore leaves every assertion true.
The production check itself is correct today; the second reader with the same limit (read_record, :341-358) and the
writer's limit (:374-377) have no test, and a search of crates found no other test naming the limit. R-RX9VA
(checkouts/INTERNALS.md:79) states the limit and names this test as its only enforcement (:377-378). The namespace half
of the test is sound: it passes the cap as an argument and asserts both outcomes.

Verify: read the assertions against :186-191.

Fix: pad with spaces, which JSON accepts, or assert that the error names the limit. The build-spec test already does
both: spare_build.rs:327-334 pads with spaces, with a comment saying the refusal must come from the byte limit and 'not
a convenient syntax error', and checks the message.

Confidence: confirmed by source reading; no test was run.

Possible cover: none known.
