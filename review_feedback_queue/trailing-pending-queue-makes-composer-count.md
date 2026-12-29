# A pending Queue makes the composer count the first immediate steer against queue space

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

On a slow connection the editor can refuse another message as too large or too many even though the host has room.

## Details

Review codex-4/l6 at 88d4fd3346988017f7e2ef337539e8392c5fb834

In crates/gui/farhelm-gui/src/direct_agent/view.rs:4620-4654 the first steer passes explicit Queue sends by ignoring
those in its index. At 4691-4728 the same calculation for prior sends enumerates all sending entries, so Queue followed
by steer before either answer makes both count as waiting. For three roughly 45 KiB messages (Queue, steer, Queue) the
third is refused at 4947 although only two would queue
(crates/farhelm-supervisor/src/direct_agent/codex/input.rs:370-400, R-ACCKR). Use the same non-Queue index for both
calculations while counting queued entries against capacity. Verify via the two iterator chains.

Suggested bucket: other. Transient refusal with draft retained. Confidence: confirmed from source.

Possible coverage: codex-5 may cover GUI caller.

### Related report from codex-5/f1

A rapid Queue, Enter, Queue sequence can show a full queue even with one slot left.

Review codex-5/f1 at 88d4fd3346988017f7e2ef337539e8392c5fb834

At crates/gui/farhelm-gui/src/direct_agent/view.rs:4620-55 the first steer passes all explicit Queue sends. But at
4690-4710 the next queue estimate numbers every pending send, so that same steer has index one and consumes a slot and
bytes. Trace an active steerable turn without blocking forms or other submissions, two slots free, and both earlier
sends still in flight. The supervisor permits the steer past queued starts
(crates/farhelm-supervisor/src/direct_agent/codex/input.rs:389-421). Advance the index only for non-Queue entries while
still charging queued starts their own space. Additional site: crates/gui/farhelm-gui/src/direct_agent/view.rs:5166-87
also enumerates before skipping Queue. With Queue then two defaults pending, starting() picks the newest default instead
of the first immediate one for Ctrl+C (CONTRACT/direct-agents.md:854-859). Both generally name the same open turn via
IfWaiting, so this is not a separate confirmed failure to interrupt. Admission itself runs at view.rs:4943-55 and the
host bypass at codex/input.rs:370-381.

Suggested bucket: other, temporary false refusal with the draft intact. Confidence: confirmed by source.

Possible coverage: codex-4 l6, same issue.

### Related report from codex-13/f1

Another message can be rejected locally while there is room on the host.

Review codex-13/f1 at 88d4fd3346988017f7e2ef337539e8392c5fb834

Compare view.rs:4620-4654 excluding explicit Queue from the pending index with 4691-4727 enumerating every pending entry
for the next send at 4947. A first steer following a pending Queue now occupies index one, so both consume capacity in
the estimate. The host dispatches this steer past a waiting start in
crates/farhelm-supervisor/src/direct_agent/codex/input.rs:370-400. Count Queue bytes but advance the index only for
default submissions. R-ATSYP sets 16 messages and 128 KiB.

Suggested bucket: other, transient refusal preserves draft. Confidence: confirmed by static source.

Possible coverage: codex-4 l6, same issue.

### Related report from codex-16/f2

A third message can be refused even though the host has space.

Review codex-16/f2 at 88d4fd3346988017f7e2ef337539e8392c5fb834

In crates/gui/farhelm-gui/src/direct_agent/view.rs:4620-4654 the active turn's first default send skips explicit Queue
in its index. At 4691-4728 prior entries instead use the index among all sends. Trace Queue, steer, Queue before
replies. Only the two Queues wait under crates/farhelm-supervisor/src/direct_agent/codex/input.rs:370-400. Count bytes
for queued messages but advance the immediate-send index only for default sends. This miscount precedes acceptance and
is distinct from codex-4 l3 after Stop.

Suggested bucket: other, transient or recoverable. Confidence: confirmed by static source only.

Possible coverage: codex-4 l6 (same issue, consolidate)
