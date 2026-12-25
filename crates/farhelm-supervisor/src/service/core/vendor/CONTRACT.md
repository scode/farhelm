+++
summary = "Per-harness conversation report admission (Claude, Codex, Grok, Muse, Antigravity, OMP, custom agents) and the shared positional corridor and process-pin judge."
depends = ["crates/farhelm-proto","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/store"]
implements = ["harness-claude","harness-codex","harness-grok","harness-muse","harness-omp","harness-antigravity","harness-custom","agent-integration","sessions-restart"]
implements_rules = ["R-H13YT","R-VFKDN","R-EZETZ"]

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "when a failed read keeps or withdraws Grok's Restart offer (R-WAVPT), with its enforcing tests, took the file past 20.0 KB, to about 20.6 KB; splitting it needs a submodule per harness, left for spec maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "34 report-admission rule summaries exceed the 3.0 KB summary cap for a module INTERNALS"
+++

# Vendor report admission: contract

Per-harness conversation report admission lives under `crates/farhelm-supervisor/src/service/core/vendor/`. Its
lifecycle-verb contracts live in the parent `crates/farhelm-supervisor/src/service/core/CONTRACT.md`; the admission
invariants live in this module's `INTERNALS.md`.

## Summary

No rules yet.
