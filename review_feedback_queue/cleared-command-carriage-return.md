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

## Further evidence through 6551db14

A multi-cursor paste into a stored post-clone command can leave a new carriage return in the command instead of a plain
line break.

Review composer-5/l7 at 9cace0a08e98a78c996992e9d5dabdcb766d206b

CONTRACT/terminal-links.md:35-42 now explicitly promises lone CR conversion. The detail at 202-208 already did, so the
behavior predates the commit and the amended summary overstates it. Under crates/gui/farhelm-gui/src,
settings/checkout_field.rs:192 uses an ordinary growing box. components/text_input.rs:2320-2329 delegates synchronous
pastes with as many LF-delimited pieces as cursors to Kit. gpui-base 1.1.0 input/base/state.rs:3826-3839 strips CR only
at piece ends. An interior lone CR survives, and components/text_input.rs:1641-1646 skips normalization because the
existing value contains a stored CR (R-GG4C8). The Settings save at settings/checkout_field.rs:208-211 retains the
nonblank command verbatim, so the extra CR reaches the write. Compare components/tests/text_input.rs:1048-1057, which
checks CRLF only. Normalize the incoming pieces before distribution as in the spelled path, preserving existing returns.

Suggested bucket: other, unusual combination of stored CR and multiline clipboard content with multiple cursors.
Confidence: confirmed by source inspection only.

Possible coverage: none
