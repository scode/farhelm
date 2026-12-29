# Launcher host searches spanning the name and connection phase lose their match underline

Reviewed commit: 825588b1ec5f2cc3ecaeb81c896b0e4379d422b3

## TLDR

Searching for part of a host name together with its connection status still finds the host but no longer underlines the
matching text.

## Details

Review environment-7/l6 at 825588b1ec5f2cc3ecaeb81c896b0e4379d422b3

Static source. Under crates/gui/farhelm-gui/src, launcher/search.rs:743 and launcher/view.rs:4618-4636 match the
combined spelling but now draw the name and suffix separately. launcher/view/search.rs:1223,1325-1355 and
launcher/view/search/start.rs:704,792 pass the query to underline_matches. host_text.rs:889-899,1004-1011,1048,1572-1581
searches the drawn string literally. The inserted closing direction isolate between name and space breaks every such
contiguous hit. Previously both were inside one isolate. Compare the boundary query in launcher/search_tests.rs:875-899,
which checks the result and isolation but not its underline. Keep the isolate and map matches from the visible spelling
back to drawn ranges, checking both presentation widths.

Suggested bucket: other, a visual regression confined to mixed name and phase queries. Confidence: confirmed by source.

Possible coverage: none.
