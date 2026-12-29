# Marked Stop still closes a first tab that appears during a held click with confirmations skipped

Reviewed commit: a5e11c22e4452814ff597181c05355db8ca645b4

## TLDR

Holding Stop on the marked bar while the first terminal tab opens can end the new shell without a fresh click.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review consent/l4 at `crates/gui/farhelm-gui/src/session_list/marking.rs:1123`.

Change a5e11c22e4452814ff597181c05355db8ca645b4 introduced the shown-only marked handler. Reviewed
dd9ec631eab4b115ac166ea7ef52476c44c9ff05 leaves this parallel path unchanged.

Under crates/gui/farhelm-gui/src/, session_list/marking.rs:1080-1127 recaptures a marked Stop on every ordinary redraw
with the same button ID. Its release handler calls shown(), which accepts a frame presented during the press
(prompt.rs:1500-1510). Compare session_list/menu.rs:771-774,1382. With Skip on, a marked live session on a regular host
and the first tab becoming listed between down and up, session_list/bulk.rs:512,1347-1371,1488-1499,741 takes the
updated guard from stop.rs:109 and starts without asking. The first tab may already be running from an outstanding open.
Inspect the same timing as session_list/menu_tests.rs:2145-2200 on the bar. Require shown_before_press here and on
corresponding menu items (marking.rs:1688). Further checks: terminal/set.rs:3321-3367 opens under the session key. Let
that operation settle before release, so bulk.rs:1654-1661 no longer sees it busy.
vendor/gpui/src/elements/div.rs:3137-3168,3287-3320 retains mouse-down by ID and uses the current listener on release.
session_list/bulk_tests.rs:2404-2435 covers a held Confirm, not a skipped press on the bar. The same review should
include the shared Delete listener and marking.rs:1166,1629 for Restart/Replace. Synthesis revision after history and
caller checks: bulk.rs:1390-1407 tests exclusions, not TabOpen. The ordinary non-environment target remains enabled.
menu.rs:993-999 and bulk.rs:1654-1661 check busy at dispatch, after the operation can settle. stop.rs:160-162 never asks
with Skip. No early release needed, so CONTRACT/helm-connection.md:85-91,331-338,358-363 does not excuse this.
CONTRACT/destructive-consent.md:294-303 says “A session that showed no tab at the click isn't covered (R-9BG71).” The
other exception requires another listed tab. The press boundary follows menu_tests.rs:2143-2198 and
prompt/CONTRACT.md:205-209,249-252. Independent of pointer/l4 (marked submenu after deferred parent dismissal,
marking.rs:858-880,1726-1733,1781-1796). No menu involved here.

Reviewer priority — highest, a new shell can be stopped beyond press-time consent. Confidence: confirmed from source
only.

Possible overlap — R-7KJS4 explicitly excludes a session showing no tabs. R-X4PSX, R-MSEN9, R-G9KB0.
