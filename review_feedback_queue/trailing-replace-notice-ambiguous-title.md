# A late Replace notice cannot distinguish the original from other older same-title sessions

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When several sessions share a title and host, the bell can tell the user to delete the older one without identifying
which older session they replaced.

## Details

Review report restart-1/l1 on 41764734d5526c08dfbc529aa11cd800114c9bd0

Duplicate titles are allowed (R-1E95E). Plain Replace keeps the title (R-FHFW5). Consider two such sessions already on
the host before a third starts and removal fails after the reply deadline. crates/farhelm-helm/src/sessions.rs:6753-6760
removes both identifiers. crates/gui/farhelm-gui/src/rail_notices.rs:968-995 shows only host, title and that detail,
even though crates/farhelm-proto/src/notices.rs:126-131 reads the problem containing the source reference. Both
pre-existing sessions are older. The row time is activity (session_list/row.rs:502), and even the Started value in
session_list/summary.rs:268-269 doesn't say which was targeted. Verify by tracing a late result with duplicate titles.
Offer to locate the exact source using the stored reference, or say it is gone when verified, without displaying IDs.

Suggested bucket: other, established ambiguity in recovery. Deleting the wrong session would require a separate mistaken
user action, not automatic loss. Confidence: confirmed by source.

Possible cover: R-WBB7X specifies older wording and R-5ET5A accepts manual cleanup but also requires identification away
from the row. Neither addresses duplicate names.

Proposed drop: none
