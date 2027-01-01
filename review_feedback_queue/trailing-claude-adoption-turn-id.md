# Adoption skips the live turn UUID check after pickup while the prompt write is still journaled

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If saved prompt identities disagree after Claude starts replying, a replacement supervisor can wait indefinitely for the
wrong result and hold later prompts.

## Details

Review report adapter-1/l9 on 495c0e84d308b3509e13713e50c7f98fd5c8a836 (adoption integration of the turn identity from
9d189cc6041b9d610a24df721b540fe9cb79dabf)

Under crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:1054-1057 (R-AE47K) requires checking saved commands
against associated UUIDs. Trace pickup before the host acknowledgment and final result. claude/input.rs:202-210 removes
the unread link. claude/turns.rs:70-79 now validates only the active UUID's spelling and absence of a deadline.
claude/runtime.rs:405-409 compares the journal UUID to the command but skips linking it to the same open prompt once
read. checkpoint.rs:777-790 checks uniqueness, and runtime.rs:938-951 performs no further identity comparison.
turns.rs:366-389 uses the open submission UUID to close the turn. Compare it directly when a surviving write and active
submission name the same prompt, without requiring a settled turn or trimmed record to exist.

Suggested bucket: other, inconsistent checkpoint only. Confidence: confirmed validation omission by source. No evidence
that the current writer produces an inconsistency.

Possible cover: adjacent adoption group. No overlap in supplied summaries.

Proposed drop: none.
