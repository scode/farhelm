# Appending to an interleaved reply dismisses its menu even if the link is unchanged

Reviewed commit: 6d0fd91e08580200f3c4bc6e891e7b65b84c8821

## TLDR

When the agent continues an earlier reply after another one, a menu on a completed line of that reply disappears and the
user's choice is lost.

## Details

Review chat-8/l5 at 6d0fd91e08580200f3c4bc6e891e7b65b84c8821

Static source. crates/farhelm-supervisor/src/direct_agent/codex/projection/tests.rs:22-48 documents a non-replacement
append to an earlier reply. Under crates/gui/farhelm-gui/src/direct_agent/, transcript.rs:1152-1156,1220-1224 renew the
whole item's occurrence to invalidate settled table measurements. Even an unchanged earlier prose line then gets a new
source at 2464. geometry.rs:65-75 includes that token in RowIdentity. view.rs:1474-1482,9022-9048 anchors by this
transient token, links.rs:1317-1330 cannot find the previous identity and view.rs:7601-7605 closes the menu. Even before
repaint view.rs:1946-1953,8991-8999 rejects the command. R-NFHM0 and R-MRDFC keep the menu for the same live occurrence.
Synthesis check: crates/farhelm-proto/src/direct_agent/CONTRACT.md R-5B6V2 preserves item_id and distinguishes a false
replace flag from a new item. transcript.rs:1220-1224 excludes only local input refusals, so a following work item also
suffices. Separate the table layout revision from stable menu identity, retaining checks for replacement, withdrawal,
cell, span, URL and visibility. Compare tests/web_menu.rs menu_stays_at_opening_point with a continuation of an earlier
rather than last reply.

Suggested bucket: other, requires interleaving and reopening the menu. Confidence: confirmed by source.

Possible coverage: Coordinator identifies chat-9 l6 and codex-7 l1 on interleaved appends. Group these at the shared
occurrence reset, retaining menu continuity as a distinct acceptance check alongside links and table state.
