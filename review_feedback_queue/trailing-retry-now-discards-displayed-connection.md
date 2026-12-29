# Retry now discards the displayed connection and closes Notifications even if it cannot ask

Reviewed commit: 5e79128d8ba00e41acbca9c422d261e51e204e1c

## TLDR

A refresh between displaying and pressing Retry now can silently close the panel without a question, or ask about a new
connection instead.

## Details

Review navigation-6/l1 at 5e79128d8ba00e41acbca9c422d261e51e204e1c

Under crates/gui/farhelm-gui/src, rail_notices.rs:648-676 collapses retry_target to a boolean. At 1088-1093 the handler
closes the panel before trash.rs:601-612 selects a target from live state. A read starting in between makes
trash/listing.rs:513-517,543-550 return None. A completed reconnect showing the same stuck ID gives a different
incarnation. Compare trash/dialog.rs:253-260,556-566, which pins it. R-DT3YT applies at the opener. Carry the rendered
Target through the handler, compare it to current eligibility before closing the panel and ask only on a match. Check
the gap between a panel frame and the click, absent from rail_notices/tests.rs:1038-1088.

Suggested bucket: other, a lost press or changed question. The answer itself still checks the frozen connection at
trash.rs:666-687. Confidence: confirmed by static control flow, timing not exercised

Possible coverage: R-NX2GG permits some stale actions but does not require closing and marking the panel read on a
failed handoff.

Synthesis attribution: 5e79128d^:crates/gui/farhelm-gui/src/trash.rs:565-577 already selected retry_target live. The
introduced regression is closing Notifications before finding out whether a question can open. Parent
rail_notices.rs:1087-1089 left the panel open on refusal. R-2TZ5M permits a live refusal and requires any question that
proceeds to use the admitted snapshot. A host recheck at trash.rs:410-428 can start without a user action. Distinct from
l3 because this press also dismisses the panel and records its read mark.
