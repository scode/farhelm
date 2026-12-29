# Early tunnel expiry can leave Enter confirming Discard and quit through the underlying container

Reviewed commit: b721e68bcc91dd667bd4f5771624acc1a4d66727

## TLDR

If a tunnel request disappears right after its warning opens, a fresh Enter can confirm the underlying destructive
question instead of cancelling it.

## Details

Review agent-6/l3 at b721e68bcc91dd667bd4f5771624acc1a4d66727

Under crates/gui/farhelm-gui/src, start with a fully shown centered Quit question tabbed to Discard and quit
(desktop/quit.rs:136-159,228-250), with unfinished messages still at risk. This concrete example strengthens the
original Delete analysis. Click Tunnel and open, leaving focus off the card. approvals/tunnel.rs:126-144,170-175 opens a
warning with a watched subject. layers.rs:1572-74 and focus.rs:2559-2578 focus its fresh start handle immediately and
clear on_card. layers.rs:605-610,1681-1687 can close before the next draw. The old frame cannot show that start inside
the new container (focus.rs:1217-1221), but it still has a live focus handle during close. Thus layers.rs:1901-1912
bypasses 1955-1969 and never marks card_return. Ordinary loss recovery (focus.rs:871-879,2824-2829,3045-3054) finds the
last recorded focused button still inside Quit, so closest_control returns None (1895-1903) and focus lands on its
container. Enter there confirms (layers.rs:3066-3068, prompt.rs:2151-2157). R-DK175/R-EN4P4 require Cancel even at
expiry. Trace the order before the helper settles the warning in approvals/region_tests.rs:2626-2697. Retain the opening
focus identity until first draw and recognize its closure even without drawn containment, preserving genuine user moves
away. Synthesis against #7181: expiry is before the first presentation of the warning itself. The gate at layers.rs:1911
bypasses both Safe and CardWarning. The fresh key is after recovery, without a bulk selection or changing discard mark.
Agent-7 l3 instead requires Enter before presentation of the uncovered page following a shown warning.

Suggested bucket: highest for discarding the only copies of unconfirmed messages (desktop/quit.rs:171). Confidence:
likely, depends on delivery of a withdrawal before the first paint and GPUI loss notification, inferred from source
only. focus_tests.rs:596-598 explicitly documents the loss report when the prior frame drew focus.
layers_tests.rs:7155-7163 documents that the undrawn start is outside every drawn layer.

Possible coverage: R-RW94D accepts a pending move surviving an early close, not unsafe focus recovery.
