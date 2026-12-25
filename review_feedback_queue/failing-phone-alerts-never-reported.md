# Phone alerts can stop being delivered and nothing in the app ever says so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user sets up phone alerts and the test arrives. Weeks later the access token expires, or their own ntfy server moves.
From then on every alert is refused and dropped. The phone stays silent, which to the user means that no agent needs
them, while agents wait for hours.

Back at the desk nothing explains it. The Notifications page still shows alerts as on, and the notifications bell has no
entry. Only pressing Send test, which the user has no reason to do, would show the failure. A short network drop at the
wrong moment also loses the only alert for that wait.

## Details

`deliver` logs `ntfy alert failed; dropping alert` and returns (`crates/farhelm-helm/src/ntfy.rs:995`). Each alert is
one attempt with a five second timeout and no retry (`client_builder`), and the wait is already marked handled, so it is
never queued again. No state remembers the failure: `GET /api/ntfy-alerts` returns only the saved settings,
`NoticeContent` (`crates/farhelm-proto/src/notices.rs`) has no such kind, and the line beside Send test covers unsaved
edits and switches that are off (`saved_state`, `crates/gui/farhelm-gui/src/settings/ntfy.rs:808`).

Fix: remember the time and reason of the last failed background send, show it beside Send test and as a notice in the
notifications bell, and clear it on the next success. The logged reason is already built without topic, token or title
(R-KWMXF), so it can be shown. One bounded retry for a connection failure could be considered.

Confidence: confirmed from source, not run. Suggested bucket: `high`: a feature whose only purpose is to reach an absent
user fails silently for as long as the cause lasts.

Possible cover: R-C4SMG (`CONTRACT/notifications-alerts.md`) says that failed sends are logged, dropped and never
retried. Its detail holds only tests, so it does not accept leaving the user uninformed. R-0GZCQ (`CONTRACT/global.md`)
requires every failed operation to surface, and its list of silent exceptions does not name these sends. The website
says that failed sends are dropped, not that nothing reports it.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
