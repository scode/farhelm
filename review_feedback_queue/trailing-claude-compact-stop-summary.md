# Claude Compact summary omits the targeted Stop requirement and missed-interrupt behavior

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A reader following the rule summary could interrupt a new Claude reply after the compaction had already finished.

## Details

Review report compact-5/f1 on 222250701cfb01d2749c0bd1c4d8a216b4614408

Under crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:854-858 says “On Claude adapter v2 use only the live
built-in and verify the manual boundary and command result.” The rest covers newer replies, handoff, readings and v1 but
omits the Stop check at 3602-3605, “If the adapter has already seen the command end or cannot attribute the work to it,
report a missed interrupt without interrupting the Query.” Even checking the viewer's operation ID in the supervisor
cannot cover an unseen result in the journal. The adapter implements the extra check at claude-v2.mjs:1062-1068.
Preserve that and summarize SDK UUID targeting, missed Stop and separate deadlines in R-KJKNC, including that a missed
Stop preserves the command deadline. This is a spec omission only.

Suggested bucket: other, code already protects the new reply. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
