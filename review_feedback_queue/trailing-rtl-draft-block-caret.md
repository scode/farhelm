# The solid block at the end of a right-to-left draft covers the final letter

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

While typing a right-to-left prompt the green block obscures the letter just entered.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-1/l10` at `crates/gui/farhelm-gui/src/components/text_input.rs:365`.

CONTRACT/direct-agents.md:239-244 requires text under the block to stay readable.
crates/gui/farhelm-gui/src/components/text_input.rs:362-385 uses the logical next character to choose opacity and always
extends right from the insertion point. At the logical end of a short Hebrew paragraph the insertion point is at the
visual left of its last letter. There is no next character, so lines 302-317 paint solid green over the glyph. Check
pinned gpui-base 1.1.0 src/input/base/element.rs:4578-4591, base/state.rs:1413-1436,
editor/display_map/text_wrapper.rs:1948-1959,2061-2089 and editor/display_map/bidi_caret.rs:261-282 for paragraph
direction and visual edges. Additional verification: editor/display_map/inline_line.rs:56-66,159-164 constructs the bidi
map from shaped text and uses it for x_for_index. The single-letter case in bidi_caret.rs:261-269 directly maps logical
end to zero and start to glyph width. Use visual direction to put the block on the free side and its opaque edge at the
stroke, with right-to-left coverage including a line end.

Suggested bucket: other, affects right-to-left drafts.

Confidence: confirmed by source for a visually reordered paragraph, no runtime observation.

Possible cover: none

Proposed drop: none
