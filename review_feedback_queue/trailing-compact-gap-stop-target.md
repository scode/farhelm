# A gap hiding the start of a running turn leaves neither Stop target usable

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After losing the start of a turn during Compact, Farhelm can recover that Codex is working but give the user no way to
interrupt that work from the editor.

## Details

Review report compact-4/l6 on 9c64ae4ae46eb0f29201e6f0fb80e9ca4f900424

All paths relative to crates/farhelm-supervisor/src/direct_agent/. Trace a gap before turn/started through
codex/compact.rs:206-230. recover_item stays false. A running latest turn and active root at codex/recovery.rs:510-539
call turn_started, but finish_recovery at :568-574 leaves Compact running. codex/input.rs:562 and codex.rs:1784-1793
suppress the reconstructed turn. codex/compact.rs:238-240 requires an item that recovery cannot install, and :503-512
rejects later starts as ambiguous. The desktop prioritizes Compact
(crates/gui/farhelm-gui/src/direct_agent/view.rs:2182-2190). Preserve the ban on interrupting unidentified work via
Compact, but expose the recovered turn under its own explicit Stop target and mark the operation uncertain when safe.
Contrast codex/tests/compact.rs:497-556, which covers idle or already observed starts.

Suggested bucket: high, persistent loss of the editor interrupt during potentially lengthy work

Confidence: confirmed by source when history identifies the running turn after a missing start

Possible cover: R-BED4Q bars misdirected Stop, R-2G0T3 and R-KYVNC retain controls

Proposed drop: none
