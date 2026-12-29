# A valid Plan-only update hides the Guarded restoration on /clear

Reviewed commit: a54c031a3f46bf7c7c77df22d0ee308fd375c410

## TLDR

If the agent switches itself to Plan and stops offering Auto and Default, clearing can restore Guarded without the
preview or opening notice.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review agy/l12 at `crates/farhelm-supervisor/src/direct_agent/acp.rs:5806`.

Resolved for a ready Guarded session without a local mode pick. Under crates/farhelm-supervisor/src/direct_agent,
acp.rs:2800 starts changed=false. A single valid select listing only Plan as current passes 471-496. At
5133-5138,2867-2884,3025-3069 the independent report replaces the list without changing that bit or running startup
checks. antigravity.rs:90,136-143 finds neither asking choice. acp.rs:5794-5813 therefore returns false even though Plan
cannot be the Guarded target. This skips the existing generic Guarded disclosure at 6077-6089, passes
runtime.rs:2428-2447 and acp.rs:6203-6209, and skips the notice at 3437-3453 even when the new conversation offers Auto.
R-QHC43 (CONTRACT/direct-agents.md:184-186) requires both. For a valid Guarded report without an asking choice, require
restoration review using the generic label. Extend acp/tests.rs:5562-5585 beyond its unchanged list.

Reviewer priority — other, depends on an agent-initiated replacement list. Confidence: confirmed by source inspection
only.

Possible overlap — l8 involves multiple invalid reports and a retained target. This case uses one valid report and no
target, and needs a separate check.
