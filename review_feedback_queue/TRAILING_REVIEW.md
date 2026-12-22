# Trailing code review checkpoint

Last reviewed commit: `f7c380967876199507cee652fc7ab56e9749c3ba`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through f7c38096

The review covers `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba`. Of 31 commits (0
merge commits), 12 touched product code, tests, executable maintainer tooling, or the module spec tree (`#5906`,
`#5907`, `#5908`, `#5909`, `#5910`, `#5901`, `#5904`, `#5905`, `#5915`, `#5916`, `#5918`, `#5919`). The other 19 touched
only excluded material. The inventory classifies all 210 per-commit paths. The 116 in scope (58 product code and tests,
33 executable maintainer tooling, 25 spec tree; 0 binary patches) are preserved as per-commit patches (13,859 raw diff
lines / 760,210 bytes; 13,879 lines / 761,693 bytes with 12 commit headers across 4 groups). The 94 excluded paths are
plans and efforts (31), review feedback queue and bookkeeping (18), agent instructions (15), historical records (10),
TODO records (7), release prose (7), and ordinary documentation (6).

All 13,879 mandatory patch lines (761,693 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets, and zero unfinished calls. Three groups reported harmless `unrecognized` audit records
(`agy_envelope:run_command` (1) and `step_update:checkpoint` (1) on `direct-agent-activity-and-spinner`,
`agy_envelope:run_command` (1) on `direct-agent-transcript-and-header`, and `step_update:checkpoint` (1) on
`launcher-recipe-build`) that carried no missed reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at
high effort. All 14 turns completed across 4 disjoint functional groups. Every group synthesized on turn 2 with
cross-group reconciliation across interfaces (`direct-agent-transcript-and-header` and
`direct-agent-activity-and-spinner` verified `#5916` → `#5918`/`#5919` state precedence, `tab_hidden()` teardown, and
`folded_title` preservation at tip `f7c38096`, and on turn 3 discovery both surfaced missing `.aria_value(...)` on
`direct_agent/view.rs` `Role::Label` nodes—with `direct-agent-activity-and-spinner` revising `c2` from candidate to
finding and adding `CONNECTING_ID` `Live::Polite`/`aria_value`—before both returned an explicit empty discovery pass on
turn 4; `skydive-tooling` and `launcher-recipe-build` returned explicit empty discovery passes on turn 3). The search
counts list newly verified findings per discovery pass. No open leads, unread ranges, or pending cross-group inputs
remained, and the run ended quiescent. These are source and contract checks only.

| Group                                                                                                       | Patch lines | `agy` session                        | Turns | New per search |
| ----------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| skydive-tooling — Skydive guest supervision, timing, window bounds, transitions, and panel (#5906–#5910)    |        3220 | e8e300e8-6ef7-4ad2-adce-abe8a2dfab01 |     3 | 0              |
| launcher-recipe-build — missing-only builds, launcher build flow, and sandbox preparation (#5901, #5904–05) |        4479 | 97351a70-6ead-4bdf-a4c0-2aab14a4e64e |     3 | 0              |
| direct-agent-transcript-and-header — command folding and current-state header cleanup (#5915, #5916)        |        2795 | 8fdf69b0-56b8-4492-b333-ae530ff28cf9 |     4 | 1, 0           |
| direct-agent-activity-and-spinner — pinned activity line above editor and working spinner (#5918, #5919)    |        3385 | 2df16958-413e-4cac-a1d9-27daa3ae0884 |     4 | 1, 0           |

Reviewers logged 6 active findings and 28 open set-aside candidates (zero withdrawn, zero open leads). Consolidation
yielded 5 verified finding groups (`direct-agent-transcript-and-header/f2` and `direct-agent-activity-and-spinner/c2`
consolidated into one group), 0 unverified-after-investigation groups, and 28 excluded candidate groups, with zero
undispositioned, stale, or conflicting records.

The independent drop-check register (`register.json`) had 6 defense-in-depth entries covering the `highest`-adjacent and
spec-accepted set-aside candidates (zero findings were withdrawn, zero carried `proposed_drop`, zero were lowered, and
zero were dropped during coverage or filter checks), adjudicated by two fresh-context consultations
(`e0abf02e-4e88-4de7-a14a-f5242d825402` for `DR1`–`DR4` and `26efce48-8cf6-4450-a992-e92cf6e4de40` for `DR5`–`DR6`,
recorded in `register-verdicts.json`):

- `DR1` (`launcher-recipe-build/c1`, `POST /api/tensorlake/recipes/{name}/build` 2 MiB default limit vs `R-H8X3D` 64 KiB
  `BODY_LIMIT`): `AGREE` — kept set aside (refuted).
- `DR2` (`launcher-recipe-build/c2`, `reread_account` retaining prior `Ready` `LaunchAvailability` on read error vs
  `R-H5QV0`/`R-623VR`): `AGREE` — kept set aside (refuted).
- `DR3` (`launcher-recipe-build/c4`, Rebuild joining an admitted `OnlyMissing` build that exits at its first state
  write): `AGREE` — kept set aside (spec-accepted under `tensorlake/CONTRACT.md` `R-327ED` detail text).
- `DR4` (`launcher-recipe-build/c5`, live-state checks in `Launcher::build_recipe` and `Recipes::build`): `AGREE` — kept
  set aside (refuted under `R-DT3YT`/`R-2TZ5M` and spec-accepted under `CONTRACT/helm-connection.md` `R-5NHH8` detail
  text).
- `DR5` (`direct-agent-transcript-and-header/c2`, `Transcript::rebuild` clearing `self.refused` on bounded snapshot
  replay dropping `PermissionRequested`): `AGREE` — kept set aside (spec-accepted under `direct_agent/CONTRACT.md`
  `R-F20D9` detail text).
- `DR6` (`direct-agent-activity-and-spinner/c7`, `HostSentence::prepend_text` escaping/BiDi isolation under
  `R-TVR0D`/`R-67S0N` and 4 KiB title bound at 4 Hz): `AGREE` — kept set aside (refuted; a separate out-of-range note
  that `HostSentence::prepend_text` in untouched `host_text.rs` does not shift `self.links.ranges` was verified against
  all 9 repo callers to have no shipped caller combining `link()` with `prepend_text()`).

The queue extends 0 existing items and adds 5 new items (0 `highest`, 1 `high`, 4 `other`), with the `high` item
recording borderline `high`/`other` bucket uncertainty for unattended surfacing
(`trailing-direct-agent-role-label-missing-aria-value.md`).

Private run `5ab26c2e-9d4a-43fe-8c54-90e3c1af472c` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json`, and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id`, and the turn prompts,
streams, replies, and `turnN.audit.json` reports (turn 3 is the final audit and empty discovery pass for
`skydive-tooling` and `launcher-recipe-build`; turn 4 is the final audit and empty discovery pass for
`direct-agent-transcript-and-header` and `direct-agent-activity-and-spinner`). Cumulative primary reviewer usage across
the 4 sessions (latest `result.usage` per session) was 2,732,422 uncached input tokens, 71,886,599 cache-read tokens,
and 514,155 output tokens (350,070 thinking).
