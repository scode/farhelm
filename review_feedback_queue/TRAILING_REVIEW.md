# Trailing code review checkpoint

Last reviewed commit: `9236782a9d43bff28bef935e336314d2cd6887aa`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through 9236782a

The review covers `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa`. Of 128 commits
(0 merge commits), 37 touched product code, tests, executable maintainer tooling or the spec tree. The other 91 touched
only excluded material. The inventory classifies all 933 per-commit paths. The 565 in scope (421 product code and tests,
92 spec tree, 52 maintainer tooling and config) are preserved as per-commit patches (52,825 raw diff lines / 2,866,693
bytes; 53,126 lines / 2,878,914 bytes with commit headers; 0 binary patches). The 368 excluded paths are plans and
reports (193), ordinary documentation (48), agent instructions (47), TODO records (24), history (19), review bookkeeping
(18), release prose (15) and docs notes bookkeeping (4).

All 53,126 mandatory patch lines (2,878,914 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. Three groups reported one harmless `unrecognized` audit record each
(`agy_envelope:run_command` on turn 1 of `agent-host-and-spec-docs-tooling` and turn 4 of `copy-settings-and-chrome` for
empty-output commands, and `step_update:checkpoint` on turn 2 of `host-settings-unsaved-codex-tailscale-ntfy`); all
three were inspected and carried no missed reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high
effort. All 45 turns completed across 13 functional groups. Every group synthesized on turn 2 with cross-group inputs,
then ran discovery passes until an explicit empty discovery pass after its last cross-group input (with
`copy-settings-and-chrome` reopened on turn 4 for cross-group `#5669` checks and returning an explicit empty pass on
turn 5). The search counts list newly verified findings per discovery pass. No open leads, unread ranges or pending
cross-group inputs remained, and the run ended quiescent. These are source and contract checks only.

| Group                                                                                                                                                                                                                   | Patch lines | `agy` session                        | Turns | New per search |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| copy-launcher-and-templates — Plain-language copy pass: launcher, templates, permission words, and contracts (#5669)                                                                                                    |        4612 | 9362e960-4348-4f8e-86ee-edf6703ace33 |     5 | 3, 1, 0        |
| copy-settings-and-chrome — Plain-language copy pass: settings, updater, feedback, notices, and app chrome (#5669)                                                                                                       |        4096 | b79d08fd-e3db-4e52-bdf8-40acb6d0c072 |     5 | 0, 2, 0        |
| copy-sessions-terminal-and-smoke — Plain-language copy pass: session list, session pane, terminal, trash, and GUI e2e smoke (#5669, #5674)                                                                              |        4137 | 99aa977a-2acb-4273-9983-34b9fbc0819e |     4 | 1, 0           |
| copy-hosts-approvals-and-goldens — Plain-language copy pass: hosts, approvals, environment UI, and goldens (#5669)                                                                                                      |        4161 | 148ad2ed-b487-4da7-b446-d2154f5440f7 |     4 | 1, 0           |
| direct-agent-and-trash-focus — Direct-agent composer/put-back/history-walk, copy pass, and trash cancel focus (#5669, #5683, #5685, #5686)                                                                              |        3269 | c46d7dd3-1c11-4bb9-8686-226ca755fe67 |     3 | 0              |
| host-settings-sidebar — Host settings section sidebar redesign, shared layout helpers, and goldens (#5689, #5692, #5693)                                                                                                |        4025 | ebc09f5b-326c-4c61-81e3-2f2eb0619d7f |     3 | 0              |
| host-settings-unsaved-codex-tailscale-ntfy — Host settings leave prompt, Codex custom-command home, Tailscale macOS CLI/path, ntfy, and attach refusals (#5680, #5682, #5684, #5703, #5704, #5705, #5708, #5711, #5714) |        3520 | ce180805-9a8c-45d7-bb37-538526e98448 |     3 | 0              |
| agent-host-and-spec-docs-tooling — Agent-host bounds/CI/mutant-killing tests plus spec-for and docs tooling (#5667, #5668, #5672, #5688, #5698, #5699)                                                                  |        4177 | ea4a035c-9433-439b-868e-2b7df7a8f293 |     3 | 0              |
| mac-vm-test-p0-and-brick — Mac VM brick-test and P0 trial rehearsal harness (#5676, #5677, #5678, #5696, #5715, #5716, #5717, #5718)                                                                                    |        3922 | d6445f40-63d5-4ce7-9367-8e094e066568 |     3 | 0              |
| tmux-floor-provisioning-and-store — Upgrade floor v0.39.0, drop bundled tmux setup, and supervisor store/host/contract removal (#5690, #5691, #5694 part 1)                                                             |        3568 | fb13787d-d5c5-4d91-8612-2b4ee6723649 |     3 | 0              |
| tmux-startup-and-process-cleanup — Supervisor old-terminal startup removal and restarted-session process-scan removal (#5694 part 2, #5700)                                                                             |        4409 | 7e6e2f44-d90f-4037-a06e-bb20970a2c8d |     3 | 0              |
| tmux-vocab-supervisor — Supervisor tmux-era pane vocabulary rename: supervisor, helm, and contracts (#5701 part 1)                                                                                                      |        3932 | 13d48a45-f5e7-454f-85ab-8347fc127ea3 |     3 | 0              |
| tmux-teststate-and-vocab-tests — Remove tmux teststate tooling and rename pane vocabulary in fixtures/tests (#5695, #5701 part 2)                                                                                       |        5298 | 5cddb9d5-83e4-4c88-92bd-f1a2f6b62983 |     3 | 0              |

Reviewers logged 44 active findings and 82 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
35 verified finding groups (combining 5 records into `trailing-screenshot-scenes-stale-5669-waits.md`, 4 records into
`trailing-hardcoded-provider-wording-outside-env-ui.md`, and 2 records into
`trailing-experimental-direct-agent-hardcodes-antigravity.md`), 1 unverified-after-investigation group
(`agent-host-and-spec-docs-tooling/f2`, recorded as `trailing-agent-host-out-of-descriptors-macos-rlim-infinity.md`
because `OutOfDescriptors::drop` was not executed on macOS), and 82 excluded candidate groups, with zero
undispositioned, stale or conflicting records.

The independent drop-check register (`register.json`) had 1 entry: `DR1` (`tmux-floor-provisioning-and-store/f1`,
`highest`, reviewer-proposed drop as an accepted gap in `R-GYJQN`, `R-KFY6N` and `R-A8JR4`, backed by the 2026-12-17
decision in `spec-lore/HISTORY.md:1936-1943`). Fresh-context consultation (`19c34991-2d9e-41ad-b7ac-98dadb7a8dd5`)
returned `AGREE` for the full scope of `DR1` with zero side leads, so `f1` was dropped.

The queue extends 0 existing items and adds 35 new items (3 `highest`, 2 `high`, 30 `other`). Per the unattended
bucketing rule, uncertain buckets were placed in the higher bucket with the uncertainty recorded in each feedback file:
`highest`/`high` for `trailing-trash-delete-all-cancel-delayed-focus-jump.md` (`direct-agent-and-trash-focus/l3`) and
`trailing-skip-confirmations-help-drops-single.md` (`copy-hosts-approvals-and-goldens/f1`), `highest`/`high`/`other` for
`trailing-agent-trust-scope-disclosure-inaccurate.md` (`copy-settings-and-chrome/f3`), and `high`/`other` for
`trailing-stale-report-file-terminal-less-spin-loop.md` (`tmux-startup-and-process-cleanup/l3`) and
`trailing-host-own-sessions-help-contradicts-commands.md` (`copy-hosts-approvals-and-goldens/f3`, elevated from the
reviewer's `other (borderline with high)`).

Private run `d6fcea25-f091-4dd0-8001-ae8a724576c1` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `consolidated.json`, `consolidated.md`, `register.json` (1
entry), `drop-check-verdict.md` and `metrics-summary.json`. Each group directory holds `source.patch`, `manifest.json`,
`brief.md`, `findings.jsonl`, `record.json`, `progress.md`, `conversation_id` and the turn prompts, streams, replies and
`turnN.audit.json` reports (the final turn is the final audit and empty discovery pass for each group). Cumulative
primary reviewer usage across the 13 sessions (latest `result.usage` per session) was 6,981,131 uncached input tokens,
230,508,753 cache-read tokens and 1,082,912 output tokens (597,158 thinking).
