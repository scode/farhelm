---
kind: fixed
---

In an Antigravity (ACP) session, pasting into the prompt box now attaches a copied file or screenshot. Before, a
screenshot copied together with a text label or link pasted the label instead of attaching the image.

The bug shipped in v0.47.0. On macOS it hit only clipboards that hold an image beside text (screenshots copied from some
apps, images copied from a browser); a plain screenshot or a file copied in Finder already attached. On Linux under
Wayland, files and images copied in another program never attached and the paste typed text or nothing, but the Linux
desktop app is unsupported, so the public entry leaves that out (EDITORIAL_GUIDANCE.md). The change also drops pasted
text that arrives after you typed, moved the cursor or left the prompt box, which in practice matters only on Wayland,
where a slow program can take a moment to hand over its clipboard. On Wayland, of two quick pastes of another
program's text only one lands, and it may be the earlier, as in every other text field.

Caveat worth weighing for the entry: on macOS, a clipboard that holds text together with an image rendering of that
text (any image type the app reads, TIFF included) now attaches the image instead of typing the text, since the prompt
box now prefers an image to text as the session terminal's paste already did. Copied spreadsheet cells may be such a
clipboard, but that example is a guess from how such apps commonly fill the clipboard, not something tested; the
curator should verify it before using it.
