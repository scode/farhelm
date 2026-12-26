+++
summary = "Per-harness conversation report admission (Claude, Codex, Grok, Muse, Antigravity, OMP, custom agents) and the shared positional corridor and process-pin judge."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/store"]
implements = ["harness-claude","harness-codex","harness-grok","harness-muse","harness-omp","harness-antigravity","harness-custom","agent-integration","sessions-restart"]
implements_rules = ["R-H13YT","R-VFKDN","R-EZETZ"]

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "33 report-admission rule summaries exceed the 3.0 KB summary cap for a module INTERNALS"
+++

# Vendor report admission: contract

Per-harness conversation report admission lives under `crates/farhelm-supervisor/src/service/core/vendor/`. Its
lifecycle-verb contracts live in the parent `crates/farhelm-supervisor/src/service/core/CONTRACT.md`; the admission
invariants live in this module's `INTERNALS.md`.

## Summary

No rules yet.
