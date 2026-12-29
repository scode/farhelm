# End can clear a tall download result without ever showing which file it concerned

Reviewed commit: 828ec3d671951b9be8dbad9296ff84274cdd2534

## TLDR

Jumping to the end of Downloads and closing can discard a result when only the tail of its message was ever visible.

## Details

Review hosts-10/l2 at 828ec3d671951b9be8dbad9296ff84274cdd2534

At range end, crates/gui/farhelm-gui/src/layers/downloads.rs:489-508 accepts the last line alone for an oversized entry.
Lines 267-279,466-469 acknowledge its entire ID on close. With earlier rows filling the first page, End can expose only
the tail of a long message above later rows. The file and session precede the reason
(crates/gui/farhelm-gui/src/notices.rs:813-818). The tall-row test (layers/downloads/tests.rs:749-804) starts with that
row first, so its beginning was visible. The skipped-page test at 864 uses short rows. Synthesis reachability check: a
long session title also suffices. crates/farhelm-proto/src/text.rs:36 permits 64 KiB. Under crates/gui/farhelm-gui/src/,
session.rs:226-229 supplies the row title, terminal/files/download.rs:167-185 captures it, and
notices.rs:722-726,805-818 inserts it unshortened after the file name. The results panel is 360 px wide
(layers/downloads.rs:37). Compare a tall middle row across those layouts. Track presentation of the identifying
beginning as well as the end before clearing. R-XWERQ doesn't specify a minimum visible fraction, but the user cannot
identify the result here.

Suggested bucket: other, occasional loss of status only. Confidence: confirmed by source for the visibility decision, no
runtime observation.

Possible coverage: CONTRACT/file-links.md:398-409 R-XWERQ, “came into view” could be interpreted as any visible line.

Possible overlap with CONTRACT/file-links.md — R-XWERQ: The downloads list. The result becomes partly visible. It is
unclear whether the rule requires the identifying line before clearing it.
