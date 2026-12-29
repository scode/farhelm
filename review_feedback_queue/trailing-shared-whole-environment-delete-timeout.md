# Shared whole-environment Delete timeout applies inconsistently across represented targets

Reviewed commit: 0055e57fb917b5513943b4cdcb89904a925e1e57

## TLDR

After a slow bulk sandbox deletion fails, automatic selection can open one of the marked sessions but skips another
solely because of their order.

## Details

Review lifecycle-2/l1 at 0055e57fb917b5513943b4cdcb89904a925e1e57

R-FMMJV shares one request. In crates/gui/farhelm-gui/src/session_list/bulk.rs:1647-1672,1780-1795,1838-1860 the sender
represents several marked sessions but only shares refusal lines. environment_delete.rs:316,341-368 records the 504
under frozen.key alone, then forgets the whole request's line. delete.rs:739-750 retains only that key. When a late
unsealed failure restores ordinary host state (CONTRACT/environments-sandbox-sessions.md R-AJ1SR),
session_list.rs:635-641 can pick the other marked session after the open one disappears despite the same timeout
(CONTRACT/session-view.md R-6B2BH). Trace the same keys through a later shared refusal, which similarly fails to clear a
sibling's prior timeout. Record the result for all represented targets at settlement.

Suggested bucket: other, inconsistent automatic selection, manual selection works. Confidence: confirmed by source.
Discovery 1 resolves the interpretation with navigation-4/l6, which independently confirms that R-6B2BH still applies to
all represented targets after the host leaves Deleting. Source only.

Possible coverage: R-AJ1SR restores host state but does not exempt any marked target from R-6B2BH. Revised after tracing
the shared callback. Synthesis adds CONTRACT/destructive-consent.md R-G7ACS. Even a hidden sibling is not counted as
skipped if another listed session sends the whole-host request, and it gets the refusal too. This supports treating
every represented target as having received that Delete outcome. R-C8Q6V allows lag but no later push repairs the
difference in timeout membership.
