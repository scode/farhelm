# A successful automatic read can turn a quick switcher row back to unread

Reviewed commit: ae0d73d2921bbf62fb0f8480f13dd11611be92ba

## TLDR

While the switcher stays open, its status can change from read to new output when saving the read mark succeeds, even
though nothing new arrived.

## Details

Review navigation-3/l2 at ae0d73d2921bbf62fb0f8480f13dd11611be92ba

Source analysis under crates/gui/farhelm-gui/src/session_list/. quick_switcher.rs:555-556 keeps the opening listing. At
:1816-1818 and :1879 the help and glyph combine that row with the temporary mark. seen.rs:100-121 removes the latest
mark on success too. The order in seen_tests.rs (a_collapsed_group_and_the_switcher_follow_an_automatic_mark) allows an
unread switcher reply followed by a pending automatic mark. Trace the success branch instead of refusal, with the
updated row pushed before the write reply (R-6XCCZ). The next render reads the original unseen record again. Use the
store's newer seen fields when available for the same session without reranking results, and cover success as well as
refusal.

Suggested bucket: other, temporary inconsistent status only. Confidence: confirmed by source, not executed.

Possible coverage: R-G6GBH requires pending display until reply. R-GKGJR specifies an independent listing and R-B7W3Y
accepts stale switch signals, neither explicitly accepts a successful mark reversing the visible read state.

Synthesis: The stale snapshot predates #6828. The new behavior is specifically the reversal on success, not a failure to
refresh the entire listing. quick_switcher.rs:1206-1225 already has the current collections at hand but passes the
snapshot row. seen_tests.rs:433 covers refusal, not success. R-3WZXD and R-4J40Y supply a current open row even outside
the filter. Additional possible_cover: CONTRACT/destructive-consent.md R-C8Q6V allows lag “behind a delayed reply from
the helm or a change an agent or the command line made.” Here the local reply already arrived and the mark regresses
after it. R-S6QD9 and R-51HMW leave the helm authoritative, and R-GKGJR still permits using its pushed seen fields while
retaining the independent list.
