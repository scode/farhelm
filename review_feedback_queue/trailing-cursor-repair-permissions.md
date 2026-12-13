# Repair can retain Cursor’s default YOLO as an explicit choice for Codex

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

Repairing a template can carry Cursor’s default YOLO into Codex as an explicit choice. The launch still asks for
confirmation where required.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `retire/r20`, log line 56, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location —
`crates/gui/farhelm-gui/src/templates/editor/rows.rs:439-445; crates/farhelm-helm/src/agent_requests.rs:3992-4010`

TLDR: A template saved with explicit YOLO for Cursor can keep YOLO when repaired for an agent that normally starts
Guarded. A successful user launch can then remember YOLO across the helm. This differs from switching agents in the
launcher. Source at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. At parent c3b1e7ee64164d7b5623c8398a287f16d0028aae GUI
templates/fields.rs:370-382 and proto launch.rs:723-726 offered explicit YOLO separately from a reset. In the changed
editor only the agent/registration change at rows.rs:439-445. templates/fields.rs:301-310,385-402 accepts explicit YOLO
on Codex. An agent edit also retains an omitted permission field at helm agent_requests.rs:3992-4010 and shows the
resulting permission at GUI approvals/model.rs:841-847. Proto launcher.rs:170-177 clears the old default on a launcher
switch, but :1153-1164 then applies a saved template’s explicit choice. Proto launch.rs:537-552 makes YOLO Cursor’s
default and Guarded Codex’s. Helm launches.rs:608-612,713-716 adds Codex’s YOLO option. Helm store.rs:235-239,309-318
remembers this nondefault permission on successful explicit user admission. Basis:
CONTRACT/launch-agent-options.md:81,381-385 R-8RFZD “Replacing a harness clears incompatible choices and a permission
equal to the previous harness’s default.” R-RMC2Y :413-420 explains why a default must not become another harness’s
preselection. Caveats: scope ambiguity.

R-05AM3 crates/farhelm-proto/src/launch/CONTRACT.md:276-279 specifically concerns the launcher. Template editor
retention predates retirement, now part of the repair route. Agent template edits must keep unspecified fields per
R-FVC4K/R-WVMVV CONTRACT/agent-cli-launch.md:114-116,452-468. Explicit YOLO remains visible and requires saving. No
bypass of host confirmation (helm yolo_guard.rs:43-69) or loss established. This is a rule-scope and repair
inconsistency, not a finding of unapproved execution.

Check the explicit case alongside GUI templates/editor_tests.rs:602-651 which covers null reset only. Require a new
permission choice on repair for an old explicit default, or clarify that R-8RFZD applies to launch drafts only.

Bucket other.

Confidence confirmed source behavior, ambiguous product intent.

possible_cover: extend picker/p15 with this default-mode case under R-8RFZD. Custom does not enter permission memory, so
this has a distinct consequence. proposed_drop: no. Source only. Checked the storage premise. Editor edit merely syncs
inputs (templates/editor.rs:477-489) and save writes the entire draft (:728-745,764-781). No clearing occurs for an
otherwise compatible explicit YOLO. GUI templates/apply.rs:618-629 and launcher/draft.rs:955-961 set the template’s
permission as explicit. launcher/request.rs:500-519,711 sends it. Helm sessions.rs:1883,2021-2030,2161-2216 records that
selection for an ordinary successful user create on a current identified host. CONTRACT/templates.md:32-33,46-47
R-DSP39/R-SAH4H requires applying template fields as explicit choices after agent selection. GUI
templates/INTERNALS.md:482-488 R-4XYRN treats the permission as a direct choice, so a banner is not expected. The
discrepancy is confined to the definition repair and wording of R-8RFZD, not later launch, memory or escalation policy.
R-1V9GY/R-72V1B :536-552 and templates/fields_tests.rs:221-241 preserve explicit permissions on a single agent but do
not explicitly settle a cross-agent edit. Historical spec-lore/frozen/SPEC.md:1208-1219 ties the corresponding paragraph
to the launcher. Treat as a scope clarification if that narrower intent controls. Picker/p21 does not involve editing a
saved definition. It applies an agent-only template to a Cursor launch draft. At GUI templates/apply.rs:530-546 the
draft changes harness through launcher/draft.rs:783-785,874-883,1007-1015,1032-1052. Proto launcher.rs:173-178,257
clears Cursor's default, and with permissions absent apply.rs:618-629 does not set anything afterward. R20 requires a
template definition with explicit YOLO retained through editor/rows.rs:439-445 or helm agent_requests.rs:3992-4010. On
subsequent application :618-629 then actively sets that field. Omitted or null permission on that definition does not
establish r20.

## Triage note (Grok (old))

The `grok-build` plan (#5306) routed retired Grok (old) sessions and templates through the same retired-agent handling
as Cursor. During triage, check whether this finding applies to Grok (old) as well and widen the outcome if so.
