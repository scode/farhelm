# Trailing code review checkpoint

Last reviewed commit: `2f628b9662b79546d68a7dcb68b49fe98d8840f3`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through 2f628b96

The review covers `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3`. Of 100 commits
(0 merge commits), 32 touched product code, tests, executable maintainer tooling or the spec tree (`#5775`, `#5778`,
`#5782`, `#5788`, `#5793`, `#5794`, `#5796`, `#5797`, `#5798`, `#5799`, `#5800`, `#5804`, `#5806`, `#5807`, `#5808`,
`#5809`, `#5810`, `#5813`, `#5814`, `#5815`, `#5816`, `#5817`, `#5819`, `#5822`, `#5823`, `#5824`, `#5825`, `#5826`,
`#5827`, `#5831`, `#5832`, `#5838`). The other 68 touched only excluded material. The inventory classifies all 693
per-commit paths. The 436 in scope (300 product code and tests, 94 spec tree, 42 maintainer tooling) are preserved as
per-commit patches (37,901 raw diff lines / 1,971,741 bytes; 37,954 lines / 1,975,476 bytes with commit headers; 0
binary patches). The 257 excluded paths are plans and reports (116), agent instructions (38), history (25), TODO records
(21), review bookkeeping (18), release prose (16), ordinary documentation (14), efforts metadata (7) and docs notes (2).

