# The screenshot test cannot distinguish tree order from sorting or a fresh poll from a stale result

Reviewed commit: 935f6d5d60ae513c82f025f6c3136f1c71c12eba

## TLDR

Screenshot annotations can silently move to a different recent setup without the regression test noticing.

## Details

Review misc-5/f1 at 935f6d5d60ae513c82f025f6c3136f1c71c12eba

Static. scripts/test-docs-shots.py:521-544 requires tree order and polling until enough full matches exist. The two
visible matching IDs are already alphabetically ordered. The stub invokes the predicate once with a fixed tree. Sorting
by the content hash or moving the tree read outside the callback in scripts/docs_shots.py:312-321 would pass both
assertions. The heading also fails even a prefix match. Use out-of-order hashes, a matching prefix with extra trailing
text and an initially incomplete tree that changes on the next callback. Check that the returned order follows that
later tree. The current helper itself reads inside the callback and preserves order.

Suggested bucket: other, maintainer test coverage only. Confidence: confirmed from fixtures.

Possible coverage: none
