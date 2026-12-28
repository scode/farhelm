# Sound tracking retains every deleted environment host until the UI resets

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Repeatedly creating and deleting disposable environments gradually grows the desktop app's memory use even when the host
list returns to its original size.

## Details

### Source from `notifications/l5`

Change under review: ed1dbf9acd0ffa090095930a7af2792e045254ca

Location: `crates/gui/farhelm-gui/src/sounds/owner.rs:181`

Source only. crates/gui/farhelm-gui/src/sounds/owner.rs:85–88,150–161,181–195 only extends the per-UI set after each
successful list. crates/farhelm-helm/src/hosts.rs:298–318 includes session-owned hosts.
crates/farhelm-helm/src/store.rs:3835–3836,25306 ensures IDs never repeat. Compare set cardinality across successive
connected environments removed with their sessions (CONTRACT/environments-sandbox-sessions.md R-21Z2X). Retain IDs
present on successful complete host snapshots, preserving them during unavailable reads and disconnects.

Suggested bucket: other, small memory cost per environment. Confidence: confirmed by source.

Possible cover: INTERNALS.md:421–424 R-SDPP7 distinguishes unbounded accumulation from retaining metadata about an
unavailable supervisor.

Proposed drop: none
