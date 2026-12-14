# Spec manifests: moving parent-implemented report-admission rules into service/core/vendor/INTERNALS.md unrouted them from core.rs

Reviewed commit: 9341d19e04200aec635069311525e008c6272875

## TLDR

No runtime bug, but moving report-admission rules implemented in `service/core.rs` into
`service/core/vendor/INTERNALS.md` means `scripts/spec-for` no longer routes them when editing `service/core.rs`.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Moving shared/parent-implemented report-admission rules into service/core/vendor/INTERNALS.md makes them unrouted when editing service/core.rs

Reviewer record `spec-mod-core/f3` (finding, log line 17); location:
`crates/farhelm-supervisor/src/service/core/vendor/INTERNALS.md:1`.

Reviewed commit: 9341d19e04200aec635069311525e008c6272875 Suggested bucket: other (spec-routing regression in maintainer
spec tree: mirrors spec-mod-gui/l2; editing parent-owned `service/core.rs` no longer routes shared capture-claim,
pre-publication, relaunch-fencing, and persistent-hook rules that live in `service/core.rs`) Confidence: confirmed
proposed_drop: none possible_cover: none Caveats: `hosts/terminal/INTERNALS.md` was also checked for this pattern and is
clean (parent `hosts/` files outside `terminal*` do not implement or reference `R-KVE6W`..`R-4C1PW`). For `store.rs`
(`R-9KS5Z`, `R-DAA2M`, `R-ARM0G`), `store` did not route `service/core/INTERNALS.md` before `#5461` either; the new
routing loss from `#5461` hits parent-owned files in `service/core` (`service/core.rs` and siblings outside `vendor/`).
TLDR: Splitting `service/core/vendor` moved shared capture-claim, pre-publication, relaunch-pin-clearing, and Grok
persistent-hook rules out of `service/core/INTERNALS.md` into `service/core/vendor/INTERNALS.md`, even though those
rules are implemented in parent `service/core.rs` (including for non-vendor agents like Pi), so editing
`service/core.rs` no longer routes them. Details: In commit 9341d19e04200aec635069311525e008c6272875, all 35 rules under
`**Shared report admission**`, `**Codex**`, `**Grok**`, `**Muse**`, and `**OMP**` were moved from
`crates/farhelm-supervisor/src/service/core/INTERNALS.md` to
`crates/farhelm-supervisor/src/service/core/vendor/INTERNALS.md`, while
`crates/farhelm-supervisor/src/service/core/vendor/CONTRACT.md` has `No rules yet.`. Because `scripts/spec-for` routes
only `CONTRACT.md` (never `INTERNALS.md`) for `depends` edges, running
`python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/core.rs` routes the empty `vendor/CONTRACT.md` and
omits `vendor/INTERNALS.md` completely.

Several of the moved rules govern code implemented in parent-owned `crates/farhelm-supervisor/src/service/core.rs`
(outside `service/core/vendor/`):

- `R-NNE7T` (capture claim): `Supervisor::claim_capture_for_report` is defined and taken in
  `crates/farhelm-supervisor/src/service/core.rs:16665,17020,17094` (including for non-vendor integrations).
- `R-RJK57` (reports before publication wait on disk across every integration): implemented and tested in
  `service/core.rs`, explicitly covering Pi (`pi_report_before_publication_and_missing_file_refresh_the_offer`), which
  has no file in `vendor/`.
- `R-8G7M0` (final relaunch comparison fences racing reports) and `R-7YANS` (relaunch clears the Muse pin; aborted
  relaunch does not restore it): implemented in `service/core.rs` relaunch/abort paths (`service/core.rs:13909-13938`)
  and `store.rs:4997-5007,5079`.
- `R-PHNHV` (per-launch opt-in for Grok persistent hook setup): implemented in
  `service/core.rs:2531,2618,2877,3966,4016,4032,4328,4354` and tested in `service/core/tests/persistent_hooks.rs`.
- `R-GPBTV` / `R-YAMBZ` dispatch sites (`verify_codex_resume`, `verify_grok_resume`, `record_omp_launch`) are called
  from `service/core.rs:8081,8118-8119,16919-16967`.

How to verify: Run `python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/core.rs | grep vendor` and confirm
only the empty `vendor/CONTRACT.md` is listed (`vendor/INTERNALS.md` is absent).

Fix: Keep the shared and parent-implemented rules (`R-NNE7T`, `R-9KS5Z`, `R-DAA2M`, `R-ARM0G`, `R-RJK57`, `R-8G7M0`,
`R-7YANS`, `R-PHNHV`) in `crates/farhelm-supervisor/src/service/core/INTERNALS.md` (which `spec-for` automatically
routes as an ancestor for both `service/core` and `service/core/vendor`), or promote cross-module contracts relied on by
`service/core.rs` (such as `R-GPBTV` and `R-YAMBZ`'s entry contracts) into
`crates/farhelm-supervisor/src/service/core/vendor/CONTRACT.md`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-core/f3` (finding), group `spec-mod-core`, findings log line 17
