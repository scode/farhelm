# PR title and description edits during the records wait can be omitted from main

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A corrected release title or explanation can be replaced in the permanent history by an older version.

## Details

Review report tooling-1/f5 on 6658412700db4926d22d6fe497eb4340f03fadf4

scripts/plans-landing/landing.py:829,857-861 keeps the PR snapshot across a records push that may wait over half an
hour. At 621-628,666-679 it builds and checks messages against that snapshot. Neither news() at 845-852 nor the OPEN and
OID checks at 711-715,405 compare messages. Trace a title-only edit across the wait. Refresh metadata before preparation
and stop or reprepare on a mismatch at the post-push read. The intended title and body are asserted at
scripts/plans-landing/test-landing.py:625-634.

Suggested bucket: other, maintainer history and release metadata.

Confidence: confirmed by source for a metadata-only change with no retry.

Possible cover: none

Proposed drop: none
