# An automatic host update can cut off a session launch or an upload in progress

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The app has just been updated and reopened, and its hosts reconnect and are updated in the background, which is the
default. The user goes back to work and starts a session with a new checkout, or attaches a large file. When the
background update restarts Farhelm on that host, the launch or upload fails with 'the supervisor connection closed after
the request was sent'. Nothing connects this with the update. A failed session can be left behind although the launcher
said 'Not launched'. Had the user pressed Update, Farhelm would have refused while a session was launching.

## Details

Manual Update asks `launch_in_flight` first (`crates/gui/farhelm-gui/src/hosts/update.rs`, `start_as` and `start_all`;
`crates/gui/farhelm-gui/src/hosts.rs:1316`). `scan`, `eligible` and `eligible_memory` in
`crates/farhelm-helm/src/provisioning/automatic.rs:173-308` look at the preference, other work on the host, sign-in and
the connection, and not at launches or uploads. An ordinary launch takes no lock that they check.

What stays behind follows from the checkout rules: a session and its checkout are kept after such a failure and an
interrupted preparation is not repeated (R-T6ZVQ, R-9MZ90, R-PHCN9).

Verify: follow an automatic run to its start and look for a check of open requests. Fix: have the helm count launches
and uploads in progress per host and treat such a host as busy, which costs no attempt.

Suggested bucket: `other`, because sessions already running survive and the launch or upload can be repeated, but it
happens under the default setting in the minutes after an app update.

Confidence: Confirmed from source for the missing check. The overlap was not observed.

Possible cover: R-0762X says 'Launches and host-registry changes exclude each other' without mentioning automatic
updates. R-39HEM skips only busy hosts.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
