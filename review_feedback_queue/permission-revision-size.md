# An exact-fit permission menu can disconnect the viewer when its revision gains a digit

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

A large Antigravity mode menu can disconnect the chat when the agent becomes idle instead of showing the choices or
explaining that they are too large.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review approval-host/l4 at `crates/farhelm-supervisor/src/direct_agent/runtime.rs:2366`.

Synthesis confirms the real producer bound independently of grouped modes. In
crates/farhelm-supervisor/src/direct_agent/, acp.rs:2802-2816,2867-2882,7959-7978,7997-8020 passes flat, unique, named
choices through to the stored list. The 64-entry retention limit exceeds the 32-choice permission limit.
transcript.rs:91-97,119-120 and antigravity.rs:119-134 preserve individual labels up to 1024 bytes. Even the names alone
allow 32768 bytes in aggregate, varying in single bytes, with no aggregate cutoff before runtime validation.
Explanations are fixed or absent (antigravity.rs:153-167). acp.rs:3118-3125,6107-6118 changes availability with turn
state. This does not require grouped modes, which fail separate validation (agy/l5). transcript.rs:3680-3708 starts with
a fixed maximum revision and never exercises the increment. service/direct_stream.rs:274-298 sends each event in order
without coalescing. In crates/farhelm-supervisor/src/direct_agent/runtime.rs:2310-2334,2361-2375 the offer passes
validation with the previous revision, then publish_offer changes that serialized number before emitting it. An
actionable offer exactly at the 16 KiB bound becomes one byte too large when the revision gains a decimal digit. ACP
accepts up to 32 variable-length names of up to 1024 bytes (acp.rs:471-496,6037-6054, transcript.rs:97,
antigravity.rs:119-134), so the limit can bind independently of individual field bounds. Trace a busy-to-idle change
through runtime.rs:2979,3087 and take_fresh:3154-57. Even if a later projection corrects the offer, the invalid event
remains in the batch. transcript.rs:365-374,1114 checks total size only.
crates/farhelm-proto/src/direct_agent.rs:1362-65,1560,1686-87 and direct_agent/permissions.rs:199 enforce the nested
bound at encode. crates/farhelm-supervisor/src/service/direct_stream.rs:303-309 ends the attachment on failure.
Recompute the projection with the incremented revision before caching or emitting it, using the existing unavailable
fallback.

Reviewer priority — other, rare recoverable attachment interruption. Confidence: confirmed by source for the boundary
case, no runtime observation or claim about typical menu sizes.

Possible overlap — none. R-MG4R6 requires the bound.
