# Trailing code review checkpoint

Last reviewed commit: `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through ed4d8a9e

The review covers `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`. Of 212 commits,
84 touched product code, tests, executable tooling or the spec tree. The other 128 touched only excluded material. The
inventory classifies all 1,505 per-commit paths. The 724 in scope (360 product code and tests, 329 spec tree, 35
maintainer tooling) are preserved as per-commit patches (63,749 raw patch lines; 65,442 lines / 3,715,001 bytes with
commit headers; 7 binary `.blob` direct-agent checkpoint v3 fixture patches paired with UTF-8 `.view.json` projections).
The 781 excluded paths are review bookkeeping (353), plans and reports (240), history (78), release prose (44), ordinary
documentation (31), workflow instructions (18) and TODO and flake records (17).

All 65,442 mandatory patch lines (3,715,001 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 68
turns completed across 20 functional groups. Every group synthesized on turn 2, then ran discovery passes until an
explicit empty pass after its last cross-group input (reopened `acp-failed-and-flags` ran a second discovery cycle after
`agent-run-adopt/f4` and `agent-run-delete` Turn 3 inputs). The search counts list newly verified findings per discovery
pass. No open leads, unread ranges or pending cross-group inputs remained, and the run ended quiescent. These are source
and contract checks only.

| Group                                                                                                                                         | Patch lines | `agy` session                        | Turns | New per search |
| --------------------------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| acp-approvals-mode — ACP launch/restart conversation & command approvals and Guarded-mode enforcement                                         |        3053 | ea0ebf90-6e77-4316-b2d1-fd7fe0dfe6ac |     3 | 0              |
| acp-busy-order — Busy ACP session recoverability and viewer prompt/turn-start ordering                                                        |        3009 | f879843d-f961-472a-a245-46aa2435d084 |     3 | 0              |
| queued-prompts — Queued prompt delivery: stale Escape/Ctrl+C, replacement-run isolation, session switch retention, unsent notes               |        3916 | 2e68a911-fda0-4193-9500-c04d59437cd2 |     4 | 2, 0           |
| acp-clear-restart — ACP clear-and-restart recovery: reconnect persistence, clear/restart races, held prompts, replayed warnings               |        2503 | 0806fbf4-57cc-4c92-977b-e8fbac8999f9 |     3 | 0              |
| agent-run-adopt — Direct-agent socket-folder validation and unconfirmed launch adoption                                                       |        4107 | b37fe254-e616-40a2-a7d8-22db416af02c |     4 | 1, 0           |
| agent-run-delete — Direct-agent recorded-run checks before delete, unheld launch settle before restart, and restart reply summary             |        3569 | c2057a05-26e2-45f3-84f6-8d520e80edbb |     3 | 0              |
| agent-run-reap — Direct-agent pinned-child process-tree reaping and restart consent recheck while stopping input                              |        4290 | 69adbf74-8acb-49ed-b8e7-e2921b4f8994 |     3 | 0              |
| perm-stream-id — Direct-agent per-tool stream IDs and checkpoint v3 fixture/transcript migration                                              |        3676 | 1e035405-a523-4053-8036-4f11e248c647 |     3 | 0              |
| perm-whole-action — Direct-agent permission request whole-action display before allow                                                         |        3467 | af71eeb8-4b13-4603-845c-df8abf9f7a00 |     3 | 0              |
| perm-ui-input — Direct-agent permission UI consent: attachment-only send, fresh keypress, visible ask binding, multi-line drawer              |        3509 | 51a9e0a6-3a66-41a8-afb1-012e7e255a65 |     4 | 1, 0           |
| perm-replay-restart — Direct-agent permission request trim survival, large tool/ask persistence across restarts, and replay command isolation |        2903 | c845f7fd-c23f-4763-b8bf-367477446a6e |     3 | 0              |
| acp-failed-and-flags — Stopped failed Antigravity ACP sessions counting as ended, and hidden-character escaping in template custom flags      |        3572 | f56210c9-d01e-4b6c-8687-2e24075b17d3 |     5 | 0, 1, 0        |
| notify-activity — Held-activity unread suppression, notify refusals and disconnect completion, blocked-mark and alert attention rules         |        2882 | 54a7642c-f6b5-4942-ab09-d665bdc7d16f |     3 | 0              |
| reply-files-and-records — Reply file-path linking & oversize-file cards, xtask records tool hardening, and small CLI/installer/GUI copy fixes |        3673 | a0e462b4-cecd-4de0-8a5c-46f98d4c0836 |     3 | 0              |
| spec-for-routing — spec-for routing & self-test gaps, shard target, check performance optimization, and --since delta routing                 |        2081 | b0ee9677-5f49-440b-91de-35c225826462 |     3 | 0              |
| spec-for-disclosure — spec-for progressive disclosure (root summaries, rule index, expand), implements_rules blast radius, and --summaries    |        2865 | 1b53bfb7-4f23-4ac9-8b1e-279bb928d385 |     4 | 1, 0           |
| spec-accuracy — Product and module spec accuracy corrections and summary obligations                                                          |        2889 | 11d21a77-1489-4e2a-945c-cf70aa864666 |     3 | 0              |
| spec-citations — Module manifest additions (#5366), rule-ID citation alignment (#5397), and code-comment accuracy fixes                       |        2829 | 69363a86-f552-4d13-8859-07ca6eaa55c9 |     3 | 0              |
| spec-mod-gui — Splitting GUI mega-hub spec modules (settings, launcher) and tightening GUI/desktop/root product spec summaries                |        3401 | af142384-829a-4228-9d06-8674ec338a85 |     4 | 1, 0           |
| spec-mod-core — Splitting supervisor/core mega-hub spec modules (hosts, service/core) and tightening supervisor/helm/proto spec summaries     |        3248 | ae53f8c7-dac0-47ea-a146-c84e9f2db5c9 |     4 | 3, 0           |

Reviewers logged 74 active findings and 119 set-aside candidates (zero withdrawn, zero open leads). Consolidation
yielded 68 deduplicated verified finding groups (merging `perm-whole-action/f2` into `perm-stream-id/f1`,
`perm-whole-action/f8` into `perm-stream-id/f2`, `perm-ui-input/f2` into `perm-whole-action/l1`,
`perm-replay-restart/f2` into `perm-ui-input/l1`, `perm-ui-input/f3` into `perm-replay-restart/l1`, and
`agent-run-adopt/f4` into `acp-failed-and-flags/f3`, plus corroborating candidates `agent-run-reap/c5` into
`acp-failed-and-flags/f2` and `agent-run-reap/c7` into `agent-run-delete/f3`), zero unverified-after-investigation
groups and 117 excluded candidate groups, with zero undispositioned, stale or conflicting records.

Two fresh-context independent drop-check consultations (outside `persistent-review`, using `gemini-4-neon` at high
effort) judged all 7 entries in `register.json` (`DR1`–`DR7`):

- `AGREE` (dropped / kept excluded): `DR1` (`acp-clear-restart/l1`, spec-accepted by `R-BPTZ2`/`R-BWGME`/`R-BQ832`),
  `DR2` (`agent-run-adopt/f3`, spec-accepted by `R-4RH4T`), `DR4` (`perm-whole-action/f7`, fully covered by
  `trailing-direct-agent-transcript-memory-and-drawer-bugs.md` `g21/f3` and unlanded
  `plans/queue/direct-agent-surface-and-composer.md` PR 06/07), and `DR7` (`agent-run-delete/c3`, spec-accepted
  candidate under `R-ZHVGQ`/`R-CYAAA`/`R-BQ832`).
- `DISAGREE` (retained and recorded in `highest`): `DR3` (`perm-whole-action/f6`, `R-2G0T3` states what is ignored
  without stating why), `DR5` (`perm-whole-action/f3`, >4 MiB `tool_call`/`tool_call_update` permission route is
  uncovered by `plans/queue/direct-agent-clear-recovery.md` PR 02; only the `session/load` sub-part is covered), and
  `DR6` (`acp-failed-and-flags/f2`, `plans/queue/direct-agent-runtime-stability.md` PR 05 does not cover
  `DirectStatus::agent_running()` arm order or `Link::Closed`/`close_if`).

Three non-`highest` findings were dropped without requiring the `highest` drop check: `agent-run-delete/f1` (`other`,
covered by `trailing-direct-agent-startup-reclaim-and-record-handling.md` `g16/f11` and unlanded
`plans/queue/direct-agent-supervisor-lifecycle.md`), `perm-ui-input/f1` (`other`, covered by
`trailing-direct-agent-composer-attachments-and-refusals.md` `g20/l3`, `trailing-blank-send-notes.md`, and unlanded
`plans/queue/direct-agent-surface-and-composer.md` PR 06/08), and `agent-run-adopt/f2` (`other`, filtered under
`FILTER.md`, "Rare, self-correcting glitches and imprecise diagnostics": suppressed duplicate warning log line only).

The queue extends 1 existing item (`trailing-sentinel-error-misclassifies-retained-failure.md`, `highest`, with
`acp-failed-and-flags/f3` and `agent-run-adopt/f4`) and adds 61 new items (14 `highest`, 4 `high`, 43 `other`). Per the
unattended bucketing rule, uncertain buckets were placed in the higher bucket with the uncertainty recorded in each
feedback file: `highest`/`high` for `acp-approvals-mode/l1`, `queued-prompts/f3`, `acp-failed-and-flags/f2`
(`highest`/`high`/`other`), and `acp-failed-and-flags/f5`; `highest`/`other` for `perm-stream-id/f2` +
`perm-whole-action/f8`, `perm-whole-action/l1` + `perm-ui-input/f2`, and `spec-mod-gui/f1`; and `high`/`other` for
`queued-prompts/f1`, `queued-prompts/f4`, and `agent-run-delete/f3`.

Private run `201be36a-7d6a-4d2b-a40b-2796a9d28d62` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`current.json`, `dispositions.jsonl`, `consolidated.json`, `register.json` (7 entries),
`check-1-supervisor-lifecycle.md` (session `967903b0-f2ac-48ef-9835-2c68764a90ad`), and `check-2-perm-whole-action.md`
(session `01b29a92-251d-47bb-bd34-5e47164dad21`). Each group directory holds `source.patch`, `manifest.json`,
`brief.md`, `findings.jsonl`, `record.json`, `progress.md`, `conversation_id` and the turn prompts, streams, replies and
`turnN.audit.json` reports (the highest turn is the final audit and empty discovery pass). Cumulative primary reviewer
usage across the 20 sessions (latest `result.usage` per session) was 14,222,135 uncached input tokens, 503,999,834
cache-read tokens and 2,290,944 output tokens (1,409,938 thinking).
