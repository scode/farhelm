# Pasting a tab-separated command joins shell words before launch

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

A command copied with tabs between arguments can run with different arguments or fail because adjacent words are joined.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `gpui-1/l7` at `crates/gui/farhelm-gui/src/launcher/view.rs:853`.

Confirmed the lead by tracing crates/gui/farhelm-gui/src/launcher/view.rs:853,953-966,1122,2387 through
launcher/draft.rs:1182-1183 to launcher/request.rs:604. The command advertised as run exactly as written is taken from a
one-line field after gpui-base 1.1.0 src/input/base/state.rs:3795-3813,5062-5074,5773-5778 deletes tabs.
0.9.1:3269-3288,4143-4147 retained them. Preserve tabs or visibly refuse unsupported text before changing it. Check
exact draft and submitted command against the pasted text, including quoted tabs. Shares the normalization cause with
l6.

Suggested bucket: high, rare but changes command semantics. No loss of user work established.

Confidence: confirmed by source.

Possible cover: R-9811D concerns accepted commands. Alteration occurs before acceptance.

Proposed drop: none
