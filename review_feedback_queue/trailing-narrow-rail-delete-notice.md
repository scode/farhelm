# At minimum window size an expanded rail and a remaining-session count can squeeze Delete notices out of view

Reviewed commit: 5a90ce7d041fe520feabd18cec65b402e5e655ad

## TLDR

Likely, based on source inspection. When a sandbox stays after Delete, its count can leave too little space to read the
folder paths, even by scrolling.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-2/l3` at `crates/gui/farhelm-gui/src/session_list/delete_notice.rs:261`.

Source analysis. bootstrap.rs:66 permits 720×560. sidebar.rs:110-119 leaves 398px of sidebar for a normal expanded
layout, host_rail/expansion.rs:45 uses 220, leaving 178. delete_notice.rs:258-269,283-310 reserves Dismiss, 8px gap and
56px of horizontal padding (theme.rs:668). The remaining narrow text column must wrap e.g. 'The container stays: 123
other sessions are in it'. Count has 28px top padding, cannot shrink, and sits outside the scrollable stop. The entire
band is capped at at most 196px, less with chrome, while :330-345 reserves another 36px vertical padding. Check actual
wrapped count and visible notice bounds at minimum size. Include count in scrolling area or adapt padding and button
layout. Current tests check labels for mixed results, short notices without a count for scrolling.

Suggested bucket: other, layout-dependent and recoverable by resizing.

Confidence: likely, actual platform font and layout measurements unverified.

Possible cover: R-74JV4.

Proposed drop: none.
