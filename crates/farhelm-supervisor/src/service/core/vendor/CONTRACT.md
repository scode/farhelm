+++
summary = "Per-harness conversation report admission (Claude, Codex, Grok, Muse, Antigravity, OMP, custom agents) and the shared positional corridor and process-pin judge."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/store"]
implements = ["harness-claude","harness-codex","harness-grok","harness-muse","harness-omp","harness-antigravity","harness-custom","agent-integration","sessions-restart"]
implements_rules = ["R-H13YT","R-VFKDN","R-EZETZ"]

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "the per-harness report-admission rule summaries exceed the 3.0 KB summary cap for a module INTERNALS"
+++

# Vendor report admission: contract

Per-harness conversation report admission lives under `crates/farhelm-supervisor/src/service/core/vendor/`. Its
lifecycle-verb contracts live in the parent `crates/farhelm-supervisor/src/service/core/CONTRACT.md`; the per-harness
admission invariants live in this module's `INTERNALS.md`, the shared ones in the parent's, in
`crates/farhelm-supervisor/src/service/capture` and, for report pins, in `../../../store/CONTRACT.md`.

## Summary

- R-GPBTV: Restart verifies the Codex file or Grok's required records once before mutating. Missing withdraws (notifying
  only if its CAS wins), inconsistent withdraws silently, an I/O error refuses.

## Rules

### R-GPBTV: The Codex check at Restart

Beyond R-816JY (the outcomes of Restart's exact-target check): Restart verifies once, before any launch mutation. A
missing file persists withdrawal through the exact-locator and generation CAS and notifies only when that write wins.
Inconsistent metadata withdraws without a notification. An OS read error refuses with a retry message without changing
the binding. Grok uses the same verdict policy for its exact records.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_app_server_transcripts_are_admitted_and_pass_restarts_check,
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume,
review
