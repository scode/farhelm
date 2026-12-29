# Grouped Antigravity modes work at setup but disable live switching

Reviewed commit: a54c031a3f46bf7c7c77df22d0ee308fd375c410

## TLDR

When the agent groups its choices, the user cannot switch modes even if all choices are valid and the session is idle.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review agy/l5 at `crates/farhelm-supervisor/src/direct_agent/acp.rs:486`.

Verified l5. In crates/farhelm-supervisor/src/direct_agent/acp.rs:7959-7978,7997-8020 the mode reader flattens select
groups. acp/tests.rs:2446-2494 exercises that representation for launch. Even for one group with only unique, short,
named choices and an explicit current ID, acp.rs:471-496 rejects every element with options. Lines
2802-2806,2868-2873,6033-6035,6107-6108 then omit or disable the live offer contrary to R-3CZP5. Validate every leaf
before filtering with a shared count and ID set, preserving order. The fixture also has invalid choices and returns a
flat reply, so does not isolate valid groups. Actual frequency of grouped reports unknown. Synthesis confirms this is a
supervisor restriction, not a wire constraint. crates/farhelm-proto/src/direct_agent/permissions.rs:136-147,167-201
accepts the flattened unique choices, but lines 231-243 reject Choose on the unavailable offer even if clearing remains
possible. crates/farhelm-supervisor/src/direct_agent/runtime.rs:2310-2320 withholds a binding unless an action remains.
crates/gui/farhelm-gui/src/direct_agent/slash.rs:1078-1082 also checks availability. R-MG4R6
(crates/farhelm-proto/src/direct_agent/CONTRACT.md:101-106) requires checking the complete offer. Preserve that check
across all groups.

Reviewer priority — other, interoperability limitation for a particular menu representation. Confidence: confirmed by
source inspection only.

Possible overlap — R-MG4R6 limits count, bytes and duplicates, no flat-only exception.
