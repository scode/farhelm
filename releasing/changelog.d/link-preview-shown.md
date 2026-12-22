---
kind: fixed
---

A click on a link or file path no longer counts before the preview of where it goes has been on screen in full.

This covers links whose text can differ from their address, and file paths, which a click downloads and can also open.
If you pressed a key, such as Cmd or Ctrl for the click, just as the preview was about to appear, a click right after
it could open the address or download the file before you had seen where it went. The window was very short, about one
screen redraw. A link click that comes too early now says why it did nothing, and one on a file path does nothing.

The same goes for a preview that something was covering, such as an approval, or that ran past the edge of the window.
Being on screen like that no longer counts as having been shown: once the whole preview is in view again, it has to
appear on screen that way before a click counts. Previews of remote `localhost` addresses had this gap too.
