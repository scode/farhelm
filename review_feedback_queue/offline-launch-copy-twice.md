# Offline Copy lists a queued launch message twice if the first catch-up breaks before the ledger

Reviewed commit: cb6ba697718a3afaf732ceed9c5052d65a0ef54c

## TLDR

After an interruption and another outage, one launch message can appear as two possibly delivered messages.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review messages/l2 at `crates/gui/farhelm-gui/src/direct_agent/view.rs:1623`.

crates/farhelm-supervisor/src/direct_agent/codex/input.rs:436-464 queues the launch ID behind an autonomous turn.
crates/gui/farhelm-gui/src/direct_agent/view.rs:4230 saves that queue immediately. On the first attachment cut before
the final prompt batch, direct_agent/outbox.rs:255,264-265,584 still derive initial- from an empty ledger. For a stale
Interrupted row drafts.rs:967-998 enables both copies. view.rs:1623-1649,1680-1699 deduplicates against initial- instead
of the actual initial-<ledger>, so the queued ID survives. Inspect those branches with the interrupted snapshot in
terminal/set/tests.rs:12567 and a queued launch ID. Carry the launch identity in the snapshot or recognize the reserved
launch ID before the ledger arrives. Synthesis confirms the specific route. On a Codex resume a matching goal turn
before the opening reply becomes active at crates/farhelm-supervisor/src/direct_agent/codex/open.rs:141-162,203-209
(direct_agent/CONTRACT.md:1826-1831). The ledger arrives separately under R-6A50T. The GUI copies the queue at
direct_agent/view.rs:4230 before it updates the outbox at :4555-4565. A disconnect after the helm has learned
Interrupted preserves the status with stale set at crates/farhelm-helm/src/aggregate.rs:289.
session_pane/unavailable.rs:133-134,539-545 uses that row. The initial and queued branches at
direct_agent/view.rs:1645-1661,1684-1697 therefore both run. terminal/set/tests.rs:12567-12625 starts with a previously
completed attachment and ordinary numeric IDs. direct_agent/tests/undelivered.rs:24-55 already has the ledger. Neither
tests first attachment without a ledger. This is separate from consent/l2, which depends on a saved notice and a working
row. The reachable interrupted surface has a related pre-existing overlap. session_pane.rs:1516-1523,1550-1569 draws the
launch strip separately, and session_pane/card.rs:474-495,505-510 iterates every queued ID. The new regression reported
here is specifically the stale card after an incomplete first snapshot sequence, not the pre-existing separate surfaces.
direct_agent/tests/undelivered.rs:19-46 explicitly specifies one Copy per ID.

Reviewer priority — other, misleading duplicate recovery items. Confidence: confirmed by source.
