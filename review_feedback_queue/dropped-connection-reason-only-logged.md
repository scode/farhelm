# When Farhelm drops a working connection, the reason goes only to the log

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A remote machine is short of memory or its disk is stalled. It still accepts connections, so the row turns "Connected".
After 30 seconds without a session list Farhelm drops the connection, reconnects within seconds and repeats. Open
terminals disconnect on each round. Farhelm knows the reason, but Hosts, "Last connection error" and the session card
never mention it, so there is nothing to read, to copy or to act on.

## Details

Suggested bucket: `other`. It is severe for the user it hits, but it needs a badly loaded host.

The timeout is `refresh_once` in `crates/farhelm-helm/src/manager.rs:7016-7044`, which returns the text "the host did
not answer its session list within 30s" together with the end of the connection. `serve` publishes that and at once
publishes "Connecting" without an error, and the reason the connection ended is only logged (about 6888-6893). Reaching
"Connected" clears the stored connection failure (7465-7487). A lost connection starts a new series of attempts, so the
host never settles in the unreachable state, where an error would stay. A connection closed by the host is silent in the
same way.

Fix: carry the reason into the connecting state's last error and into the stored failure ("Connection dropped: the host
did not list its sessions within 30 seconds"), and keep it through the next "Connected" until a refresh succeeds.

Confidence: confirmed from source that the reason is discarded. The repeating cycle rests on an unverified premise, that
such a host still completes the greeting within the 20 seconds an attempt has.

Possible cover: R-FNM4N keeps the last failure of connection attempts until one succeeds and does not speak of lost
connections. R-0GZCQ asks for a concrete, actionable error.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
