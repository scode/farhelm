# Phone alerts go quiet when a host is lost, and the user is not told

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user turns on phone alerts, leaves agents working on a remote host and goes out. The connection drops. If the host
then asks for a password or code, Farhelm asks on the unattended screen and the host stays at "Sign-in needed". If the
network is down, it stays unreachable. An agent there may stop and ask something, but Farhelm cannot see it, so no alert
comes. Nothing told the user that alerts for that host had stopped, and they find out hours later.

## Details

When a connection ends, `serve` withdraws the host's waiting alerts and publishes a connecting state
(`crates/farhelm-helm/src/manager.rs:6900`). The unreachable and sign-in states are only published to the app. The alert
sender knows two kinds, waiting and blocked (`AlertKind`, `crates/farhelm-helm/src/ntfy.rs:424`). The help texts of the
ntfy form (`crates/gui/farhelm-gui/src/settings/ntfy.rs`: `INTRO`, `waiting_agents`, `BLOCKED_HELP`) do not say that
alerts stop while a host is disconnected.

Fix: while alerts are on, send one alert when a host with running sessions has been unreachable for some minutes or
needs a sign-in, and none for short drops. At the least, say in the form that alerts stop for a host while it is
disconnected.

Confidence: confirmed from source, not run. Suggested bucket: `other`: a missing alert kind; `high` if reaching an
absent user is taken as the feature's main promise.

Possible cover: R-JGNN8 (`CONTRACT/notifications-alerts.md`) withdraws a waiting alert on a disconnect and does not
mention telling the user that the host is gone. R-3CS6X lists what sends no alert and does not list this.
`wait-begun-offline-never-alerts.md` is about a wait that is missed even though the host came back.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
