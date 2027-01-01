# A malformed first queue entry can be mistaken for a released claim

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A monitor can abandon its work as released when the first plan's line has only been indented by mistake.

## Details

Review report tooling-1/f2 on 825ed4ef2a05f88a177817ac7d7a7c85a87b1af7

scripts/plans-queue.py:249-257 treats everything before the first line starting exactly with "- [" as header. At 290-306
the parser never sees such a malformed first entry. With remaining lines valid, _claim_state at 1583-1593 gets no entry
and no problems, raising Precondition twice and returning exit 10. scripts/plans-landing/landing.py:428-434 treats that
as loss of the claim. The malformed-line test in scripts/test-plans-queue.py still begins with the recognized prefix.
Check the corresponding missing-prefix case and refuse as an unreadable index when the header contains a displaced entry
for this slug, without matching ordinary header mentions.

Suggested bucket: other, incorrect maintainer recovery after a malformed edit.

Confidence: confirmed by source for this malformed index shape.

Possible cover: none

Proposed drop: none
