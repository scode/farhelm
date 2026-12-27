# Full attention and Delete panels can leave no room to browse sessions at the minimum window size

Reviewed commit: 5a90ce7d041fe520feabd18cec65b402e5e655ad

## TLDR

Likely, based on source inspection. With many hosts needing attention and several saved Delete results, a filtered
session list can disappear until the user changes the layout or dismisses notices.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-2/l4` at `crates/gui/farhelm-gui/src/session_list.rs:1266`.

Closing lead on source dimensions. At 720×560 with expanded rail (l3), full bands are nonshrinking 45% and 35% of column
height (session_list/attention.rs:111-112,687-703 and session_list/delete_notice.rs:97-98,283-295), both below pixel
caps. At most 112px remain. In a 178px column with heading actions and a selected host chip wrapping to second lines,
heading needs 8 padding + 6 gap + 24 actions + title line (session_list.rs:1405-1443,1508, theme.rs:666). Filters need
12 padding + 6 gap + 24.8 segments + 27 chip even ignoring segment well (filters.rs:87-90,585-599,637,
components/radio_group.rs:111-119,986-988 and components/button.rs:222,256,1067). That totals 107.8px before the title
line. session_list.rs:1203-1210,1266-1274 gives the remaining flex space to rows with zero minimum. Check row bounds
with those wraps and both bands full. Reserve a row viewport by budgeting both panels together. Unlike l3 this needs no
retained environment count and affects navigation, not reading the notice. Marking replaces the heading, so no extra
marked bar assumed. Additional geometry evidence: session_list/order.rs:106,397-407 fixes the title chevron at 12px.
Even using just that as the title height gives 119.8px against 112px before chrome. session_list.rs:859-872 sets the
full-height flex column. The heading and filters can themselves shrink if layout allows it, so which controls clip
remains platform-dependent.

Suggested bucket: other, recoverable via resize or dismissal.

Confidence: likely, actual flex minimums and wrapping unmeasured.

Possible cover: R-74JV4.

Proposed drop: none.
