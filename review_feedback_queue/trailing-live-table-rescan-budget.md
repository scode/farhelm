# Live table scoring can revisit more than 64 KiB of earlier rows after a cooldown

Reviewed commit: b9fd283d3a8ecbf317d573267ad12f93eba16118

## TLDR

A small update to a streaming table can make the window process a backlog of earlier rows in one frame.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-1/l2` at `crates/gui/farhelm-gui/src/direct_agent/columns.rs:633`.

Commit `b9fd283d3a8ecbf317d573267ad12f93eba16118` (activated by e53c5b11c08aff30e3e0a36b32a9efc28c56871c)

Under crates/gui/farhelm-gui/src/direct_agent/, grid.rs:270-300 measures each new row. columns.rs:539-544 advances
weighed during cooldown but leaves scores behind. At the next eligible draw lines 548-552 retain at least the current
width if its minimums stayed fixed. The budget at 612-614 prevents creating a new score but 618-636 always scans every
row since a retained score. A move within budget at 60 rows leaves 29 intervening rows before the next eligible update,
easily over 64 KiB of already measured text with several long cells per row. A gesture hold at grid.rs:337-348 can also
defer arbitrarily many rows. Track scores incrementally as rows arrive or reject catch-up over budget. Check visits per
draw, not just the number of weigh calls. These rows are scored for the first time at that width, but they are prior
draws' rows, not new arrivals.

Suggested bucket: other, bounded work contract failure, no runtime stall measured.

Confidence: confirmed by source.

Possible cover: R-9AFFA (INTERNALS.md:485-488) allows widths counted all along, which these have not been.

Proposed drop: none
