# An earlier host can displace the newer unsaved chat after interrupted adoption and an ambiguous named restart

Reviewed commit: 7ed2e742425434ed5f4afe4b07cfb2f18b84060e

## TLDR

After overlapping recovery failures a plain restart might resume an older chat without offering a choice.

## Details

Review chat-3/l3 at 7ed2e742425434ed5f4afe4b07cfb2f18b84060e

Static analysis in crates/farhelm-supervisor/src/service/core/direct_agents.rs. A private adoption lost before
publication can leave a newer B on an unconfirmed launch with saved A (direct_agent/runtime.rs:6445 relative to
supervisor src). A named C attempt can read an earlier surviving A with history (3007–3078), keep it through sweep
(3312), then fail ambiguously without a runtime (4740–4771,5122). The entry inherits B (service/core.rs:3931–3950). The
next plain attempt saves its refusal for later (4231–4244), reads A again (4315–4340) and discards the refusal because A
has an ID (4346). Checked confirmation failure and old host cleanup (4777–4819,4865–4881), recovery (2635–2736) and
startup handover. keep the generation with the fallback and require a newer report to supersede it.

Suggested bucket: high, silent return to older work without proof of destruction. Confidence: likely from source under
multiple failures.

Possible coverage: R-BQ832, R-BPTZ2.

Revision: the launch and reload paths permit the missing coexistence. In supervisor
src/service/core/direct_agents.rs:2166 the runtime starts before confirmation (4777) and before A is ended (4865). A
supervisor interruption there leaves both hosts. Even if B did not open yet,
service/core.rs:8118–8149,8428–8454,8597–8606 adopts B despite a failed transition_many. core/host_handover.rs:1477–1481
does not end A for an unconfirmed AgentHost row. B can open and checkpoint independently of saving the session capture.
For private adoption without any previous publication in this supervisor, B must have opened under the preceding
supervisor (e.g. slow failed confirmation at 4815–4820, interruption before ending A), with checkpoint or opening answer
in its journal. After interrupted adoption and B's host loss, a named attempt can retain A. A failed spawn with
inconclusive sweep (4592–4600,4740–4771) can publish without a runtime. A subsequent read of A overrides the inherited
refusal. This requires transient storage/host failure, no test seam or assumption that ordinary successful confirmation
leaves an empty address.

Possible overlap with CONTRACT/durability-and-upgrades.md — R-XJFA6: Single ordinary failures. The wrong conversation is
a named consequence under precisely timed interruption or coincident independent faults. The reported sequential
adoption, host and launch failures may exceed that narrow trigger.
