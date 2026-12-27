# A misnamed decision can disappear from council checks, review lists and later deliberations

Reviewed commit: 0c960bb87034dff77aa532de86df989a6f719d9b

## TLDR

If someone drops the year prefix when renaming a decision, the checker can report success while the maintainer never
sees it on the review list.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l17` at `scripts/product-council.ts:301`.

product-council/AGENTS.md:23 defines the decisions directory as the log. scripts/product-council.ts:298–302 filters
entries by a four-digit year and dash before check at 396–402 can apply the filename rule at 359. Trace the same
omission through list --all at 412–413 and copying reviewed precedents at 202–209. The draft command normally creates
the prefix at 338–340, but a subsequent rename is unchecked. Have check enumerate all decision Markdown files, exempting
only designated nonrecords, and test discovery as well as individual record validation.

Suggested bucket: other, requires a naming mistake in maintainer records.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
