# A tunnel to a dev server that is not running opens a broken browser page and Farhelm does not say why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent on a remote host printed http://localhost:5173 and its dev server has since stopped, or is not up yet. You
Cmd-click the link, or choose Tunnel and open on the approval card. The browser opens 127.0.0.1 with a port number you
have never seen and says that the connection closed or that no data came. Farhelm's tunnel button looks just as it does
when the page works. You cannot tell a stopped server from a broken tunnel, although the host told Farhelm that nothing
is listening on that port. The same happens when you reload a tunneled page while its host is offline.

## Details

`open_from` in `crates/farhelm-helm/src/tunnels.rs:360` binds a local listener, opens the browser and reports success.
It never asks whether anything answers on the remote port. For each browser connection, `accept_loop` calls
`client.relay_tcp` and throws the result away (`let _ = ...`, line 324). If the host has no route, or its installation
changed, the surrounding `if let` skips the relay, also without a word. Nothing is logged.

The supervisor does report the cause. In `crates/farhelm-supervisor/src/service/tcp_relays.rs:293-302` a failed connect
is answered with an error that carries the system's text, typically "Connection refused". `connect_loopback` (line 331)
tries IPv4 and then IPv6 for `localhost` and the wildcard addresses and returns only the IPv6 error, so a message built
from it should name the port rather than quote that error.

`TunnelInfo` (`crates/farhelm-helm/src/tunnels.rs:70`) holds an id and two ports, so the tunnel button and its list have
no failure to show. The existing notice under the terminal's top row shows only failed opens, closes and list reads, and
here the open succeeded. For an approval card, the agent that asked is told that the link opened.

A new Cmd-click while the host is offline is explained: `route_active_session` refuses it and the notice shows the
reason. Only an already open tunnel is silent in that case.

A fix could remember the last failed connection for each tunnel, show it on the button, in the list and in the notice
("Nothing is listening on port 5173 on build-box"), and clear it when a connection succeeds. Trying the remote port once
before opening the browser would catch the most common case and could also give the agent a truthful answer. The
rejected connection must not end the listener, since a dev server often comes up a moment later.

Confidence: confirmed from source that the reason arrives and is dropped. The browser's exact error page was not
observed.

Suggested bucket: `high`. Stopped and restarted dev servers are ordinary, and the result points at Farhelm's tunnel
instead of the server. `other` is defensible, since the browser does show an error and nothing is lost.

Possible cover, none of it sufficient. R-ES0QW (`crates/farhelm-helm/src/client/CONTRACT.md`) accepts that the app shows
nothing for connections past the cap of 256 and mentions a disconnected host as a comparison. R-PSNSB says that new
connections fail while the host is away. Neither speaks of a port nobody listens on. R-14Z7Z does not list this failure,
and R-0GZCQ asks for a concrete, actionable error. The plan `localhost-tunnel-cap.md` has the same aside. The untrue
sentence in the tunnel list about offline hosts is `trailing-tunnel-list-offline-note-contradicts-r-psnsb.md`.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
