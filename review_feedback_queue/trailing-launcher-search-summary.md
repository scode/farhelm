# Search summary omits multiword recent matching and full product aliases

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A search implementation following the summary could miss a saved setup when the query combines a permission and a
folder.

## Details

Review report launcher-1/l2 on 0d6ffa90772e500ed4b2bd07743cf2451af25ab3

R-EYQVX at CONTRACT/launcher-composer.md:79–85 points to a list but specifies no tokenization, alias precedence or home
abbreviation. Lines 385–394 require all three. A whole-phrase search for recent:guarded widgets would miss a Guarded
setup in ~/widgets even though the summary allows whole phrases. R-1EK0W covers shell aliases only. Include the scoped
all-words rule, bare-query restrictions, home spelling and whole-product aliases after exact IDs in the summary. Compare
recent_matches in crates/gui/farhelm-gui/src/launcher/search.rs and recent_words_describe_one_setup_in_any_order in
search_tests.rs.

Suggested bucket: other, specification maintenance. Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
