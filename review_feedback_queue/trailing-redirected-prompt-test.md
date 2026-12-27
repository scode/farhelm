# The deleted-session test infers prompt delivery from local deletion and never checks the terminal input

Reviewed commit: 184406a42e4f68bcf4e44d484be29855c9f8370c

## TLDR

A missing or duplicate terminal prompt could pass the test that promises exactly one delivery to the chosen agent.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/f3` at `crates/gui/farhelm-gui/src/session_pane/tests.rs:3949-3986`.

The test checks one transfer to b, then local disappearance after a successful upload. Removing the send_user at
terminal/attached.rs:1990 while retaining delivered would leave these assertions intact. The wrong-key case at :3950
invokes the controller directly, so even a button resolving the live selection would pass. Check the terminal input
stream for the prompt exactly once and exercise a real press across a selection change. The original #6187 test stopped
at the upload, and the later extension still conflates local deletion and delivery.

Suggested bucket: other, test coverage gap.

Confidence: confirmed by source only.

Possible cover: upload-1/l4 is the related runtime issue, attributed to #6217.

Proposed drop: none Revision: corrected final-tree line references after checking the later changes.
