# Right-clicking in an agent's conversation does nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent prints a pull request's address in a sentence and you want to send it to a colleague. You right-click it for
"Copy link" and nothing happens. Dragging over it copies the whole paragraph, so you have to open the page and copy the
address there. Right-clicking the prompt box to paste does nothing either. Session rows in the same window do open a
menu on a right-click.

## Details

The rows of the conversation react to the left button only
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:7336-7366`). The app's right-button handlers and context menus are on
session rows, headers and a few buttons; none is under `direct_agent/`.
`a_secondary_click_with_cmd_on_an_offered_address_does_nothing` (`tests.rs:15023`) pins that a right-click on a link
does nothing, which is right for opening tunnels. Text fields switch the toolkit's own menu off
(`crates/gui/farhelm-gui/src/components/text_input.rs:598-646`).

Fix: a menu on links and paths (open, copy the address or path, download), on highlighted rows (copy) and in the prompt
box (cut, copy, paste).

Suggested bucket: `other`. The keyboard covers the prompt box; copying a single address has no good route. Confidence:
confirmed from source.

Possible cover: R-B73XR (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`) says text fields have no context menu, without
a reason, and does not speak of the conversation. `transcript-selects-whole-lines-only` from the same review is the
reason a lone address is hard to copy.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