All 37,954 mandatory patch lines (1,975,476 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. Eight groups reported harmless `unrecognized` audit records
(`agy_envelope:run_command` on `ssh-tunnels-relay-runtime`, `ssh-tunnels-gui`, `disposable-stop-suspend-backend`,
`billing-stop-gui-and-bulk`, `disposable-phase-and-suspending`, `disposable-labels-and-sidebar`, `bulk-env-gui`, and
`session-availability-and-misc`, plus `step_update:checkpoint` on turn 3 of `session-availability-and-misc`) that
carried no missed reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 35 turns
completed across 11 functional groups. Every group synthesized on turn 2 with cross-group inputs (reconciling
identity-stripped SSH tunnel import across `ssh-tunnels-store-proto`, `ssh-tunnels-relay-runtime`, and
`ssh-tunnels-gui`; empty-tunnel failure rendering and whitespace-save no-op behavior across `ssh-tunnels-relay-runtime`
and `ssh-tunnels-gui`; async Stop-and-suspend / Suspend prompt `.starts_on_cancel()` and `.wait_until_shown()` omissions
between `billing-stop-gui-and-bulk` and `bulk-env-gui`; `card.rs:444` Suspend recovery omission across
`billing-stop-gui-and-bulk`, `bulk-env-gui`, and `session-availability-and-misc`; Tensorlake 120s Resume lock-hold
behavior against `disposable-stop-suspend-backend`; and billing/delete-failure indicators across
`disposable-phase-and-suspending`, `disposable-labels-and-sidebar`, and `session-availability-and-misc`), then ran
discovery after its interface neighbors completed synthesis. Nine groups returned an explicit empty discovery pass on
turn 3; `disposable-labels-and-sidebar` (`f2`) and `bulk-env-gui` (`f3`) each found 1 new verified finding on turn 3 and
returned an explicit empty discovery pass on turn 4. The search counts list newly verified findings per discovery pass.
No open leads, unread ranges or pending cross-group inputs remained, and the run ended quiescent. These are source and
contract checks only (with `drift-and-plan-tooling` also running the read-only Python unit tests for `todo-picker.py`
and `landing.py`).

| Group                                                                                                                                                                      | Patch lines | `agy` session                        | Turns | New per search |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| ssh-tunnels-store-proto — Outbound tunnels per SSH installation: proto, store, config bundle, HTTP contract (#5775)                                                        |        2700 | 71c87981-ddf5-40fc-948b-144d1245f78a |     3 | 0              |
| ssh-tunnels-relay-runtime — Outbound tunnel relay lifecycle on connected SSH hosts, supervisor relay, and e2e tests (#5778)                                                |        2578 | f6fc6ff7-ba21-457e-b334-622505412607 |     3 | 0              |
| ssh-tunnels-gui — GUI SSH host settings outbound tunnels editor, remedies, recipes transfer, and goldens (#5782)                                                           |        3772 | c6fde834-e4b4-4376-a96d-b4321fdcc27a |     3 | 0              |
| disposable-stop-suspend-backend — Helm/proto billing-safe Stop, manually started host Resume, and grouped host stop-before-suspend (#5796, #5799, #5819)                   |        2973 | 41fe9bbc-1d86-4d1f-88f1-9650f758ad12 |     3 | 0              |
| billing-stop-gui-and-bulk — GUI billing-safe single Stop+Suspend, bulk Stop skipping billed/unresolved hosts, and goldens (#5797, #5798, #5804)                            |        3722 | eec26624-8d54-49aa-a4f1-0223a48fad95 |     3 | 0              |
| disposable-phase-and-suspending — Environment-changing lifecycle transitions and pending suspension vs stopped compute (#5813, #5815)                                      |        5013 | 465d89aa-de79-4ba9-b7d3-e97816b8b5bf |     3 | 0              |
| disposable-labels-and-sidebar — Recipe-based session environment labels in Hosts, sidebar billing indicator, and sidebar delete-error reason (#5816, #5817, #5832)         |        3390 | cdaec169-c99d-4f7e-99a2-43b1b92cdc9a |     4 | 1, 0           |
| bulk-env-gui — GUI marked-session coordination by environment and bulk suspend/resume (#5824, #5827)                                                                       |        4525 | 025338c7-0e66-404e-8ad6-f361da941c6a |     4 | 1, 0           |
| session-availability-and-misc — Unified session action availability across controls plus login-shell drain, launcher test, and root INTERNALS (#5814, #5788, #5831, #5838) |        3498 | 89e819a1-4c1f-4001-b456-e1e3dda7ab48 |     3 | 0              |
| skydive-brick-test-tooling — Supervised Skydive Mac VM brick-test runner, guest checks, assignments, and Tart/window fixes (#5807-#5810, #5822, #5823, #5825, #5826)       |        3916 | b71c1ce1-bb5c-4f0f-8d9e-f062ae25ec4b |     3 | 0              |
| drift-and-plan-tooling — Wrapper-prefix & declared-command real-agent drift tests and plan/TODO Python scripts (#5793, #5794, #5800, #5806)                                |        1867 | fdea59ee-fdaf-496c-ae96-4e510be2d289 |     3 | 0              |

Reviewers logged 22 active findings and 66 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
22 verified finding groups, 0 unverified-after-investigation groups, and 66 excluded candidate groups, with zero
undispositioned, stale or conflicting records.

The independent drop-check register (`register.json`) had 1 entry judged by fresh-context agent
`00342e39-9830-442f-978e-f19d1701dd48`:

- `DR1` (`ssh-tunnels-relay-runtime/f1`, commissioner-proposed drop under `review_feedback_queue/FILTER.md`, "Rare,
  self-correcting glitches and imprecise diagnostics"): `AGREE` — dropped from the queue.

The queue extends 1 existing item (`trailing-import-colliding-ssh-host-keeps-grants-and-creds.md`, `highest`) and adds
20 new items (2 `highest`, 4 `high`, 14 `other`), with 4 borderline `high`/`other` items recorded in `high` for
unattended bucket-uncertainty surfacing (`trailing-transfer-export-frame-not-cleared.md` and
`trailing-tensorlake-resume-on-suspending-stalls-120s.md` elevated from the reviewers' `other`;
`trailing-single-stop-suspend-moved-on-silent-drop.md` and `trailing-bulk-stop-suspend-skips-require-complete-stops.md`
kept at `high` with uncertainty noted).

Private run `bc158e91-4087-4905-a98a-97c000a09286` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json` and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id` and the turn prompts,
streams, replies and `turnN.audit.json` reports (the final turn is the final audit and empty discovery pass for each
group). Cumulative primary reviewer usage across the 11 sessions (latest `result.usage` per session) was 5,463,926
uncached input tokens, 197,528,355 cache-read tokens and 1,136,372 output tokens (784,108 thinking).
