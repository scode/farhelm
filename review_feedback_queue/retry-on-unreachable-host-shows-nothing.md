# Retry on an unreachable host shows nothing, and pressing it again cancels the attempt

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host is down because the VPN was off. The user turns the VPN on, opens the host's menu and chooses Retry, "Reconnect
to this host now". The menu closes and the row still says "Unreachable, retrying". An attempt runs in the background for
up to 20 seconds, and up to about 40 in the worst case. If it fails in the same way, nothing ever changes. The user
cannot tell whether Farhelm is trying, has failed again or ignored the press. The natural answer is to press again,
which throws away the running attempt and starts another, so impatient presses keep a slow host from ever connecting.
Take over on a host that just became unreachable is silent in the same way for the whole series of attempts.

## Details

Suggested bucket: `high`. Retry is the only control offered for the most common host problem, and its ordinary failure
is invisible.

`retry_now` only nudges the host's loop (`crates/farhelm-helm/src/manager.rs:3736-3738`). A host in an unreachable,
needs-update or unverified state goes through `hold` (7529-7533), after which the attempt is not "active", and
`connect_phase` publishes "Connecting" only when it is (5495-5513). A failure publishes the same value again, which the
app does not see as a change. A second press during an attempt ends it (5564-5577). For a host owned by another Farhelm
the stages are suppressed as well. In the app, `crates/gui/farhelm-gui/src/hosts/progress.rs:313-325` deliberately shows
nothing for Retry, Adopt and Take over, and "Last connection error" has no time and is hidden unless Details is on
(`crates/gui/farhelm-gui/src/hosts.rs:1069-1109`). The test `retry_now_on_an_unreachable_host_is_a_single_probe` pins
that a retry leaves the display alone.

Fix: keep the single attempt, but publish that an attempt the user asked for is running ("Unreachable, trying now...")
without changing the state itself, show when the last attempt ended, and let a repeated press join the running attempt.

Confidence: confirmed from source.

Possible cover: R-AGKEP gives as its reason that "a user clicking retry is not evidence that a down host is back", which
explains the single attempt. R-DG7E9 avoids flicker every 45 seconds from background checks, and R-PGBW2 specifies the
kept state. None accepts showing nothing after an explicit press.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
