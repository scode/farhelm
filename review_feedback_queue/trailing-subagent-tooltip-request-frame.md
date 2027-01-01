# A visible subagent tooltip paints once over the first frame of a request or form if its row survives

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When a question appears, the previous hover card can briefly obscure it.

## Details

Review report chat-2/l4 on b16d5820cf1f01f704c6e14749b92d8b46495cb3

Under crates/gui/farhelm-gui/src, direct_agent/CONTRACT.md:991-999 (R-F20D9) calls for dropping visible help on arrival.
direct_agent/view/subagents.rs:25-43,124-134 omits help but skips withdrawal for a retained key.
components/mod.rs:531-535 still adds a tracker because layers/tooltip.rs:656-667 schedules settlement and returns the
current owner. The tracker writes Drawn at 412 before cleanup. Compare components/mod.rs:457-460 and
layers/tooltip.rs:123-126. Extend the first-frame paint assertion to an unchanged roster and a new request. Suppress
that frame's target and tracker without losing hover registration for later. Synthesis evidence for the timing and test
gap: layers/tooltip.rs:1108-1119 defers cleanup. layers.rs:3292-3326 builds the card and layers/beside.rs:654-677 places
it unless hidden or excluded. direct_agent/tests/pinned_time.rs:380-387 replaces the key in the first-paint test,
whereas the retained-key case at 427-458 checks after presentation. The extra paint is the violation whether or not its
placement actually overlaps an answer.

Suggested bucket: other. One-frame presentation error only, answer guard remains. Confidence: confirmed by source, no
runtime observation.

Possible cover: R-KYSGE specifies withdrawal when drawn without help. No explicit one-frame exception in R-F20D9.

Proposed drop: none
