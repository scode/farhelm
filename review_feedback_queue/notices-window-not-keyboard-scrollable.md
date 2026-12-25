# On a Mac, no key closes the Open-Source Notices window

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a Mac, Escape and Cmd+W, the usual keys for closing a secondary window, do nothing in the Open-Source Notices window.
The next key a person is likely to try is Cmd+Q, which quits all of Farhelm.

## Details

Bucket: `other`. The window is rarely opened, and its close button works.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9, which added it to this file's
first finding, that the window could not be scrolled from the keyboard. That finding was triaged on its own and is fixed
(`TRIAGE_OUTCOMES_ARCHIVE.md`, the entry with this file's name), so only this one is left to decide.

From source: Escape is bound to an action whose root handler only dismisses an open layer
(`crates/gui/farhelm-gui/src/focus.rs`), and this window has none. Cmd+W is bound to deleting the selected session
(`crates/gui/farhelm-gui/src/actions.rs`) and is handled only by the main view
(`crates/gui/farhelm-gui/src/main_view.rs`). The Mac menu bar has no close item
(`crates/gui/farhelm-gui/src/desktop/menu.rs`). R-W8J6F specifies the missing item. Its reason, that Cmd+W belongs to
the session, applies to the main window only.

Fix: let Escape and Cmd+W close this window, with a test that neither key reaches a session.

Confidence: read from source and not run.
