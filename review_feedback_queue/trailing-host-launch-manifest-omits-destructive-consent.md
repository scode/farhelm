# Spec manifest: host_launch/CONTRACT.md omits destructive-consent from implements

Reviewed commit: cc5d9be4e8b9e642494d9a4cebe46af75eee8eb5

## TLDR

No shipped behavior is wrong today, but `host_launch/CONTRACT.md` omits `destructive-consent` from its manifest
`implements` list even though it owns rule `R-BB0YW`, so `scripts/spec-for` misses that routing link.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### host_launch/CONTRACT.md omits destructive-consent from implements despite owning R-BB0YW

Reviewer record `agent-run-reap/f2` (finding, log line 6); location:
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:4`.

Reviewed commit: cc5d9be4e8b9e642494d9a4cebe46af75eee8eb5 Suggested bucket: other (spec-routing / manifest-honesty gap;
no direct runtime bug, though under-declared implements prevents spec-for from routing CONTRACT/destructive-consent.md
for host_launch-only edits). Confidence: confirmed (verified by reading host_launch/CONTRACT.md:4,
CONTRACT/destructive-consent.md:142-145, and running
`python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`). proposed_drop: none
possible_cover: none Caveats: Pre-existing omission in host_launch/CONTRACT.md that cc5d9be4 touched when expanding
R-BB0YW to direct-agent Restarts; when edits also touch service/core or direct_agent, those modules do route
CONTRACT/destructive-consent.md, but edits confined to host_launch/ (e.g., host_restart.rs or host_launch/CONTRACT.md)
do not. TLDR: The specification manifest for the supervisor's host-launch module does not declare that it implements the
destructive-consent contract, so automated spec routing misses the destructive-consent rules when changes touch only
that module. Details: In crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md (line 4 at
cc5d9be4e8b9e642494d9a4cebe46af75eee8eb5 and ed4d8a9e425a8ac22f1a643d9286606d8dddab8b), the `implements` array lists
`sessions-restart`, `process-cleanup`, `direct-agents`, etc., but omits `destructive-consent`. Yet this module's
`R-BB0YW` (expanded in cc5d9be4 to cover direct-agent Restart consent rechecks at lines 446-453) directly governs the
Restart consent recheck after settling earlier launches, and `CONTRACT/destructive-consent.md` `R-SBZ3E` (lines 142-145)
explicitly cites `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, `R-BB0YW` for what a late consent
refusal leaves behind. Running
`python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` routes
`CONTRACT/sessions-restart.md` but does not route `CONTRACT/destructive-consent.md`. Under
`.agents/spec-compliance-review.md` ('Manifest honesty'), an under-declared `implements` entry quietly lightens the
module's obligations and should be reported even when the change itself complies. How to verify: Run
`python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` and observe
`CONTRACT/destructive-consent.md` is absent from the routed set. Fix: Add `"destructive-consent"` to `implements` (or
`implements_rules` for `R-9BG71`/`R-SBZ3E`) in `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` and
run `python3 -B scripts/spec-for check`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `agent-run-reap/f2` (finding), group `agent-run-reap`, findings log line 6
