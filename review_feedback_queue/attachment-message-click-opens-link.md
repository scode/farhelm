# Clicking a terminal's attachment message opens a web link hidden underneath it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an attachment fails, Farhelm draws a solid message over the bottom right of the terminal. A click on the message
goes to the terminal text it hides. If that is a printed web address, the browser opens a page the user could not see.
The message cannot be dismissed or copied from, so a user may well click it.

## Details

Bucket: `other`. It needs an address under the message, and it opens only a web page that a click on the visible text
would open.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-files-1/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-FQ0R9` lets presses pass through pills and does not speak of this message. The strip's
own doc comment accepts pass-through for selection drags only.

Location: `crates/gui/farhelm-gui/src/terminal/attachments.rs:317`

strip() (attachments.rs:317-341) draws an opaque background and has no listener and no occlusion; its doc says this is
deliberate, so that a selection dragged into the corner reaches the terminal. The terminal draws it over the grid
(terminal/attached.rs, render: children(bottom) after child(body)). For a press there, pressed_link (attached.rs:2837)
finds the link from the cell alone. click_visibility (3441) returns Ok for a printed address with no disclosure (3451),
so no cover check runs. web_link_was_painted (terminal.rs:805) compares only the last painted grid's geometry, not what
was drawn over it. link_released (2874) then opens the address. Under mouse reporting a click that is on no such link is
reported to the program at a cell the user cannot see.

R-2VP7A (CONTRACT/terminal-links.md) lets printed addresses open without a disclosure 'because what is shown is what
opens'; here nothing is shown. R-G9KB0 (CONTRACT/helm-connection.md) says an action is ignored when 'its target is no
longer in view'.

File links and program hyperlinks are not affected in the same way: they need their own panel, fully visible, before a
click counts.

Route: an attachment fails, or an upload lands while the terminal cannot take its path, while a printed web address
reaches the bottom right of the terminal; the user clicks the message.

Verify: in a test, print an address on the last row so that it ends at the right edge, show a failure line and click
inside the strip's bounds; the address opens.

Fix: ignore plain clicks inside the strip's bounds while still letting drags through, or make the strip take the
pointer.

Conclusion from source, not executed.

Confidence: confirmed from source for the click path; likely that the strip's element blocks no pointer input, which
rests on its own doc and on it setting no occlusion.

Possible cover: R-FQ0R9 accepts presses passing through pills, not this message. The strip's doc accepts pass-through
for selection drags only.

The message line at the top of a terminal and of a direct agent's transcript has the same defect through different code
(`terminal/disclosure.rs:289`); it is a separate finding.
