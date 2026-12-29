# Undo after pasting over a numbered checkout name restores the suffix as part of the base

Reviewed commit: 9cace0a08e98a78c996992e9d5dabdcb766d206b

## TLDR

A template name already numbered because it was taken looks restored after Undo, but Save as template can now save the
numbered text instead of the original base.

## Details

Review composer-5/l4 at 9cace0a08e98a78c996992e9d5dabdcb766d206b

crates/gui/farhelm-gui/src/launcher/view/shown_text.rs:125-129 loads shown_name as the raw history baseline.
launcher/draft.rs:1604,1616-1623,1645-1649 derive it from the base and checkout sequence. On Undo
launcher/view.rs:1356-1370 still invokes edit_name, which sets kind None and writes the resolved title as the actual
name (draft.rs:1655-1674). Follow-up source check confirms the original base is gone.
crates/gui/farhelm-gui/src/templates/apply.rs:164-171 reads the exact title after Undo because neither name_kind nor
numbered_base remains. templates/save.rs:158,177-191 checks the touched name and submits it. The earlier setter side
effect predates this commit, which newly promises restoration and adds the incomplete raw baseline. R-DAS1X makes an
edit exact but R-YQCPT requires Undo to restore the raw value and untouched state and R-XHRZ4 preserves the unnumbered
base. Compare the raw template snapshot before and after the first edit is undone, including the name kind. Capture the
base and kind separately from the displayed name and restore them at the loaded boundary, revalidating the preview.

Suggested bucket: other, a niche mismatch in the saved default and numbering behavior. Confidence: confirmed by source,
no execution.

Possible coverage: none
