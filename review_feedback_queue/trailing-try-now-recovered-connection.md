# Try now can tear down the connection that just recovered while the request was in transit

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Pressing Try now just as a host comes back can disconnect it again and interrupt its other sessions’ connections.

## Details

Review report reconnect-1/l1 on 724573e3d818d6f3b1c0f8bad648fc7004e7f4d8

Source trace at range end. crates/gui/farhelm-gui/src/session_pane/unavailable.rs:794–871 captures and rechecks an
unreachable incarnation but passes only the host number to hosts/remedies.rs:123–130.
crates/farhelm-helm/src/hosts.rs:2525–2529 takes no expected state. An automatic probe can connect after that UI check,
even during manager.rs:4421–4424. At :4441–4447 and :1542–1559 a connected host skips the Running branch but is nudged
anyway. serve exits at :7716 or :7910 and the host starts its full ladder. This is distinct from reconnect-2/l3 (Retry
during Connecting). A recovered host already Connected at admission is supposed to restart under
manager/CONTRACT.md:99–102,366–375 and CONTRACT/session-view.md:277–281. The issue is applying that intentional
host-wide action to a stale card click offered as an unreachable probe. The connected retry test at
manager.rs:17474–17522 explicitly recovers on the slow probe before pressing Retry.
manager.rs:7908–7914,7939–7950,5950–5971 withdraws pending waiting alerts in grace, retires the shared client, and
starts the ladder. New session operations on that host can be refused while disconnected (sessions/CONTRACT.md R-85V5V).
Discovery clarification of impact (sessions/CONTRACT.md:322–332, client/CONTRACT.md:710–724).
manager.rs:8493–8501,8557,2029–2032 retires the previous client even if other callers hold it.
client.rs:2249–2273,2118,2152–2182 detaches any terminals already reattached on that connection and fails pending
uploads, unfinished downloads and active TCP relays there. Background terminals may await their next retry
(CONTRACT/session-view.md:336–343). This depends on work having resumed before the request is serviced. Neither the
presence of such work in a particular race nor its frequency was measured. Already-started mutating agent answers are
exempt from cancellation. No agent or terminal process restart is implied. CONTRACT/hosts-connection.md:921–925 excludes
intentional Retry from loss diagnostics. Compare the held-click test with this ordering, where no GUI update precedes
dispatch. Give the card an expected unreachable incarnation and ignore a stale request at actor admission, preserving
intentional reconnects from Hosts.

Suggested bucket: other, a timing-dependent extra disconnect, no loss of sessions established. Confidence: confirmed by
source only.

Possible cover: R-08DR0 makes Try now the menu Retry and R-AGKEP requires a real reconnect for a connected host. Neither
addresses a connection newly recovered after the card dispatch. R-XRNS6 allows early input, which is not needed here.

Proposed drop: none.
