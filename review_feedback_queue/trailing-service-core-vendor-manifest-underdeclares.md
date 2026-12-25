# Spec manifest: service/core/vendor manifest under-declares implements, depends, and SHARED participation

Reviewed commit: 9341d19e04200aec635069311525e008c6272875

## TLDR

No runtime bug, but the new `service/core/vendor` spec manifest under-declares its product parts, module dependencies,
and `SHARED/running-sessions` participation after `#5461`.

Narrowed by plan `restart-finds-the-conversation`: still open are `durability-and-upgrades` in `implements`,
`crates/farhelm-proto/src/launch` in `depends`, the module as participant in `SHARED/running-sessions.md`, and the stale
summary and `INTERNALS.md` allowance count in `service/core/CONTRACT.md`. The rest below is fixed, except that R-7WX44,
R-W6C2T and R-7SHMM are still not listed.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### service/core/vendor manifest under-declares implements, depends, and SHARED/running-sessions participation after #5461 split

Reviewer record `spec-mod-core/l3` (finding, log line 6); location:
`crates/farhelm-supervisor/src/service/core/vendor/CONTRACT.md:1`.

Closing lead l3 as a confirmed finding (note: service/core/CONTRACT.md omitting service/core/vendor from exports is
intentional and correct because all functions in vendor/ are `pub(in crate::service::core)` and `exports` only exposes
child modules to outside subtrees per scripts/spec-for:4153-4172).

