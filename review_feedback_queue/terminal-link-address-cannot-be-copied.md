# The address behind a hyperlink in a terminal is shown on hover but cannot be copied

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent prints a pull request as a hyperlink that shows only `#123`. The user wants to send its address to someone or
open it in another browser profile. Hovering shows the address, but moving toward it closes the hover, selecting the
text copies only `#123`, and there is no command for copying a link. The only way is to open the link in the default
browser and copy it there. That includes a link the hover warns about, which the user may want to inspect without
opening.

## Details

`DisclosureView::panel` (`crates/gui/farhelm-gui/src/terminal/disclosure.rs:596`) draws the target as plain text in a
popover with the Tooltip role and no control, and the popover goes when the pointer leaves the link. `selected_text`
(`terminal.rs:851`) returns the shown text. A right click is used only for mouse reports to a program
(`crates/gui/farhelm-gui/src/terminal/attached.rs:4258` returns for other buttons).

Fix: a modifier click that copies the hovered link's full address, with a hint line in the hover as file links already
have, or a "Copy link" entry in a right-click menu (see `terminal-lacks-middle-and-right-click.md`). Shift with the
platform's opening modifier already means "copy contents" on a file link, so the same chord could copy a web link's
address.

Confidence: confirmed by reading and searching the terminal module.

Suggested bucket: `other`. A detour through the browser exists.

Possible cover: none found.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
