# Prompts are refused instead of held while a restoring /clear awaits its HTTP receipt

Reviewed commit: a54c031a3f46bf7c7c77df22d0ee308fd375c410

## TLDR

After requesting a new conversation that restores permissions, users may have to submit their next message again even
when the new conversation opens.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review agy/l7 at `crates/gui/farhelm-gui/src/direct_agent/view.rs:5267`.

Verified l7. crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:267-276 (R-A70GF) holds prompts from the moment the app
asks for a clear. view.rs:7094-7105,7245-7256 starts the hold but also sets permission_request for RestoreOnClear. Enter
on a subsequent message before the receipt returns at 5267-5282 before outbox.send at 5385. The draft survives, but it
never enters the hold. Contrast the native switch at crates/farhelm-supervisor/src/direct_agent/acp.rs:6171-6179, where
only Choose sets live_modes.request. Distinguish restoring clears from mode choices while awaiting acknowledgment, keep
sends local during the clear, and give them back on failure. Check sending before the receipt, not only afterward as
tests/slash_menu.rs:1226-1230 does.

Reviewer priority — other, extra manual retry during the receipt window. Confidence: confirmed by source inspection
only.

Possible overlap — R-ATSYP forbids queueing during a live mode switch. R-BWGME and R-A70GF specifically require local
holds during opening.
