# Pasting a previously cleared post-clone command on Wayland can restore hidden carriage returns

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Pasting a previously cleared post-clone command on Wayland can restore hidden carriage returns

## Details

### Source from `messages/l2`

Change under review: 67fc6b81961a3bcea80390fd1028c02bbccd9c99

Location: `crates/gui/farhelm-gui/src/components/text_input.rs:1152`

Paths under crates/gui/farhelm-gui/src. settings/checkout_field.rs:192 uses this growing field. Clearing a loaded
command records its old value at components/text_input.rs:1144-52. A foreign paste of that same text into the empty box
bypasses conversion as if it were Undo. CONTRACT/terminal-links.md:194-196 exempts a box that already holds a return,
not an empty box. Compare components/tests/text_input.rs:965-994 with a cleared box. Distinguish history traversal from
paste by edit origin. Retaining every distinct full pre-edit value while a return remains also grows memory with every
edit.

Suggested bucket: other, narrow equality case

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
