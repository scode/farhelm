# The annotated-tag test passes even if the publisher rejects every annotated tag without resolving it

Reviewed commit: 46c3a05b56ef8972914c9964aca6638ea86b20ef

## TLDR

A regression blocking valid annotated release tags would still pass the test meant to check their target.

## Details

Review release-2/f1 at 46c3a05b56ef8972914c9964aca6638ea86b20ef

releasing/test-publication.py:58-65 supplies a tag object followed by a wrong commit and only checks for “no longer”. In
releasing/github_release.py:23-28, omitting the loop would reject the outer object with the same diagnostic, even
without requesting the target. The mock need not consume the second response. Writer and readback tests mock check_ref
at releasing/test-publication.py:69,90,114. Pair the moved case with a matching commit that must succeed and assert both
lookup paths. Static test analysis only. The current implementation does peel tags.

Suggested bucket: other, release test coverage only. Confidence: confirmed.

Possible coverage: none.
