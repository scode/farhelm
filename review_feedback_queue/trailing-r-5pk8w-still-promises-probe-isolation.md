# R-5PK8W summary still promises automatic updates cannot starve probes after #5512 narrowed R-WWEPC

Reviewed commit: 7155e54913da414ce08569ea64155ad4d7c343ee

## TLDR

The provisioning module specification's summary for R-5PK8W promises that background automatic updates cannot starve
interactive host probes, even though automatic updates' planning probes still share the same four-slot probe pool as
interactive probes.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### R-5PK8W summary still promises automatic updates cannot starve probes after #5512 narrowed R-WWEPC

Reviewer record `host-provisioning-core/f1` (finding, log line 1); location:
`crates/farhelm-helm/src/provisioning/CONTRACT.md:291-295`.

Reviewed commit: 7155e54913da414ce08569ea64155ad4d7c343ee, 25bf9c094414aa2ec6cbc82e70873a92c621cb2e Suggested bucket:
other Confidence: confirmed proposed_drop: none possible_cover: none TLDR: The provisioning module specification's
summary for R-5PK8W promises that background automatic updates cannot starve interactive host probes, even though
automatic updates' planning probes still share the same four-slot probe pool as interactive probes. Details: At
eb65f30ac97ace103892d916d4adaabb1ef9858b, commit 25bf9c094414aa2ec6cbc82e70873a92c621cb2e (#5512) tightened
CONTRACT/host-operation-waits.md:29 (`R-WWEPC`) from "interactive provisioning" to "interactive provisioning runs"
because automatic updates still share the 4-slot planning pool (`MAX_CONCURRENT_PLANS = 4`,
crates/farhelm-helm/src/provisioning/service.rs:85). However, crates/farhelm-helm/src/provisioning/CONTRACT.md:291-295
(`R-5PK8W`, added by 7155e54913da414ce08569ea64155ad4d7c343ee) was left unchanged and its summary still states: "so
automatic updates cannot starve interactive setups, manual updates, uninstalls, probes or environment session launches".
Meanwhile, `R-5PK8W`'s own detail section (crates/farhelm-helm/src/provisioning/CONTRACT.md:644-656) covers only run
slots and makes no probe-isolation promise, and in code both `automatic::scan`
(`crates/farhelm-helm/src/provisioning/automatic.rs:261`, `plan_update_guarded`) and `begin_sign_in`'s spawned
continuations (`automatic.rs:355`, `plan_update`) acquire `self.plan_slots`. If four automatic replanning probes (e.g.,
answered sign-in continuations plus a scan probe) stall on slow hosts, they occupy all four `plan_slots` and delay
interactive host probes. This is a summary-vs-detail and summary-vs-code defect (spec-compliance-review.md, "Spec
edits"): a reader following the summary line would assume automatic updates cannot delay interactive probes. Fix: remove
"probes" from R-5PK8W's summary line at crates/farhelm-helm/src/provisioning/CONTRACT.md:293 (e.g., "so automatic
updates cannot starve interactive setups, manual updates, uninstalls or environment session launches"), matching R-WWEPC
and R-5PK8W's detail section.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `host-provisioning-core/f1` (finding), group `host-provisioning-core`, findings log line 1
