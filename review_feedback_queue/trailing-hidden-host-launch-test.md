# The hidden-host test checks selection but misses an accidental Launch press

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test promises that Enter on an offscreen match won't press Launch, but a mistaken press could go unnoticed.

## Details

Review report menus-1/l7 on a13308fc7a0988d0df44904a6786e03eeee5252b

Under crates/gui/farhelm-gui/src/launcher/, view_tests.rs:6815–6825,6868–6881 uses a new draft with no agent
(draft.rs:620–638). After Enter it checks only host ID, list presence and button focus. Calling press instead of
returning at view/host_picker.rs:220–222 need not change any of those. view.rs:2184–2218,2380–2399 and
view/hook_question.rs:373–394 can explain a refused press or keep a pending one. Compare view_tests.rs:6775–6781 where a
closed Enter is distinguished by shown_refusal. Establish an initially absent refusal and check it stays absent, with a
positive control for a closed Enter on the same draft, or use a launchable setup and observe pending and sent requests.
This is a gap in the test, not an observed launch.

Suggested bucket: other, test evidence only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