Reviewed commit: 9341d19e04200aec635069311525e008c6272875 Suggested bucket: other (spec-routing/manifest honesty defect
in maintainer spec tree; does not directly change runtime behavior, though future edits to vendor/*.rs will miss
governing product parts and dependencies during spec-compliance review) Confidence: confirmed proposed_drop: none
possible_cover: none Caveats: `service/core/CONTRACT.md` still retains these entries, so edits that also touch
`service/core` directly will still route them; the blind spot hits edits confined to
`crates/farhelm-supervisor/src/service/core/vendor/*.rs`, which was the exact single-file-edit path #5461 split out.
TLDR: Splitting supervisor vendor report admission into its own spec module left out several product contracts,
dependencies, and running-session compatibility rules that the vendor admission code actually implements, so future spec
reviews of changes under `service/core/vendor/` will silently miss those requirements. Details: In commit
9341d19e04200aec635069311525e008c6272875, `crates/farhelm-supervisor/src/service/core/vendor/CONTRACT.md:1-10` declares
only
`depends = ["crates/farhelm-proto","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/store"]`
and `implements = ["harness-claude","harness-codex","harness-grok","harness-muse","harness-omp","agent-integration"]`,
and `SHARED/running-sessions.md:2` was not updated to add `crates/farhelm-supervisor/src/service/core/vendor` to
`participants`.

Checking the actual Rust files under `crates/farhelm-supervisor/src/service/core/vendor/` and the rules moved into
`vendor/INTERNALS.md` shows concrete omissions (confirmed by running
`python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/core/vendor/positional.rs`, which routes none of the
items below):

1. Missing `implements` entries in `crates/farhelm-supervisor/src/service/core/vendor/CONTRACT.md:4`:
   - `harness-antigravity`: `vendor/positional.rs:67-76,209-225` defines `ANTIGRAVITY` positional report admission and
     calls `crate::agent_kind::antigravity::verifies_main_conversation` (`CONTRACT/harness-antigravity.md` R-J9N9H,
     R-4TKCD, R-3325K), and `vendor/INTERNALS.md` R-9KS5Z explicitly covers Antigravity.
   - `harness-custom`: `vendor/positional.rs:79-88` defines `CUSTOM` positional report admission
     (`CONTRACT/harness-custom.md` R-8FZZA), and `vendor/INTERNALS.md` R-9KS5Z covers custom agents.
   - `notifications-notices`: `vendor/codex.rs:51,274`, `vendor/grok.rs:69,264`, `vendor/omp.rs:24`, and
     `vendor/positional.rs:48,61,74,86` emit `ResumeWithdrawn`, `CodexPinCorrected`, `GrokPinCorrected`,
     `ReporterMismatch`, `ClaudePinCorrected`, `MusePinCorrected`, `AntigravityPinCorrected`, and `CustomPinCorrected`
     (`CONTRACT/notifications-notices.md` R-H13YT, R-VFKDN, R-EZETZ, R-7WX44, R-W6C2T, R-7SHMM), and
     `vendor/INTERNALS.md` R-TWJE2, R-GPBTV, R-X3NJF specify them.
   - `sessions-restart`: `vendor/codex.rs:14` (`verify_codex_resume`) and `vendor/grok.rs:19` (`verify_grok_resume`)
     implement Restart's pre-mutation exact-target check and withdrawal (`vendor/INTERNALS.md` R-GPBTV citing R-816JY,
     and R-WAVPT), and all four vendor files gate what Restart resumes.
   - `durability-and-upgrades`: `vendor/INTERNALS.md` owns R-DAA2M, R-BBZDZ, and R-X3NJF (upgrade preservation of stored
     pins and old-corridor ancestors).
2. Missing `depends` entries in `crates/farhelm-supervisor/src/service/core/vendor/CONTRACT.md:3`:
   - `crates/farhelm-supervisor/src/service/status` (owns `crates/farhelm-supervisor/src/service/notifications.rs`,
     imported directly in all four vendor files: `codex.rs:51-52,274-276`, `grok.rs:10,69,264`, `omp.rs:19,24-25`,
     `positional.rs:37,48-49,61-62,74-75,86-87`).
   - `crates/farhelm-proto/src/launch` (`grok.rs:70` directly references `farhelm_proto::LaunchHarness::GrokBuild`).
3. Missing `participants` entry in `SHARED/running-sessions.md:2`:
   - `crates/farhelm-supervisor/src/service/core/vendor` was split out of `crates/farhelm-supervisor/src/service/core`
     (which is a participant), but `vendor` was not added to `participants`, so edits to `vendor/*.rs` (which enforce
     cross-upgrade corridor/pin compatibility for running sessions under R-BBZDZ, R-X3NJF, R-YPM4B, R-RTTE7) no longer
     route `SHARED/running-sessions.md`.

(Minor accompanying drift: `crates/farhelm-supervisor/src/service/core/CONTRACT.md:2` summary still mentions
`per-harness stateful report admission (Codex, Grok, OMP), the shared positional admission and the process-pin judge`
and `CONTRACT.md:29-32` still cites `59 rule summaries come to 9.3 KB` for `INTERNALS.md` even though 35 of those rules
moved to `vendor/INTERNALS.md`, leaving 24 rules / 4.0 KB in `core/INTERNALS.md`.)

How to verify: Run `python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/core/vendor/positional.rs` and
observe that none of `CONTRACT/harness-antigravity.md`, `CONTRACT/harness-custom.md`,
`CONTRACT/notifications-notices.md`, `CONTRACT/sessions-restart.md`, `CONTRACT/durability-and-upgrades.md`,
`crates/farhelm-supervisor/src/service/status/CONTRACT.md`, `crates/farhelm-proto/src/launch/CONTRACT.md`, or
`SHARED/running-sessions.md` are routed.

Fix: Add the missing `implements` and `depends` entries to
`crates/farhelm-supervisor/src/service/core/vendor/CONTRACT.md`, add
`"crates/farhelm-supervisor/src/service/core/vendor"` to `SHARED/running-sessions.md` `participants`, update
`vendor/CONTRACT.md` summary to mention Antigravity and custom agents too, and update `service/core/CONTRACT.md`'s stale
summary and `INTERNALS.md` allowance count.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-core/l3` (finding), group `spec-mod-core`, findings log line 6
