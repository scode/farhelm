# The test for the harness's ordered wait never presents the markers out of order

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The test suite has a helper that waits for one piece of terminal text and then for another after it. Its own test says
it protects that order, but it would still pass if the helper stopped caring about order. Farhelm users are not
affected.

## Details

Bucket: `other`. Test-only, and the helper is correct today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-harness-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/harness.rs:3454`.

`wait_for_after_matches_across_chunk_boundaries` (`harness.rs:3454-3466`) says 'Ordered waits must preserve the
requirement that the second marker occurs after the first'. Its only input is 'first' followed by 'then'. An
implementation that merely required both strings anywhere, or only 'then', would pass. The one other test of the helper
(`wait_for_after_timeout_names_markers`, :3468-3476) uses a source with no data, so it does not test order either. The
predicate today is right (:2317-2325, it searches only past the first marker). The callers depend on it: the
fixture-readiness waits look for '>' after 'FAKE-AGENT READY' (`attachment_uploads.rs:955`, `session_lifecycle.rs:917`),
and the helper's doc (:2289-2293) says '> ' is not unique to startup, so only its position identifies the prompt. If the
order were lost, those tests could type before the agent's prompt is up, which would show as intermittent failures
elsewhere.

How to verify: read the two tests; no input has the second marker before the first.

Fix: add a scripted source that delivers 'then' before 'first' and stays pending, and expect the timeout; and one that
then delivers a second 'then' and passes.

Reviewer's suggested bucket: other. Test-only, and the helper is correct today.

Confidence: confirmed from source, not run.

Possible cover: none known.
