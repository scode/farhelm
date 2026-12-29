# The writer test checks only the final four arguments and would miss an extra upload before them

Reviewed commit: 46c3a05b56ef8972914c9964aca6638ea86b20ef

## TLDR

A release could include an extra file and still pass the offline test for uploading exactly four files.

## Details

Review release-2/f3 at 46c3a05b56ef8972914c9964aca6638ea86b20ef

Compare releasing/github_release.py:39-43 with releasing/test-publication.py:80-86. The test checks args[-4:] and
selected options. An extra positional file immediately before the four archives leaves that suffix unchanged. The
prerelease case checks only the flag. R-46SJX requires exactly four uploads. Public verification checks for extras at
releasing/github_release.py:59-61 only after publication. Assert the complete creation command for both variants,
including exactly the four positional file arguments. Current command is correct by inspection.

Suggested bucket: other, offline test coverage only. Confidence: confirmed.

Possible coverage: none.
