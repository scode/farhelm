# Queue shortcut test passes even if Ctrl+Enter silently does nothing during compaction

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test can miss a missing explanation when the user tries to queue while compacting.

## Details

Review report compact-3/l2 on ce7c5b574033db91dae78725839a75b042344618

Corrected to range-end lines 273-315, specifically 298-303. crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs
compact_blocks_submissions_and_keeps_stop uses an idle snapshot then presses ctrl-enter and enter before inspecting one
refusal. In view.rs:5564-5569 and 5682-5689 Queue would do nothing without its compaction refusal because no steerable
turn exists. Enter alone supplies the checked message. view.rs:6729-6745 and 15399-15424 also adds interception for
non-steering sessions that the combined assertion cannot distinguish from ignoring the key. Check the Ctrl+Enter outcome
independently before Enter, including the unchanged draft and absence of input, and check Queue visibility with an
overlapping steerable turn.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
