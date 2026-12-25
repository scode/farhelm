# Host settings does not show that the host's tunnels or credentials failed, and its header stays green

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You add a tunnel in a host's settings and press Save. The page answers "Tunnels saved. Check Hosts for tunnel status."
You have to close the dialog, open Hosts and turn on Details to learn that the port was already taken, and then open the
settings again to correct it. If you reopen the settings later, nothing on the Tunnels page says that the tunnels are
down, and the dialog's header shows a green dot and "Connected", while the sidebar shows the same host with an amber
dot. Failed credential delivery is missing from the header in the same way.

## Details

`heading` in `crates/gui/farhelm-gui/src/hosts/settings.rs:2178` draws the dot with `phase::tone(&view.state)` (line
2205). Everywhere else a host's dot uses `phase::host_tone` (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:166`),
which turns amber when credentials were not delivered or a connected host's tunnels failed. The words stay "Connected"
in both, so only the color differs.

The Tunnels section (`crates/gui/farhelm-gui/src/hosts/settings/tunnels.rs`) shows the stored list, and after a save the
line at 373. The live status is already in the same pushed host entry (`HostView.tunnels`), so no new data is needed.

The reason can be reached from the attention list, whose Details opens it in Hosts (R-QSNZS), but that list is not shown
while Hosts is open, and the save line does not mention it.

A fix: use `host_tone` in the header, and show the current tunnel status and its reason on the Tunnels page, with the
same words as `tunnel_lines`. Do the same for `credential_warning` on the Credentials page. The saved line can then drop
"Check Hosts". Saving on a connected host reconnects it, so the status has to be the one of the new connection; while
the host is reconnecting, show no old status.

Confidence: confirmed from source. Suggested bucket: `other`, because the status exists a few clicks away.

Possible cover: R-35CEX (`CONTRACT/hosts-connection.md`) says that host details show the live status and that a
successful save alone does not mean the listeners are up. It does not say that the section leaves the status out.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
