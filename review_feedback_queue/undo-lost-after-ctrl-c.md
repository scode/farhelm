# Undo doesn't bring back a prompt cleared with Ctrl+C

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You press Ctrl+C from terminal habit and your long draft disappears. You press Cmd+Z, as in any text field, and nothing
happens. Up would bring the draft back, but nothing says so. Or you delete a paragraph by mistake, press Up and then
Down to look at an old prompt, and find that Undo can no longer restore the paragraph. The docs list Cmd+Z among the
keys that work in this editor.

## Details

Clearing the draft, stepping through the prompt history, putting a prompt back and restoring a draft all use `set_text`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:4315`, 4935, 5437 and 8684). The component's comment says that this
"clears the whole undo history" (`crates/gui/farhelm-gui/src/components/text_input.rs:802-805`). Tab completion was
moved to `set_text_at_end`, which keeps it, after the same problem there.

A fix is to make the clear one step that Undo can take back, and to keep the draft's undo history across a look at older
prompts.

Confidence: confirmed from source.

Suggested bucket: `other`. Up recovers a cleared draft while the session stays open. Only the paragraph deleted earlier
is really lost.

Possible cover: none. `R-F8PMQ` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` covers the text that a history
walk restores, not Undo. The docs' claim is in `website/src/content/docs/docs/using/keyboard-shortcuts.mdx`.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
