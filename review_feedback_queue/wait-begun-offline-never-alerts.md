# An agent that starts waiting while its host is disconnected never sends a phone alert, even after the reconnect

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user turns on phone alerts, starts an agent on a remote host and leaves the desk with Farhelm running. The Wi-Fi or
VPN drops for a minute, or the host is updated. In that minute the agent stops at a question. Farhelm reconnects on its
own and the list shows the session as waiting, but the phone stays silent for that wait for good.

Short drops are ordinary, and the user has no way to notice. Neither Settings nor the website mentions it. The agent can
sit there for hours.

## Details

Each connection starts with an empty alert policy (`crates/farhelm-helm/src/manager.rs:6598`-6600). `Policy::observe`
marks every session that is waiting in the first listing as handled, with only a debug log
(`crates/farhelm-helm/src/ntfy.rs:252`-265), so it never alerts for that wait. It does not tell a wait that was already
known from one that began in the gap. The helm could: its saved session list still holds each session's last status from
before the drop.

Fix: on a reconnect within one run of Farhelm, alert for sessions that wait now and were not waiting in the last
accepted listing before the drop. Keep the quiet baseline for Farhelm's own start and for turning alerts on (R-VVY0N).
At the least, say in the form that alerts need a live connection. To verify, read the two places;
`baseline_and_new_waiting_session` in `ntfy_tests.rs` pins the baseline.

Confidence: confirmed from source, not run. A laptop that sleeps long enough to lose the connection leads to the same
result, which is likely and was not observed. Suggested bucket: `high`: the alert is lost in the situation it exists
for, after an ordinary network drop.

Possible cover, partial: R-JGNN8 (`CONTRACT/notifications-alerts.md`) has an accepted gap, "a session still waiting
across a disconnect does not alert for that wait", and R-QMEWR (`crates/farhelm-helm/src/notices/INTERNALS.md`) accepts
losing an alert whose settling time and grace period, about 13 seconds by default, are cut short by a drop. Both concern
a wait that began before the disconnect, and that part is not reported here. R-XZV0T specifies the quiet baseline after
a reconnect and gives no reason. None accepts losing a wait that began during the gap.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
