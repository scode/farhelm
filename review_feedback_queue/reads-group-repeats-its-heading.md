# Opening "2 reads" shows only another closed row that says "2 reads"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent reads two files to answer you. You click `2 reads` to see which ones. Below it appears a second closed line
that also says `2 reads`. You have to click that too to see the files, and once more to see what one of them held.

## Details

The layout draws the work's heading and then groups any two or more adjacent completed reads and searches under a
heading of their own (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2065-2091`), also when that group is
everything the work contains. `transcript/work.rs:1733-1750` expects `2 reads` over `2 reads`. After a turn with a
single stretch of work has ended, the outer row says `Worked for` and the time instead, so the words differ but the
extra click stays.

Verify with a turn that holds two completed reads and nothing else. Fix: leave out the inner group when it is the work's
only content.

Suggested bucket: `other`. An extra click each time. Confidence: confirmed from source and tests.

Possible cover: R-P2FZ3 and R-F20D9 specify the inner group and give no reason that fits this case.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
