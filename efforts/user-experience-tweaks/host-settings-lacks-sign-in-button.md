# Host settings shows "Waiting for sign-in" with no way to answer

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user moves a password-protected server to a new address and saves it in Host settings. The host reconnects and asks
for the password. The dialog's header changes to "Waiting for sign-in", but the dialog has no Answer or Sign in button,
and the button in the attention list is behind it. If the user goes on to other settings or waits for a box to open, the
question expires after two minutes and the header says "Sign-in needed", again with no control. The box does not open by
itself after the dialog is closed either.

## Details

Suggested bucket: `other`. It needs a host that asks for a password or code together with a connection change, and the
user can sign in after closing the dialog.

The header draws only the phase's words (`crates/gui/farhelm-gui/src/hosts/settings.rs:2198-2215`), and the file has no
use of the sign-in controls. A question never opens over another layer, and opens by itself only for a press that was
recorded as wanting it (`crates/gui/farhelm-gui/src/sign_in.rs:249-287`). Saving records nothing: `sign_in::started` is
called only by the Sign in button and by Add host (`crates/gui/farhelm-gui/src/hosts/add.rs:1251`). Changing the
Tailscale switch closes the shared connections (`crates/farhelm-helm/src/hosts.rs:1256-1305`) and takes the same path.

Fix: put the Answer or Sign in button beside the status in the header, and count these saves as the user's own request,
so that the question can open over the dialog or right after it closes.

Confidence: confirmed from source for the missing control and the missing record. That the new destination asks depends
on the user's SSH setup.

Possible cover: R-1DB87 lists the attention row, Hosts and the session card as places to answer and gives no reason for
leaving out this dialog. R-RRYM6 says the popover opens on a manual action that needs the same connection.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
