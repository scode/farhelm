# The ten-second stop test sends a warning instead of a host refusal

Reviewed commit: b2f2c196c82cd9383719f259a579525e9f4e45fa

## TLDR

The test could miss a regression where a rejected stop makes recovery advice disappear.

## Details

Review lifecycle-4/f1 at b2f2c196c82cd9383719f259a579525e9f4e45fa

The test at crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs:581-615 claims a host refusal leaves the stop
clock running. It injects NoticeKind::Warning via tests.rs:32581-32586. At range end
crates/farhelm-supervisor/src/service/direct_stream.rs:168,765 and R-HCKBW in direct_agent/CONTRACT.md:2750-2756 use
InputRefused for a refused stop. GUI direct_agent/view.rs:3800-3814 handles that variant separately. Narrowed after
checking downstream refusals. A Codex interrupt rejection does produce Warning
(crates/farhelm-supervisor/src/direct_agent/codex.rs:689 and codex/input.rs:1002-1008), so that path is meaningful. The
claimed host intake refusal instead maps Stop to Other at service/direct_stream.rs:138-141.
tests/action_notes.rs:1272-1294 checks its note after reconnect, not the warning clock. Exercise InputRefused as well
and check Stopping before another press as well as the original ten-second boundary. Confirmed the mismatch predates the
test. At b2f2c196 direct_stream.rs:161 already used InputRefused.

Suggested bucket: other, a coverage gap only. Confidence: confirmed by source for the range end.

Possible coverage: none
