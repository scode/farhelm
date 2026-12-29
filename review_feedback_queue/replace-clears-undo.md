# A failed or cancelled Replace clears Undo in the surviving chat draft

Reviewed commit: 7e18d353f4dffd2ad8ef43e31f9cc1a16286d9c6

## TLDR

The current draft survives but earlier edits cannot be undone after Replace fails.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review drafts/l1 at `crates/gui/farhelm-gui/src/direct_agent/view.rs:8196`.

Source inspection only. Paths under crates/gui/farhelm-gui/src. Verified further against gpui-base 1.1.0
src/input/base/state.rs:1636–1644. set_readonly clears both Undo and Redo. direct_agent/view.rs:8170–8196,8266 toggles
read-only on the same field. components/text_input.rs:902–916 explicitly documents that this erases Undo and shows the
composer using Kit directly. Reopening only flips the flag. Preserve undo through an edit gate that retains Kit history
or add support in Kit. Synthesis confirms an independent undo reset after paste. direct_agent/view.rs:8174–8185 calls
components/text_input.rs:997–1011 when a paste window is remembered, resetting text even if the read finished.
Preserving Undo therefore also requires cancelling outstanding pastes without resetting the document.
direct_agent/tests.rs:37107–37164 checks surviving text and typing, never Undo. The no-paste case suffices to isolate
the read-only change. The accepted gap R-QDXYX in store/CONTRACT.md:616–624 applies to DraftInput during saving.

Reviewer priority — other, editing regression with current contents intact. Confidence: confirmed by source contract.

Possible overlap — store/CONTRACT.md:622 covers a refused save. Replace does not save the draft.
