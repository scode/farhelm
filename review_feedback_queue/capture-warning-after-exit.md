# A capture pass can warn after the terminal has already reported exit

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A session can still get a missing conversation warning after its agent has exited.

## Details

Independent check. FILTER.md:36–40 explicitly excludes durably recorded wrong state. Reviewed capture.rs:169–178 raises
a session notification, and store.rs:7385–7416 inserts or reopens it. CONTRACT/notifications-notices.md:78–79,384–386
specifies persistence across restarts without time expiry. The narrow race can therefore create a durable false
notification beyond a misleading log diagnostic.

### Source from `activity/l4`

Change under review: ccad392a08fad4e6021e43494f5a8c54201eaff6

Location: `crates/farhelm-supervisor/src/service/capture.rs:428-436`

Confirmed the gap by source. A terminal can become dead after observation but before capture
(crates/farhelm-supervisor/src/service/ticker.rs:1256-1264,1394-1404). Restart on another session also runs fleet
capture independently at service/core.rs:13656. Live death is separate evidence at service/status.rs:895-937. Until an
observer commits it, both the mirror checked at service/capture.rs:428-436 and database checked at store.rs:7387-7416
can still say running. Trace an expired timer with no report through service/capture.rs:111-120. Neither check consults
the dead terminal. Tests at capture.rs:599-618,1175-1190 already give one side a terminal outcome. Check current
terminal death before warning and cover dead host evidence with both outcomes running.

Synthesis, test reach: service/capture.rs:480-508 constructs no real terminal and injects both clock origins, so the
running control can fail on a broken outcome check for every kind. The stale-mirror test at :1145-1194 commits the exit
before direct notification admission. Both tests can pass during this distinct live-evidence gap.
service/status.rs:154-175 already makes the current terminal evidence available independently of the row. This concerns
terminal agents with injected reporters, not direct agents waiting for their host on restart.

Suggested bucket: other, misleading diagnostic under narrow timing. Confidence: confirmed from source only.

Possible cover: CONTRACT/notifications-notices.md:152-166 R-C7QWK explicitly promises no notification after exit.
R-JWRWJ likewise excludes ended launches.

Proposed drop: none
