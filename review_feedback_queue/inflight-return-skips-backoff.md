# Returning during an in-flight retry can skip the next backoff after a fresh refusal

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Opening a background session while it is already trying to reconnect can trigger an extra immediate attempt after the
host refuses that try.

## Details

### Source from `reconnect/l16`

Change under review: 46468490ebbaf63183af80eb82da916576c6bcde

Location: `crates/gui/farhelm-gui/src/session_pane.rs:752-762`

The automatic request on return is new. The client queue behavior predates it. At
crates/gui/farhelm-gui/src/session_pane.rs:752-762 the intended in-flight case waits the next rung.
terminal/set.rs:1511-1520 forwards to all surfaces, and terminal/attached.rs:923-951 and direct_agent/view.rs:2846-2854
include active retries. Check crates/farhelm-helm-client/src/terminal.rs:345-349,782-804. A request queued during a dial
carries no attempt identity. When both the failed dial and request are ready the select can take the dial first. The
socket case also prefers a ready refusal to the request at 873-877,928-946. The retry loop publishes a new wait at
718-741 and idle consumes the old request as permission to skip it at 1036-1053. This contradicts the handle's promise
to ignore requests outside a wait. Bind the automatic request to the reported waiting attempt and check it at
consumption, or withhold it for active attempts and guard against late delivery.

Suggested bucket: other, one extra retry on an ordinary return. Confidence: confirmed by source for coincident
readiness, no runtime observations.

Possible cover: R-58N4A at CONTRACT/session-view.md:237-240 ends the existing wait, R-FCWQN at
crates/farhelm-helm-client/CONTRACT.md:183-191 sets the subsequent delays.

Proposed drop: none
