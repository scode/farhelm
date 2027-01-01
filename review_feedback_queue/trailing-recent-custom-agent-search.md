# Adding a second recent search term hides the matching custom agent ID or home prefix

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Narrowing a recent search can make the identifying words disappear from the results even when there is room to show
them.

## Details

Review report launcher-1/l7 on 0d6ffa90772e500ed4b2bd07743cf2451af25ab3

R-EYQVX in CONTRACT/launcher-composer.md:385–394 adds independent word matching.
crates/gui/farhelm-gui/src/launcher/search.rs:586–611,984–993 now matches a registration ID and folder in either order.
But view/search.rs:1357,1470–1475,1701–1738 still passes and checks the entire query as a single substring to decide
whether to show the ID. For the unique Acme Code (acme-code) setup in recents_view_tests.rs:1231–1274, recent:acme-code
shows the ID while recent:acme-code checkout hides it in both layouts. Likewise view/search/start.rs:539–546,575–592
abbreviates /home/example/src/widgets to ~/src/widgets when a matching home prefix is combined with an agent word.
Compare session_list/row.rs:1129–1153 under the same GUI source root. Use scoped query tokens for the decision to retain
matching text and for highlighting. Keep bare queries intact. Check painted text for both single and combined queries.
The rule specifies matching, and the presentation intent comes from the two rendering helpers. The full accessible name
remains available.

Revision reason: following the initial phase lead exposed the same whole-query check on reachable ID and path cases. No
claim about a particular host phase or wake action is necessary.

Suggested bucket: other, confusing result display with no incorrect selection established. Confidence: confirmed by
source, no execution.

Possible cover: none

Proposed drop: none
