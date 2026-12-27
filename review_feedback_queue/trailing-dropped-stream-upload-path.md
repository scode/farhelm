# A completed upload can lose its path when the terminal stream has already dropped but the GUI has yet to hear

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

If the terminal disconnects as a file finishes uploading, the file can be on the host without its path appearing
anywhere.

## Details

The reviewer traced this behavior to an earlier change, 3b5ea31565754477c754d7dfc0ca09ba61df8323. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 3b5ea31565754477c754d7dfc0ca09ba61df8323. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/l3` at `crates/gui/farhelm-gui/src/terminal/attached.rs:2004`.

Commit `3b5ea31565754477c754d7dfc0ca09ba61df8323` (historical origin of callback, per git log -S. Pre-existing race,
incomplete fix in 96b759266b5f297cdaaeffde7dec8cecd7242211 retained by e785c6362f5bf4c0bf8e8ab861cc13dd06742d6b).

Source only. Compare the independent transfer and terminal streams. In
crates/farhelm-helm-client/src/terminal.rs:904-905,1001-1017 the socket can end and the reconnect worker discard input
before the GUI processes its state event. At crates/gui/farhelm-gui/src/terminal/attached.rs:1732-46,1985-2009 the last
applied state still says live. The upload callback sends and returns, bypassing not_typed. Lines 1437-63 and
terminal.rs:321-324 take no result, even when the worker drops the input at :912-915. Check the ordering with the
disconnect queued before HTTP completion but applied to the GUI after it. The tests settle the disconnect first. Keep
stale input discarded, give path delivery a completion result and show the retained path when discarded or uncertain.

Suggested bucket: other, rare loss of the displayed location, file remains stored.

Confidence: confirmed by source.

Possible cover: R-GTBE3 requires dropping stale input, not silently losing the path (R-FSQB0, R-EDBS2).

Proposed drop: none.
