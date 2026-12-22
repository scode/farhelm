# Trailing code review checkpoint

Last reviewed commit: `47a0a6f85288a3a81cad91b8d58f3862e950823b`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through 47a0a6f8

The review covers `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b`. Of 13 commits (0
merge commits), 5 touched product code, tests, fixtures, or the module spec tree (`#5899`, `#5895`, `#5897`, `#5896`,
`#5898`). The other 8 touched only excluded material. The inventory classifies all 169 per-commit paths. The 119 in
scope (96 product code and tests, 23 spec tree; 9 binary `.blob` checkpoint fixture patches) are preserved as per-commit
patches (13,755 raw diff lines / 682,145 bytes; 13,761 lines / 682,732 bytes with 5 commit headers across 4 groups). The
50 excluded paths are review feedback queue and bookkeeping (15), plans and reports (13), historical records (13),
release prose (5), TODO records (3), and ordinary documentation (1).

All 13,761 mandatory patch lines (682,732 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets, and zero unfinished calls. One group reported a single harmless `unrecognized` audit record
(`agy_envelope:run_command` (1) on `direct-agent-readable-replies`) that carried no missed reads. Each Antigravity CLI
(`agy -p`) session used `gemini-4-neon` at high effort. All 12 turns completed across 4 disjoint functional groups.
Every group synthesized on turn 2 with cross-group reconciliation across interfaces (`voice-origin-protocol` and
`voice-prompt-folding` verified `queue_would_refuse`, `validate_recordings`, `InFlight` settlement, full wire/checkpoint
validation coverage, and sorting of unsorted wire-valid recordings in `prompt_parts`; `voice-prompt-folding` and
`direct-agent-readable-replies` corroborated `HostSentence::folded_title` ignoring `named_by_parent` and confirmed
`Row::path` / `RowText::Recording` handling under `#5898`; `voice-prompt-folding` split `f2` out of `l3` on turn 2), and
all 4 groups returned an explicit empty discovery pass on turn 3. The search counts list newly verified findings per
discovery pass. No open leads, unread ranges, or pending cross-group inputs remained, and the run ended quiescent. These
are source and contract checks only.

| Group                                                                                                      | Patch lines | `agy` session                        | Turns | New per search |
| ---------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| sandbox-create-flows — explain sandbox costs and cleanup before creation (#5899)                           |        3720 | d965a3d9-0d3d-4c44-a236-d01fda53c10d |     3 | 0              |
| voice-origin-protocol — preserve recording details across agent restarts (#5895)                           |        3719 | 70115f2a-e1bf-4ee1-99df-b5731841c531 |     3 | 0              |
| voice-prompt-folding — fold sent voice prompts (#5897)                                                     |        2838 | 7d59ff44-5ed7-4549-827e-3bba4818aec4 |     3 | 0              |
| direct-agent-readable-replies — render quotes, italics, link labels, and shorten long paths (#5896, #5898) |        3484 | 518cbeeb-ce2c-4c28-afbd-b647c3fcf5cd |     3 | 0              |

Reviewers logged 11 active findings and 22 open set-aside candidates (zero withdrawn, zero open leads). Consolidation
yielded 11 verified finding groups, 0 unverified-after-investigation groups, and 22 excluded candidate groups, with zero
undispositioned, stale, or conflicting records.

The independent drop-check register (`register.json`) had 5 defense-in-depth entries covering the `highest`-adjacent
set-aside candidates (zero findings were withdrawn, zero carried `proposed_drop`, zero were lowered, and zero were
dropped during coverage or filter checks), adjudicated by a fresh-context consultation
(`6b5c5c0b-b228-48cf-b8ad-1b02ba1b455d`, recorded in `register-verdicts.json`):

- `DR1` (`sandbox-create-flows/l3`, SSH key disclosure on setup reruns `R-XJC7V`, `folded_wait`, and `TensorlakeForm`
  in-flight locking): `AGREE` — kept set aside (refuted).
- `DR2` (`sandbox-create-flows/c1`, Add/Rerun skip chains, kind-switch guard, and `confirm_creation` footer pinning):
  `AGREE` — kept set aside (refuted).
- `DR3` (`voice-origin-protocol/c1`, positional JSON array smuggling of queued recordings past `state_fits_format` for
  format `< 6`): `AGREE` — kept set aside (refuted).
- `DR4` (`voice-origin-protocol/c5` + `voice-prompt-folding/c2`, unvalidated/out-of-bounds/unsorted recordings reaching
  GUI slicing): `AGREE` — kept set aside (refuted).
- `DR5` (`voice-prompt-folding/l4`, unbounded opened recording drawer lines from a malicious remote host): `AGREE` —
  kept set aside (spec-accepted under `CONTRACT/global.md` `R-S4PS3` detail text; secondary citation notes recorded).

The queue extends 0 existing items and adds 11 new items (0 `highest`, 2 `high`, 9 `other`), with both `high` items
recording borderline `high`/`other` bucket uncertainty for unattended surfacing
(`trailing-cancelled-sandbox-inline-ghost-tab-stop.md`, and `trailing-scrollable-question-drawn-bounds-clipping.md`
elevated from reviewer's `other` to `high`).

Private run `e17639ab-9b39-43bb-a9a3-e96b710e26aa` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json`, and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id`, and the turn prompts,
streams, replies, and `turnN.audit.json` reports (turn 3 is the final audit and empty discovery pass for all 4 groups).
Cumulative primary reviewer usage across the 4 sessions (latest `result.usage` per session) was 2,613,013 uncached input
tokens, 58,374,891 cache-read tokens, and 396,310 output tokens (267,399 thinking).
