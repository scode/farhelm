# Trailing code review checkpoint

Last reviewed commit: `eb65f30ac97ace103892d916d4adaabb1ef9858b`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through eb65f30a

The review covers `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b`. Of 235 commits
(0 merge commits), 141 touched product code, tests, executable tooling or the spec tree. The other 94 touched only
excluded material. The inventory classifies all 1,757 per-commit paths. The 813 in scope (529 product code and tests,
257 spec tree, 27 maintainer tooling) are preserved as per-commit patches (82,682 lines / 4,485,705 bytes with commit
headers; 0 binary patches). The 944 excluded paths are review bookkeeping (582), plans and reports (161), release prose
(89), history (71), ordinary documentation (23), workflow instructions (10) and TODO and flake records (8).

All 82,682 mandatory patch lines (4,485,705 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. Four groups reported minor harmless `unrecognized` audit records that were inspected
and carried no missed reads (`step_update:checkpoint` on `launcher-and-templates`, `codex-profile-service-and-cutover`
and `tunnels-notices-and-consent`; one non-evidence `agy_envelope:run_command` on `maintainer-tooling-and-spec-for`).
Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 80 turns completed across 25 functional
groups. Every group synthesized on turn 2, then ran discovery passes until an explicit empty pass after its last
cross-group input. The search counts list newly verified findings per discovery pass. No open leads, unread ranges or
pending cross-group inputs remained, and the run ended quiescent. These are source and contract checks only.

| Group                                                                                                                       | Patch lines | `agy` session                        | Turns | New per search |
| --------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| host-provisioning-core — Host provisioning run slots, combined environment launch budget, retargeted refusals, held sign-in |        3397 | 5c1eaf03-e9c1-4cde-a115-f330e09acb2c |     3 | 0              |
| host-creds-and-regression-tests — SSH host credentials UI fixes and core regression tests                                   |        2920 | fe15bf26-d2d6-4469-8d2a-3b5f98e0d98d |     3 | 0              |
| retired-cursor-and-experimental-labels — Retired Cursor polish and experimental agent labels / launcher choice stability    |        3820 | 51da3a5b-36b7-4d20-a3d4-60403436879d |     4 | 1, 0           |
| launcher-and-templates — Launcher recent setups, YOLO consent saves/wake, and template editor binding                       |        3056 | a4752628-1990-42b3-ab60-178884a86531 |     4 | 1, 0           |
| terminal-tabs-menus-streams — Terminal tabs, row/marked menus, file copy status, and undecodable stream stops               |        3661 | 48e13cc8-0192-4bbe-b89e-38bdd39e54e0 |     3 | 0              |
| direct-agent-startup-replay — Direct-agent startup, replay notices, capped output, and cross-run isolation                  |        2698 | 5583cd3e-d793-4f47-bfa1-97c4a1ac104b |     4 | 2, 0           |
| settings-close-and-search — Settings dialog close/discard/delete guards, custom-agent footer press, and search              |        3632 | a23ea259-fb0b-4cf1-9da3-13ef2f8d7a8d |     3 | 0              |
| dialogs-focus-and-rename — Focus return from bulk/Templates questions, Rename escaping, Quick switcher, and Welcome         |        2012 | bf50134b-61c2-4cf8-966a-30f3423cde39 |     3 | 0              |
| direct-agent-runtime-sync — Direct-agent runtime catch-up, leftover asks, pre-handshake gap, and host reachability          |        2871 | da44d9d3-dbfd-4696-984c-efd1e6ba786b |     3 | 0              |
| direct-agent-runtime-hardening — Direct-agent huge settings cutover, broken input fail-fast, launch settings & ended state  |        3658 | 1f377199-6e94-400b-97ca-07cc4b5c60ff |     3 | 0              |
| transcript-links-and-overlays — Direct-agent transcript link parity, overlay click refusal, and per-copy hover display      |        3972 | 364417a9-6607-412f-9f9f-5385e70e2310 |     4 | 1, 0           |
| tunnels-notices-and-consent — Tunnel failure persistence, busy refusal on close, renamed host aliases, and consent wait     |        3554 | 7805667a-44d5-40dd-9595-54601e478b33 |     3 | 0              |
| slash-command-submission — Slash command submission: tab-completed Enter, literal typed/pasted, and recalled prompts        |        3416 | 80b9ca20-c9cc-4b07-82de-0a1bc098eaf2 |     3 | 0              |
| slash-menu-navigation-and-picks — Slash menu navigation, lost pick recovery, scrolled default, and click cancellation       |        4275 | fadafa50-b7a1-45f0-b144-917fef4d3aea |     3 | 0              |
| direct-agent-delete-and-reclaim — Direct-agent delete of stopped hosts, startup reclaim, and leftover earlier runs          |        3760 | 36ea4f5c-3af4-4dbe-8e23-acd9c123deef |     3 | 0              |
| direct-agent-stop-and-restart — Direct-agent stop exit codes, restart confirm/unwind, keeper pipes, activity & tab guards   |        3199 | 2520e47b-8783-49cd-9627-e366cb17ec5c |     3 | 0              |
| config-bundle-store-export-load — Configuration bundle store: layout, proto, specs, export/scrub, untrusted SQLite load     |        3292 | 0cc3a781-8a59-459f-bd26-496ac76b43ab |     3 | 0              |
| config-bundle-store-apply-tests — Configuration bundle store: destination blockers, apply/replace, and store unit tests     |        2511 | 4285ae38-b4ef-4611-93f8-a0aad58ea896 |     3 | 0              |
| config-bundle-http — Configuration export/import HTTP endpoints, client transfers, and helm subsystem hooks                 |        3744 | a6d546ba-b466-443b-8cba-78150b86ddae |     3 | 0              |
| config-bundle-gui — Settings configuration export and import UI                                                             |        3862 | 9ec4249d-8c6c-4388-93c1-ba2025b4ac0b |     4 | 1, 0           |
| codex-profile-launch-compile — Codex per-session profile compilation: agent_kind, bounded_command, launch, and specs        |        3935 | 67fac591-f8b6-43d6-90bb-3f04f1eb8d1e |     3 | 0              |
| codex-profile-service-and-cutover — Codex profile supervisor service integration and helm/GUI cutover off -c                |        3436 | f7fc82f4-8447-4edc-9298-db8594c68648 |     3 | 0              |
| codex-profile-e2e-and-drift — Codex profile E2E tests, drift harness updates, and profile spec updates                      |        2584 | 6a19d1b0-6c92-4e97-b77c-824d2c32dc52 |     3 | 0              |
| direct-agent-test-gaps — Direct-agent, agent-host, /clear checkpoint, and fake-ACP test gaps                                |        2384 | 23834089-27b0-4789-af22-237fcc13fb24 |     3 | 0              |
| maintainer-tooling-and-spec-for — spec-for routing warnings & exemption, and maintainer harness tooling fixes               |        3033 | 869b104f-9c59-4908-9368-a40c13c280bf |     3 | 0              |

Reviewers logged 82 active findings and 170 set-aside candidates (zero withdrawn, zero open leads). Consolidation
yielded 82 deduplicated verified finding groups, zero unverified-after-investigation groups and 170 excluded candidate
groups, with zero undispositioned, stale or conflicting records.

Three fresh-context independent drop-check consultations (outside `persistent-review`, using native `research` subagents
inheriting `gemini-4-neon` at high effort) judged all 6 entries in `register.json` (`DR1`–`DR6`):

- `AGREE` (dropped / kept excluded): `DR1` (`codex-profile-service-and-cutover/f2`, both container/sandbox wrapper home
  and trusted-project `<project>/.codex/config.toml` precedence spec-accepted under `R-ANTM3`/`R-T7RS3`/`R-V0VJX` and
  `spec-lore/HISTORY.md`), `DR2` (`codex-profile-service-and-cutover/f3`, pre-0.47.0-rc.6 saved Guarded Codex sessions
  gaining `approvals_reviewer = "auto_review"` spec-accepted under `R-ANTM3`/`R-T7RS3`/`R-46AQ9` and
  `spec-lore/HISTORY.md`), `DR4` (`direct-agent-startup-replay/f5`, retracted `high` finding revised to refuted
  candidate at L13 confirmed across all `self.slash.lost` consumers), `DR5` (`direct-agent-stop-and-restart/f2`, exact
  duplicate of existing `trailing-failed-direct-restart-drops-pinned-child.md`), and `DR6` (`host-provisioning-core/f2`,
  filtered under `FILTER.md`, "Rare, self-correcting glitches and imprecise diagnostics").
- `DISAGREE` (retained and recorded in `other`): `DR3` (`slash-command-submission/f3`, `R-51AQN` describes the
  implemented predicate without stating the Wayland cross-application multi-cursor gap as accepted; `slash.rs:720-722`
  is a code comment, not spec acceptance).
- Side lead from `DR6` consultation: while verifying `AttemptOutcome::Stopped`, the consultant noticed that
  `crates/farhelm-helm/src/manager.rs:5072-5104` spawns automatic `change_with_manager(..., true)` after
  `release_shared_connections(&row).await` without re-checking `taken_nudge` or `incarnation`. Because the owning
  primary group (`host-provisioning-core`) was already closed, this lead was recorded as a `likely` `other` finding
  (`trailing-stopped-host-auto-start-after-release-await.md`) per `review_feedback_queue/.agents/recording.md`.

The queue extends 0 existing items and adds 79 new items (9 `highest`, 7 `high`, 63 `other` — 78 from the primary review
plus 1 `likely` side lead from `DR6`). Per the unattended bucketing rule, uncertain buckets were placed in the higher
bucket with the uncertainty recorded in each feedback file: `highest`/`high` for `config-bundle-store-export-load/l1`,
`config-bundle-store-export-load/l4`, and `slash-command-submission/l1`; `highest`/`high`/`other` for
`config-bundle-http/f2`; and `high`/`other` for `launcher-and-templates/f1` (elevated from reviewer's
`other (could be high ...)`), `retired-cursor-and-experimental-labels/l7`, and `terminal-tabs-menus-streams/f1`.
Partially overlapping findings whose existing queue items are already planned were recorded separately with their
overlap noted rather than mutating already-planned items (`slash-command-submission/l1` vs
`trailing-slash-hidden-recall.md` / `plans/queue/prompt-history-drafts.md` PR 01; `slash-command-submission/f2` vs
`trailing-slash-tab-setting.md` / `plans/queue/direct-agent-slash-menu-origin.md` PR 16).

Private run `16ae1f02-0598-42d8-b35f-9d7d4037c8cf` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `consolidated.json`, `register.json` (6 entries),
`drop-check-verdicts.json` (sessions `89968a9a-fa23-44f1-9389-dfc242526a4e`, `a85be8a5-d03f-40a4-897b-6adcf0d58d1f`,
`f8cc2f07-915b-49ec-b693-94d40abb3c73`), and `metrics-summary.json`. Each group directory holds `source.patch`,
`manifest.json`, `brief.md`, `findings.jsonl`, `record.json`, `progress.md`, `conversation_id` and the turn prompts,
streams, replies and `turnN.audit.json` reports (the highest turn is the final audit and empty discovery pass).
Cumulative primary reviewer usage across the 25 sessions (latest `result.usage` per session) was 14,794,739 uncached
input tokens, 565,664,650 cache-read tokens and 2,578,317 output tokens (1,608,625 thinking).
