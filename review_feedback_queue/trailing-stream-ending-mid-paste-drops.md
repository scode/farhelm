# A stream ending mid-paste drops the collected prefix without a terminal input warning

Reviewed commit: da3e4a1eefde9c39fb4fd1bea6f16fa0f0953e42

## TLDR

When the terminal fails during a large paste, none of the paste may arrive and the reconnect can hide that fact.

## Details

Review terminal-8/l2 at da3e4a1eefde9c39fb4fd1bea6f16fa0f0953e42

Revision adds the shipped source of split pastes at crates/gui/farhelm-input-mapping/src/lib.rs:44-54 and corrects the
end-revision teardown lines. The new precedence check at crates/farhelm-supervisor/src/service/grid_stream.rs:448-465
asks only the pump. At :1254-1262 a nonfinal paste stays in HostAttach and has neither a queued item nor a receipt. If
the runtime goes unavailable between frames, :1418-1432 can settle cleanly. The natural detach at
crates/farhelm-supervisor/src/service/connection.rs:1329-1354,1555-1572 drops that input and reports Other. R-FV73M
specifies dropping it whole but does not waive R-CR6XP's warning for interrupted pastes. Check for a collected paste
under the attachment lock when claiming the natural detach and promote the verdict before dropping input. Existing
settlement tests cover queued and handed-off writes.

Suggested bucket: other, rare missing warning for repeatable input. Confidence: confirmed by source.

Possible coverage: Rechecked crates/farhelm-supervisor/src/grid/CONTRACT.md:288-290,300-306,315-318. R-FV73M says “A
paste whose last part never arrives is dropped whole: nothing of it is written.” R-JK0YV governs disposal of unsent
input, not notification. Neither accepts omitting the input failure on natural stream failure. R-48MNQ
(CONTRACT/session-view.md:308-312) excludes inference from a dropped link alone. Here the supervisor has positive
evidence of a paste prefix in memory and still has a channel to report its disposal. This excludes an explicit viewer
departure or unavailable reporting channel. The drop predates this commit. The gap is in the new precedence and
reporting contract.
