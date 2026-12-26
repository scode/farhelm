# Title A-Z sorts numbered sessions 1, 10, 11, 2

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts a dozen sessions on one repository without naming them. Farhelm calls them repo-1 to repo-12. They choose
Title A-Z to find one by name, and the list reads repo-1, repo-10, repo-11, repo-12, repo-2. Looking for repo-10 after
repo-9 they do not find it and may think it was deleted. Sessions the user numbers by hand, such as step 1 to step 12,
come out in the same order, while the Mac's Finder sorts such names by number.

## Details

`sort_rows` (`crates/farhelm-helm/src/aggregate.rs:294-301`) orders titles by their lowercase text, compared character
by character. The menu describes the order as "Session titles in alphabetical order"
(`crates/gui/farhelm-gui/src/session_list/order.rs:158`). Checkouts without a name get the lowest free number after the
repository's name (R-784JA), so numbered titles are the product's own default.

Verify by reading the comparison, or with the titles repo-2 and repo-10.

A fix compares runs of ASCII digits in the titles by their value and keeps the rest of the key and the existing
tie-breaks. The text of R-S8RR8 and R-A79RS has to change with it.

Confidence: confirmed from source. Suggested bucket: `other`; the row is in the list and can be found by reading.

Possible cover: R-S8RR8 (`crates/farhelm-helm/src/session_list/CONTRACT.md`) makes the comparison ordinal because
"locale awareness would need an ICU dependency and a per-user setting this product does not have". That covers accented
letters, which sort after z, and they are not part of this finding. Numbers need neither a library nor a setting, and
the rule does not mention them.

This comes from the whole-product user-experience review. Two reviewers reported it.
