# Trailing code review checkpoint

Last reviewed commit: `2698b7e7f6220b0c295c14e140a5323af50df4fc`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through 2698b7e7

The review covers `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc`. Of 50 commits (0
merge commits), 13 touched product code, tests, executable maintainer tooling, website build config, or the module spec
tree (`#5877`, `#5878`, `#5879`, `#5880`, `#5881`, `#5884`, `#5886`, `#5887`, `#5888`, `#5890`, `#5892`, `#5893`,
`#5894`). The other 37 touched only excluded material. The inventory classifies all 421 per-commit paths. The 273 in
scope (206 product code and tests, 62 spec tree, 4 maintainer tooling, 1 website build config; 0 binary patches) are
preserved as per-commit patches (27,764 raw diff lines / 1,363,713 bytes; 27,778 lines / 1,365,318 bytes with 14 commit
headers across 8 groups). The 148 excluded paths are plans and reports (64), ordinary user-facing docs (23), historical
records (17), TODO records (10), release prose (10), docs refresh notes (8), review feedback queue and bookkeeping (6),
frozen visual design mockup files (5), effort briefs (3), agent instructions (1), and docs-refresh checkpoint
bookkeeping (1).

All 27,778 mandatory patch lines (1,365,318 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets, and zero unfinished calls. Two groups reported harmless `unrecognized` audit records
(`agy_envelope:run_command` (1) and `step_update:checkpoint` (1) on `direct-agent-turn-layout`, and
`step_update:checkpoint` (1) on `env-create-consent`) that carried no missed reads. Each Antigravity CLI (`agy -p`)
session used `gemini-4-neon` at high effort. All 24 turns completed across 8 disjoint functional groups. Every group
synthesized on turn 2 with cross-group reconciliation where interfaces existed (reconciling `recipe-deletion-cleanup/c5`
into `recipe-build-move/f1`, `exclude_registration()` / `add_confirmations` lock ordering across `recipe-build-move`,
`recipe-deletion-cleanup`, and `env-create-consent`, `RecipePlaceView` vs `CreationProposal.unavailable_reason` across
`recipe-place-readiness` and `env-create-consent`, `RecipeState::source_refusal` with `size: None` across
`recipe-sandbox-sizing` and `env-create-consent`, and `voice::overlay` contrast/height budgets across
`direct-agent-turn-layout` and `voice-claude-and-docs-tooling`; `direct-agent-turn-layout` surfaced `l11` during turn 2
synthesis), and all 8 groups returned an explicit empty discovery pass on turn 3. The search counts list newly verified
findings per discovery pass. No open leads, unread ranges, or pending cross-group inputs remained, and the run ended
quiescent. These are source and contract checks only.

| Group                                                                                                                      | Patch lines | `agy` session                        | Turns | New per search |
| -------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| voice-claude-and-docs-tooling — voice cancel hint, Claude 5.6 models, docs-shots tooling (#5877, #5886, #5894)             |        3251 | f8edcf9b-9b9f-416b-9595-630f7d9156e9 |     3 | 0              |
| direct-agent-turn-layout — direct-agent goldens, ACP updates, transcript & turn status (#5884, #5887, #5888, #5890, #5893) |        4278 | 78ed2245-c2de-48b8-b0dd-e23969411d2e |     3 | 0              |
| sandbox-idle-auto-suspend — idle sandbox suspend with jobs in extra shell tabs (#5879)                                     |        1530 | 13cba432-630a-4093-a1d7-19f050ebb1da |     3 | 0              |
| recipe-build-move — provider-agnostic recipe build infrastructure & callers (#5878 part 1)                                 |        4223 | 93179ab1-7da0-4462-8bf0-1bf3fa7c6bc6 |     3 | 0              |
| recipe-deletion-cleanup — provider-aware recipe deletion blocking & cleanup (#5878 part 2)                                 |        3952 | 2988011b-da9e-49bd-9e53-473c381f09ce |     3 | 0              |
| recipe-place-readiness — recipe readiness by destination in Settings (#5880)                                               |        2893 | af9a5289-d936-47c0-8bd5-b97a27b6bcde |     3 | 0              |
| recipe-sandbox-sizing — recipe sizing only for sandbox-capable bases (#5881)                                               |        2289 | 2c11c20e-003c-4294-b4eb-815f90ed02a7 |     3 | 0              |
| env-create-consent — bind sandbox creation to user-approved work (#5892)                                                   |        5362 | 1c76b1c2-3926-4489-a096-82d70e6e6fcc |     3 | 0              |

Reviewers logged 13 active findings, 59 open set-aside candidates, and 1 withdrawn candidate
(`recipe-deletion-cleanup/c5`, withdrawn in Turn 3 in agreement with `recipe-build-move/f1`), with zero open leads.
Consolidation yielded 13 verified finding groups, 0 unverified-after-investigation groups, and 59 excluded candidate
groups, with zero undispositioned, stale, or conflicting records.

The independent drop-check register (`register.json`) had 2 entries, adjudicated by a fresh-context consultation
(`a1217ae1-422c-4792-8214-1fac6572cdfd`, recorded in `register-verdicts.json`):

- `DR1` (`recipe-build-move/f3`, panicking Tensorlake build/prepare tasks leaking `Registry` entries, `FILTER.md` "Harm
  whose route is not established in shipped code"): `AGREE` — dropped (no panic or `.abort()` route exists in shipped
  `tensorlake/build.rs` build/prepare paths).
- `DR2` (`env-create-consent/c6`, `CreationScope` not hashing non-size recipe fields on session launch): `AGREE` — kept
  set aside (refuted: `CreationScope` matches all disclosed fields on session confirmations and agent approval cards;
  recipes are user-only loopback mutations; `R-W34RE`/`R-CZ971`/`R-JABXZ` resolve tunnels and credentials live).

The queue extends 0 existing items and adds 12 new items (4 `highest`, 1 `high`, 7 `other`), with all 4 `highest` items
recording borderline bucket uncertainty for unattended surfacing (`trailing-settings-recipes-summary-unescaped.md`,
borderline `highest`/`other`; `trailing-agent-launch-env-card-omits-size-and-prepare.md`,
`trailing-launcher-creation-question-reads-live-state.md`, and `trailing-add-host-skip-ignores-displayed-size.md`,
borderline `highest`/`high`).

Private run `6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json`, and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id`, and the turn prompts,
streams, replies, and `turnN.audit.json` reports (turn 3 is the final audit and empty discovery pass for all 8 groups).
Cumulative primary reviewer usage across the 8 sessions (latest `result.usage` per session) was 4,871,540 uncached input
tokens, 165,275,830 cache-read tokens, and 826,542 output tokens (533,602 thinking).
