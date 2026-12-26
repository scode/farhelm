# The list of open tunnels can close a tunnel but not open its page or copy its address

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You opened a remote dev server through a tunnel, closed the browser tab, and later want the page back. The tunnel button
in the session still shows the tunnel, but the list behind it can only close tunnels. Nothing there opens the page or
copies its address. You have to find the original link again in the terminal or the conversation, or work out that
":54321" means typing http://127.0.0.1:54321.

## Details

`TunnelList::render` in `crates/gui/farhelm-gui/src/terminal/tunnels.rs:1383` draws one row per tunnel: the mapping as a
sentence, for example ":54321 → build-box:5173", and a close icon button. Below the rows comes Close all (line 1459).
There is no other control.

The way back that does exist is clicking the printed link again with Cmd held, which reuses the open listener (R-C5RDQ,
`open_from` in `crates/farhelm-helm/src/tunnels.rs:360`). It works only while the user can still find the link, which
may have scrolled out of the terminal's history.

A fix: give each row an Open action, and offer to copy the address. The listener's metadata (`TunnelInfo`,
`crates/farhelm-helm/src/tunnels.rs:70`) holds only an id and the two ports, so a GUI-only change can open the root page
over http. Reopening the original path, or an https link, needs the helm to keep the last opened URL, and that URL can
hold a secret in its query. Links must still open through the helm (R-6D18Q). If an Open action is added, it is also a
harmless place for the list's first focus, which today is Close all (recorded separately).

Confidence: confirmed from source. Suggested bucket: `other`, because a workaround exists and nothing is lost.

Possible cover: R-SGXW9 (`CONTRACT/open-url-and-tunnels.md`) says the list offers a close per listener and Close all. It
neither excludes other actions nor gives a reason.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
