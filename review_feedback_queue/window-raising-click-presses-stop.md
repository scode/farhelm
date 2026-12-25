# The click that only brings Farhelm's window forward also presses what is under it, Stop included

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm is partly visible behind another app, and the user clicks it only to bring it forward. On a Mac that same click
also presses whatever lies under the pointer. If that is the open session's Stop button and the session has no extra
terminals, the working agent and everything it started end at once, with no question.

The same slip elsewhere is milder. In a terminal, a click that lands on a web address opens it, so the browser takes the
front away again, and an agent that uses the mouse receives the click. In the bottom bar, the folder and the command
copy themselves, so the text the user had just copied in the other app is gone when they paste.

## Details

The macOS view accepts the activating click (`vendor/gpui_platform_macos/src/window.rs:4036-4041`, `accepts_first_mouse`
returns YES) and marks it `first_mouse: true` (`window.rs:3213-3225`). GPUI offers the mark to click handlers as
`ClickEvent::first_focus` (`vendor/gpui/src/interactive.rs:460-463`). Under `crates/gui` the field appears only in
tests, so nothing acts on it.

Stop: the header's button (`crates/gui/farhelm-gui/src/session_pane/header.rs:1085`) runs `act_from_header` on any
click, and `stop::asks` (`session_list/stop.rs:102`) asks only when the session lists terminal tabs. R-94YRK specifies
that question and says nothing about an activating click. Restart, Replace and Delete on a working session ask first
unless confirmations are skipped.

Terminal: `crates/gui/farhelm-gui/src/terminal/attached.rs:4158` (`press`) records a link press or reports the press to
the program, and `link_released` (2890) opens a printed web address, which needs no hover display (R-2VP7A). A file link
needs its display presented first, so a download from such a click rests on the unverified premise that the display is
presented while the window is inactive. R-MMYJW says links open on click and does not mention this one.

Bottom bar: the copy fields (`session_pane/details.rs:504`, `components/copy_field.rs`) write the clipboard on any click
delivered through `activate_on_click` (`components/mod.rs:457`).

Fix: let a press marked `first_mouse` raise the window and take focus, and otherwise do nothing. The guard belongs in
the shared click helper and in the terminal's `press`, so that the terminal starts no link click, selection or mouse
report from it. If that is thought too broad, it should cover at least the actions that end, open, send or copy
something. Wayland also sets the mark when an activation token is waiting
(`vendor/gpui_platform_linux/src/linux/wayland/client.rs:2656`), where users may expect a click to pass through, so
decide Linux separately. To verify, simulate a press with `first_mouse: true` on Stop and on a printed address.

Confidence: confirmed from source for the path from the event to each action; not observed on a Mac. How often the
pointer lands on such a control is not known.

Suggested bucket: `highest`, uncertain. Ending the user's running agent without intent is the reason. The conversation
can usually be resumed afterwards, so `high` is arguable. The link and clipboard cases alone would be `high` or `other`.

Possible cover: none found. The queued plan `card-presses-hit-their-target.md` guards approval cards against stray
presses and does not cover this.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
