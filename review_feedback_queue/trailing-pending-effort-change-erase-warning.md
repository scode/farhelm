# A pending effort change can erase the warning for a model change lost during a turn

Reviewed commit: 4309f9fe728ab3f4ca55b5c1beb5fa89b86fc35b

## TLDR

After reconnecting during a turn, the user may lose the warning that their model switch never arrived just because a
different setting is still waiting for a reply.

## Details

Review chat-5/l6 at 4309f9fe728ab3f4ca55b5c1beb5fa89b86fc35b

Static trace. A dropped model change with no previous wait is shown at reconnect during a turn. Sending effort then
preserves it at crates/gui/farhelm-gui/src/direct_agent/action_notes.rs:165–191. The ACP host accepts effort during the
turn (crates/farhelm-supervisor/src/direct_agent/acp.rs:5915–5937) and shows only the newest setting ID at turn end
(:6555–6579, R-ZE9PQ). With no idle observation yet, action_notes.rs:457–482 treats that generic wait as evidence for
both commands, hides both and then discards them on completion even if the model never changed. R-A70GF at
direct_agent/CONTRACT.md:317–321 limits dismissal to the same setting. Compare direct_agent/tests/action_notes.rs:956,
which only covers idle reconnect, to :792, which has no competing send. Preserve ambiguous warnings until specific
evidence arrives or carry option identity with pending state. Synthesis checked event ordering. view.rs:3793–3800,4040
treats TurnFinished as between turns so it cannot rule out the lost wait before PendingChanged. The effort input reaches
both tracking and dispatch at :6582–6608. acp.rs:7445–7473 maps model and thought_level separately. The aggregate
reporting rule is R-ZE9PQ.

Suggested bucket: other, an inaccurate status after a narrow ordering of changes. No work loss established. Confidence:
confirmed by source for ACP offering both settings.

Possible coverage: R-ZE9PQ specifies aggregate reporting but does not authorize cross-setting dismissal.
