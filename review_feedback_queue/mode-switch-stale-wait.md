# The editor keeps telling users to wait after Antigravity finishes changing modes

Reviewed commit: a54c031a3f46bf7c7c77df22d0ee308fd375c410

## TLDR

A prompt held back while the mode changes remains ready to send, but the wait instruction stays on screen.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review agy/l3 at `crates/gui/farhelm-gui/src/direct_agent/view.rs:5279`.

Verified l3. crates/gui/farhelm-gui/src/direct_agent/view.rs:5267-5281 sets a static refusal even after the HTTP
receipt, based on the agent's pending metadata alone. A live update clearing pending runs 4366 and 7019-7025, which
handle only slash refusals. The static message clears at 7270-7278 on receipt or snapshot (7316,4376), neither needed
again. See tests/slash_menu.rs:1497-1522 which already steps through this but only checks draft, chips and sends. Retire
just PERMISSION_SEND_WAIT when neither wait remains and assert the note disappears.

Reviewer priority — other, stale guidance, manual retry works. Confidence: confirmed by source inspection only.

Possible overlap — R-ATSYP requires explaining the wait.
