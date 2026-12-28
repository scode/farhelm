# Restart with can keep the recovery card hidden if the new terminal disappears before the next listing

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If the new terminal host disappears immediately after Restart with, the open session can stay without its recovery card
even after the host reports the missing terminal.

## Details

### Source from `restart/l1`

Change under review: 2b30bfcc395908f0c6e4cc29571355f892e94e6d

Location: `crates/gui/farhelm-gui/src/launcher/launch.rs:868-870`

The supervisor samples presence once (crates/farhelm-supervisor/src/service/core.rs:14823-14832). Let that reply report
a terminal while the list still says Interrupted, the ordering covered by the new test. launcher/launch.rs:868-870 now
sets the same key-only mark as plain Restart. If the terminal host then goes away before the next status refresh,
service/status.rs:630-641,677-680 reports terminal_missing even for an exited session. With the supervisor reachable,
the refreshed row goes directly from Interrupted to MissingTerminal.
crates/gui/farhelm-gui/src/session_pane/card.rs:105-118,181-196,214-236,397-405 never clear the mark on that transition.
Every further missing report stays suppressed despite R-ZW3YM. R-BQP53 permits an early dismissal until the list catches
up. Distinguish a post-restart host observation from the old cached status, e.g. by tying the override to a host refresh
and retiring it on fresh evidence of absence. Check a reply followed directly by a fresh missing-terminal listing
without any intermediate healthy push.

Suggested bucket: other, rare misleading recovery UI, header still available. Confidence: confirmed by source for the
specified ordering. No runtime observation or frequency claim.

Possible cover: R-BQP53 and card.rs:17-25 describe retaining a mark during the gap but do not accept indefinite
suppression.

Proposed drop: none

Revision: crates/gui/farhelm-gui/src/session_pane/card_tests.rs:589-619 intentionally bridges a repeated stale absence
and inserts a healthy row before a later loss. That intervening row is precisely what the fresh loss scenario lacks.
R-NMG3V in crates/farhelm-supervisor/src/service/core/CONTRACT.md:86-87,321-327 distinguishes a gone terminal host from
a merely exited agent. The helm returns SessionInfo directly at crates/farhelm-helm/src/sessions.rs:808-812,3694.

Synthesis revision: timing established. Start with an Interrupted row.
crates/farhelm-supervisor/src/service/core.rs:14873-14918 constructs a provisional Unknown. Its terminal sample at
14827-14832 can precede terminal-host failure. In crates/farhelm-helm/src/sessions.rs:3891-3894,1701-1709 the helm seeds
the reply and returns it. session_cache.rs:147-153,172-176,192-197 keeps Interrupted even with terminal_missing false,
so that seed cannot clear the mark. manager.rs:3060-3090 requests a refresh asynchronously and 7248-7265 starts a
separate network drain. No healthy drain must intervene. With no concurrent list already delivered, the independent
terminal host can die after sampling and before that drain, even while the reply is in transit.
hosts/terminal.rs:4309-4327 sets Gone on failed reconnection to the absent socket without disconnecting the supervisor.
A fresh listing therefore has terminal_missing true. Whether this arrives just before or after the GUI handles success,
reason(row) remains Some throughout, even as the reason changes. No other premise or runtime evidence needed for
reachability. A healthy refresh, stale host or row removal would break this sequence.
