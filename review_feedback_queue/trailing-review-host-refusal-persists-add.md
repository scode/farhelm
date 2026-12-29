# Review host refusal persists when Add host gives way to Setup in one update

Reviewed commit: b85523f0a90378ff6d6d9573f7d1f8a26a30508a

## TLDR

After Review host asks the user to close an unrelated dialog, its message can stay over a new dialog without a new
press.

## Details

Review hosts-4/l7 at b85523f0a90378ff6d6d9573f7d1f8a26a30508a

CONTRACT/agent-cli-launch.md R-G4PW5 requires clearing once that dialog closes. With ordinary Add host open, press
Review host on a waiting card, then submit the ordinary Add with confirmation on.
crates/gui/farhelm-gui/src/hosts/add.rs:1398-1429,1518-1535 closes Add and opens Setup inside the same window update.
approvals/region.rs:740-757 stores only WhileFocusLayerOpen. At render (814), lines 517-528 check for any focus layer
(layers.rs:2242), never observing an empty stack. region_tests.rs review_host_says_to_finish_another_request_first
separates closing and reopening with a frame. Track the blocking layer ID and clear on its departure. Check the direct
Add-to-Setup handoff.

Suggested bucket: other, stale advice, the replacement also blocks Review. Confidence: confirmed by static control flow.

Possible coverage: none
