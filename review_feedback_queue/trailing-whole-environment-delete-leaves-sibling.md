# Whole-environment Delete leaves sibling chats occupying recent slots under a filtered listing

Reviewed commit: d9ecf9d57f04b3399a951124fce01446e36b2e90

## TLDR

Deleting a sandbox or container through one session can leave other chats from that environment held by the app in the
background after they are gone.

## Details

Review chat-2/l1 at d9ecf9d57f04b3399a951124fce01446e36b2e90

Under crates/gui/farhelm-gui/src/, session_list/environment_delete.rs:122-129,318-335 sends whole-environment Delete for
a disconnected environment but records only frozen.key on success. crates/farhelm-helm/src/sessions/sandbox.rs:575-619
removes the whole host. With two recently visited chats there, another session open, and a status filter still applied,
even a successful push with both rows gone fails session.rs:349-361's complete listing check.
session_pane.rs:382-397,915-960 retains the sibling view because neither the named omission nor the single command key
covers it. The store follower in session_pane/card.rs:434-435 uses the same predicate. R-75PZX and R-SXBM3 require
dropping visits on proven removal. This is direct confirmation, not an inference from a partial listing under R-269TH.
Verify by tracing a successful whole deletion from a suspended session row with a second hidden sibling under a filter.
Record the removed host incarnation for this outcome and prune its owners and visit keys when rows leave. Keep
session-only Delete narrow. Synthesis extension: crates/farhelm-helm/src/aggregate.rs:403 keeps matching present while
filtered. GUI session_list/bulk.rs:1619-1625 also sends just one whole-environment request. Under
crates/gui/farhelm-gui/src/, session_list/delete.rs:641-648,704-706 supplies the same incomplete command evidence to
terminal/attachments.rs:1158-1162, so a still-active sibling upload misses the interruption and reporting path at
1772-1800 (R-DYVZK). The GUI viewer can survive even if the actual transport has disconnected. Use the frozen entry UUID
(R-C8037), not the numeric host or a later live lookup, for all affected consumers. The single-source tests at
session_pane/tests.rs:9709-9764 cannot catch this. A confirmed shell closure without roster change is a separate trigger
requiring tab evidence.

Suggested bucket: other. Obsolete viewer and visit state until later eviction, full refresh or reset. No evidence of
lost work. Confidence: confirmed by source only.

Possible coverage: lifecycle-2 whole-environment Delete propagation under filtering shares this cause. Consolidate with
it while preserving chat eviction coverage. hosts-12 l3 covers the separate tab case. R-269TH governs inferred removals
only.
