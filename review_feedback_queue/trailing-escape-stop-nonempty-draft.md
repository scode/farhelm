# Escape guidance when the command menu is hidden

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

When the command menu is open but hidden, the hint can say Escape cancels the current turn even though the first press
closes the menu and leaves the agent running.

## Details

The later typed-draft fix covers ordinary text and a dismissed menu. The independent check retained only the hidden,
still-open menu at tests.rs:13749–13764.

### Evidence at the reviewed revision

The later typed-draft fix covers ordinary text and a dismissed menu. The independent check retained only the hidden,
still-open menu at tests.rs:13749–13764.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-2/f4` at `crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:673–675`.

Commit `4ff332644007c5a6aae2bce3a8c7a25a91097394` carries the previous status line’s wording into the new strip.

For a running turn with no settings or queued prompts, type ordinary draft text. Under crates/gui/farhelm-gui/src/,
direct_agent/view/prompt_strip.rs:663–679 offers “Esc cancels the turn” independently of that text.
direct_agent/view.rs:8895–8911 installs the interrupt through on_escape_when_empty only. components/text_input.rs:82–91
specifies that text leaves Escape to propagate. Compare the hint in direct_agent/tests.rs:13683–13701, which only checks
the empty draft. Qualify the guidance with the empty-editor condition or omit the cancellation clause while text is
present. Check typing and clearing a draft without ending the turn. Further source check:
components/text_input.rs:1546–1555 actually gates the callback on state.text(cx).is_empty().
CONTRACT/direct-agents.md:629–631 specifies “Escape with no text in the editor”. The related test
direct_agent/tests.rs:13749–13764 actively requires the same cancellation hint with a nonempty / draft and a hidden menu
even though direct_agent/INTERNALS.md:697–701 says Escape closes that menu. Adjust this expectation too. Use text
emptiness rather than absence of chips, since attachments alone still allow interruption.

Suggested bucket: other, inaccurate keyboard guidance.

Confidence: confirmed by source, no execution.

Possible cover: R-DBDAA and R-ATSYP govern actual cancellation. Independent of voice capture, no menu or dictation
involved.

Proposed drop: none

### composer-1/l14 — The strip promises Escape cancels a turn while a nonempty draft prevents that shortcut

`crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:673`

Commit `4ff332644007c5a6aae2bce3a8c7a25a91097394` reimplements the hint, retaining the parent's wording at
view.rs:8868-8877.

Someone drafting their next message can follow the shortcut displayed beside it and leave the current turn running.

In crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:659-679 a running turn with no settings, queue, menu or
form gets the cancellation hint regardless of draft text. With ordinary text and no dictation, view.rs:8906-8910 only
installs on_escape_when_empty. components/text_input.rs:1546-1556 never calls that handler with text present. R-DBDAA in
direct_agent/INTERNALS.md:12-16 requires an empty editor. Check the visible and accessible hint after editing an
ordinary draft during tests.rs:13683-13700. Additional validation: CONTRACT/direct-agents.md:629 limits this to no text.
view.rs:4288-4289 dispatches the interrupt via this handler. view/prompt_strip.rs:507-513 draws its hint.
tests.rs:13717-13748 explicitly expects the cancellation wording after menu dismissal with the slash still in the editor
until Backspace. Adjust that expectation too. Qualify the hint or omit its cancellation clause until the draft is empty.
Keep key behavior.

Suggested bucket: other, misleading shortcut in the fallback strip.

Confidence: confirmed by source, no execution.

Possible cover: Confirmed duplicate of composer-2/f4 after comparing trigger, affected handler and proposed correction.
Merge as one item, retaining both test cases at tests.rs:13717-13764. composer-2/l13 addresses dictation priority. This
occurs with no recording and needs a separate draft condition.

Proposed drop: none
