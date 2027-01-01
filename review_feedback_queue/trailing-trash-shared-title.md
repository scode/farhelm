# A Trash refusal can direct deletion by a shared title without identifying the blocking session

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Two sessions on one host can share a name. When only one blocks cleanup, Trash can tell the user to delete that session
without identifying which one.

## Details

Review report trash-1/l5 on ffe4983c6620e8e0affd1c4ac1278f957a25d650

CONTRACT/sessions-lifecycle.md:124,609-613 (R-1E95E) permits duplicate titles. R-NN29A at
crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md:125-133 includes canonical paths. Trace
checkout_trash.rs:2581-2628 with the unrelated session sharing the recovery title. The match at :985-1000 can depend
solely on the canonical path. Lines 946-968 report only the title and an imperative.
crates/gui/farhelm-gui/src/trash/dialog.rs:1352-1379 shows the archive path while session_list/summary.rs:265-266 shows
the raw working folder, which may be an unrelated-looking alias. Include the blocking session's displayed working folder
or a way to locate the exact row. Avoid prescribing Delete by title alone.

Suggested bucket: other, ambiguous advice. No automatic deletion or loss established. Confidence: confirmed by source.

Possible cover: restart-1/l1 concerns a separate Replace notice and producer.

Proposed drop: none
