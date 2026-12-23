# Three module manifests omit new Grok Restart and no-tabs Delete consent routing

Reviewed commit: fca597bcf592c2bdb32b49cc7ac4c7c090312381

## TLDR

No shipped behavior is wrong today, but three module manifests omit product parts and dependencies introduced in
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381`, so `scripts/spec-for` does not
route those rules to future changes: the helm session-list manifest omits `harness-grok`, `sessions-restart`, and
`crates/farhelm-proto/src/launch` after adding `R-BW23J`, and the supervisor terminal-host and re-adoption manifests
omit `sessions-delete` (and `hosts/CONTRACT.md` also `destructive-consent`) after adding no-tabs Delete rules to
`R-NNGTQ` and `R-6EKEX`.

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Rebase note: this originally extended `trailing-module-manifests-under-declare.md`, which #5366 (`29131c18f`) closed on
`main` after `fca597bc`. On `main` after #5366, `crates/farhelm-helm/src/session_list/CONTRACT.md`,
`crates/farhelm-supervisor/src/hosts/CONTRACT.md` (and the newly split
`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`), and
`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md` still omit these parts and dependency.

Narrowed 2026-12-22: `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md` (where `R-NNGTQ` now lives) and
`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md` now carry `implements_rules = ["R-9BG71"]`, which
settles their `destructive-consent` part. `sessions-delete` is still missing from both, and everything else here stands.

### session_list/CONTRACT.md omits harness-grok, sessions-restart, and crates/farhelm-proto/src/launch after adding R-BW23J

Reviewer record `grok-core/l1` (finding, log line 5); location: `crates/farhelm-helm/src/session_list/CONTRACT.md:3-4`.

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a Suggested bucket: other Confidence: confirmed Proposed drop:
none Possible cover: none TLDR: The session-list module's spec manifest does not declare its new Grok
restart-compatibility promise or its dependency on the launch contract, so spec routing for `harness-grok` and
`sessions-restart` misses rule R-BW23J. Details: Commit 65877eaec9 added rule R-BW23J
(`crates/farhelm-helm/src/session_list/CONTRACT.md:130-131`, `381-387`), which specifies that cached rows offering
Resume whose stored launch fails its restart-compatibility check (old Grok, citing R-RQBTB) are served as
`not_captured`. However, the TOML front matter of `crates/farhelm-helm/src/session_list/CONTRACT.md:3-4` was not
updated:

- `implements` does not include `harness-grok` or `sessions-restart`.
- `depends` does not include `crates/farhelm-proto/src/launch` (which owns
  `SessionLaunch::restart_compatibility_refusal`). Running `scripts/spec-for --part harness-grok` omits
  `crates/farhelm-helm/src/session_list/CONTRACT.md` entirely, hiding R-BW23J from future Grok or Restart
  spec-compliance reviews. Verification: Run `scripts/spec-for --part harness-grok` and confirm
  `crates/farhelm-helm/src/session_list/CONTRACT.md` is not listed. Fix: Add `"harness-grok"` and `"sessions-restart"`
  to `implements` and `"crates/farhelm-proto/src/launch"` to `depends` in
  `crates/farhelm-helm/src/session_list/CONTRACT.md`, then verify with `python3 -B scripts/spec-for check`.

### Manifest honesty gap: hosts/CONTRACT.md and host_handover/CONTRACT.md omit destructive-consent and sessions-delete from implements despite owning R-NNGTQ and R-6EKEX no-tabs Delete rules

Reviewer record `tab-protect/f3` (finding, log line 5); location: `crates/farhelm-supervisor/src/hosts/CONTRACT.md:4`.

Reviewed commit: 09e33b77ce0d6223e95b51a95810c531dcdc192e Suggested bucket: other (spec-tree routing / manifest honesty
issue; no direct user-visible runtime bug on its own, though it hides destructive-consent and sessions-delete rules from
future reviews touching only hosts/ or host_handover/) Confidence: confirmed Proposed drop: none Possible cover: none
TLDR: Two supervisor specification manifests omit the destructive-consent and session-deletion product areas even though
this change added no-tabs deletion consent rules to both files, so future automated spec routing for edits to
terminal-host or re-adoption code will miss those product contracts. Details:

- In `09e33b77ce`, both `crates/farhelm-supervisor/src/hosts/CONTRACT.md` (`R-NNGTQ`, lines 848-857) and
  `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md` (`R-6EKEX`, lines 138-141) were expanded with
  explicit `DeleteGuard::NoTabs` consent and teardown obligations, and code in both modules
  (`crates/farhelm-supervisor/src/hosts/terminal.rs::unavailable_again`,
  `crates/farhelm-supervisor/src/service/core/host_handover.rs::install_readopted`) directly governs whether Delete's
  destructive-consent (`R-9BG71`) and teardown (`R-FYA95`) promises hold (as demonstrated by `f1` and `f2`).
- However, neither manifest declares `destructive-consent` or `sessions-delete` in `implements`:
  - `crates/farhelm-supervisor/src/hosts/CONTRACT.md:4`:
    `implements = ["terminal-core","terminal-tabs","session-status-row","durability-and-upgrades","install-local","session-creation","process-cleanup","host-operation-waits","hosts-provisioning","direct-agents"]`
  - `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:4`:
    `implements = ["durability-and-upgrades","terminal-core","terminal-tabs"]`
- Verified by running
  `python3 -B scripts/spec-for crates/farhelm-supervisor/src/hosts/terminal.rs crates/farhelm-supervisor/src/service/core/host_handover.rs`
  at `fca597bcf592c2bdb32b49cc7ac4c7c090312381`: neither `CONTRACT/destructive-consent.md` nor
  `CONTRACT/sessions-delete.md` is routed.
- Fix: Add `"destructive-consent"` and `"sessions-delete"` to `implements` in
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md`, and `"sessions-delete"` in
  `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md` and
  `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, then run `python3 -B scripts/spec-for check`.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `grok-core/l1` (finding), group `grok-core`, findings log line 5
- `tab-protect/f3` (finding), group `tab-protect`, findings log line 5
