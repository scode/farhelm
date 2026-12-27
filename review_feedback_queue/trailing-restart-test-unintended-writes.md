# Restart refusal tests silently acknowledge unintended registration writes before Save

Reviewed commit: 998454b56d5bc1360d9fa81c421f7b7c7a832fc2

## TLDR

The tests could pass if opening the link or toggling the checkbox saved a change without pressing Save.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `settings-2/f1` at `crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs:49-66`.

crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs:49-66 drains all commands, returns only paths ending in
/restart and answers other writes with success. At lines 470-490 the test drains after opening and Space, before the
explicit Save. test_support.rs:801-809 can therefore count only the later PUT. The deletion case at
restart_with_tests.rs:503-580 also checks only restarts despite claiming nothing was sent. Trace a stray PUT through the
helper's final else branch. Use a helper that permits expected reads and checks every mutation, counting the single
explicit save across the full interaction. Production link opening itself only navigates.

Suggested bucket: other, test gap only.

Confidence: confirmed by source.

Possible cover: R-9BKQW requires no change on opening.

Proposed drop: none.
