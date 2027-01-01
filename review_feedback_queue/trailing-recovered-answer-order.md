# A live steer receipt can close a turn before its recovered answer appears

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

After a gap, a missing answer can appear below the end of its turn or under the next goal.

## Details

crates/farhelm-supervisor/src/direct_agent/codex/input.rs:857 settles a held completion immediately on the last live
receipt, including via settle_input at 866. Lines 913-923 also close a completed turn when another starts. The scan
still covers the original turn (codex/recovery.rs:425-426,493-516). It projects each previously unseen answer at 601-607
before checking current identity at 609. codex/projection.rs:598-603 and runtime.rs:3373-3382 emit that new row at the
current tail. Compare the live last-item case in codex/tests.rs with history_completes_a_turn_before_its_end, which only
checks a receipt recovered in the merge. Trace an answer missing in the gap followed by completion and a live steer
receipt before merge. Preserve the historical insertion point when releasing controls early. Projection after a closed
turn predates this change, which adds the live receipt path. Before the change, turn_completed retained a pending steer
and user_message only settled starts. With the RPC reply lost in the gap, the new live item path at 865-867 now releases
that turn before merge. The desktop appends an unknown nonempty reply at
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1195-1209. The separate tests at codex/tests.rs:2906 and 3029 do
not combine those paths.

Suggested bucket: other, misleading transcript order during recovery. Confidence: confirmed by source for the supported
event ordering

Possible cover: R-2G0T3 allows early completion, but does not require assigning older output to a later turn

Introduced in 4cf12ae12ee356bcf7c638589ddc54613fe2abc1.

Trailing review codex/l4.
