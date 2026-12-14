# Spec manifest: service/core/CONTRACT.md omits agent-credentials participation and environments-credentials

Reviewed commit: 29131c18fa3f459e87945b3f2b86339b620eaeaf

## TLDR

No runtime bug, but `service/core/CONTRACT.md` still omits `environments-credentials` and `agent-credentials`
shared-contract participation, so `scripts/spec-for` does not route credential rules to `service/core.rs`.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### service/core still omits agent-credentials participation and environments-credentials after #5366

Reviewer record `spec-citations/f1` (finding, log line 1); location:
`crates/farhelm-supervisor/src/service/core/CONTRACT.md:4`.

Reviewed commit: 29131c18fa3f459e87945b3f2b86339b620eaeaf Suggested bucket: other (manifest routing gap affecting
spec-compliance review coverage rather than direct runtime vulnerability; though it creates a routing blind spot over
credential delivery rules on core.rs, no shipped security or data-loss route is established from the manifest omission
itself) Confidence: confirmed proposed_drop: none possible_cover: none Caveats:
`crates/farhelm-supervisor/src/service/core/direct_agents.rs` (owned by `direct_agent`) and `host_tabs.rs` (owned by
`service/core/host_launch`) already route to `crates/SHARED/agent-credentials.md` and
`CONTRACT/environments-credentials.md`; only `crates/farhelm-supervisor/src/service/core.rs` (owned by `service/core`)
misses both. TLDR: Changes to the supervisor's core launch-preparation and credential-file state code do not route to
the agent-credentials shared contract or the environments-credentials product rules during spec-compliance reviews,
leaving credential-handling invariants unchecked there. Details: Commit 29131c18fa3f459e87945b3f2b86339b620eaeaf (#5366)
edited both `crates/SHARED/agent-credentials.md` (adding `crates/farhelm-supervisor/src/service/core/host_launch`) and
`crates/farhelm-supervisor/src/service/core/CONTRACT.md` to close missed manifest edges including credential delivery,
yet left `crates/farhelm-supervisor/src/service/core` out of both `crates/SHARED/agent-credentials.md` (`participants`,
line 2) and `crates/farhelm-supervisor/src/service/core/CONTRACT.md` (`implements`, line 4). In
`crates/farhelm-supervisor/src/service/core.rs`, `prepare_launch` (lines 15791–15897), `with_farhelm_args` (line 15724),
and `with_farhelm_args_using` (line 3169) directly thread
`codex_endpoint: Option<&crate::recipe_credentials::CodexEndpoint>` into `{farhelm_args}` and construct `LaunchSpec`
(line 15962) with explicit invariants keeping credential tokens out of `LaunchSpec` while writing only the endpoint
descriptor (`R-ZCNA5`, `R-7TQEK`); `SupervisorState` also owns
`credential_files: super::credential_files::CredentialFileWrites` (line 5589). Because `scripts/spec-for` does not
inherit a parent module's (`service`) or dependency's (`host_launch`) `SHARED` participation or `implements`, running
`python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/core.rs` routes neither
`crates/SHARED/agent-credentials.md` nor `CONTRACT/environments-credentials.md`. How to verify: run
`python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/core.rs | rg 'agent-credentials|environments-credentials'`
and confirm zero matches. Fix: add `"crates/farhelm-supervisor/src/service/core"` to `participants` in
`crates/SHARED/agent-credentials.md` and add `"environments-credentials"` to `implements` in
`crates/farhelm-supervisor/src/service/core/CONTRACT.md`, then run `python3 -B scripts/spec-for check`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-citations/f1` (finding), group `spec-citations`, findings log line 1
