# While a dialog is open the window cannot be moved by its title bar

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens New session, Add host or Send feedback and then needs a path or an error from another window that Farhelm
covers. They grab the top of the Farhelm window and drag, and nothing moves. They have to close the dialog, in some
cases losing what they typed, move the window and start again. On Linux desktops where Farhelm draws its own title bar,
such as GNOME, its Minimize, Maximize and Close buttons ignore clicks as well, so the window seems to hang. With the
quick switcher or the keyboard shortcut list open, a press on the bar closes that dialog instead.

## Details

Every dialog's veil fills the whole root view and takes the pointer (`crates/gui/farhelm-gui/src/layers.rs:2627-2650`).
The comment at line 2657 says it covers the title bar "so the bar stays inert", and
`crates/gui/farhelm-gui/src/desktop/linux_title_bar.rs:25-27` points to the compositor's own keys as the way to move the
window. macOS has no such keys. There the app owns the title bar drag (`crates/gui/farhelm-gui/src/desktop.rs:564`), and
the only handler that starts a move is on the band's rows (`crates/gui/farhelm-gui/src/desktop/title_band.rs:220-256`),
which lie under the veil. The Mac's traffic lights are drawn by the system and still work. A veil that dismisses on an
outside press (quick switcher, Keyboard shortcuts) treats a press on the bar as one.

Verify: open Settings and drag the top of the window.

Fix: start the veil below the drawn bar on Linux, or draw the bar above it. On macOS let a press on the band's empty
background move the window while the page's controls in the band stay inert.

Suggested bucket: `other`. One reviewer suggested `high` for GNOME, but the website says a Linux desktop app is not
supported yet, so ordinary users meet only the Mac half today. Raise it before a Linux release. Confidence: confirmed
from source; the Mac behavior was not observed running.

Possible cover: R-1Q5TH (`CONTRACT/keyboard-focus.md`) makes the page behind a modal dialog inert and does not mention
the window's frame. R-N25GD (`CONTRACT/desktop-chrome-and-ui.md`) says the band behaves like a classic title bar and
names no exception for dialogs. `linux-title-bar-missing-from-spec.md` asks for a rule about the drawn bar and does not
raise this.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
