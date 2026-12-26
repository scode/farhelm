# A terminal tab that fails to open or close after 20 seconds leaves no explanation

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a slow host takes over 20 seconds to open or close a terminal tab, Farhelm says the request is still being carried
out. If it then fails, only the helm's log says why.

## Details

The tab routes in `crates/farhelm-helm/src/sessions.rs` stop waiting for the host at the reply deadline. The work
continues, but the window no longer gets its answer. A laptop changing networks can hit this deadline while the remote
host still appears connected.

Save the failure in Notifications, where the user can still find it after leaving the session. If the connection drops
and Farhelm cannot confirm the result, say so.

Confidence: confirmed from source. The timing on a dead link was not observed.

Suggested bucket: high, because sleep, network changes and loaded hosts are ordinary.
