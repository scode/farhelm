# Trailing code review checkpoint

Last reviewed commit: `f677bd92fbe8e8a2e05117c293808c31e9ce5f61`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through f677bd92

The review covers `c077ca07355ee7dc386d6da49e49b9c09bb02aa8..f677bd92fbe8e8a2e05117c293808c31e9ce5f61`. Of 106 commits,
20 touched product code, tests, executable tooling or the spec tree. The other 86 touched only excluded material. The
inventory classifies all 692 per-commit paths. The 332 in scope are preserved as per-commit patches, including Git
binary patches for the changed fixtures. The rest are plans and reports (162), review bookkeeping (87), TODO (23),
ordinary documentation (34), release prose (18), history (32) and workflow instructions (4).

All 37,066 patch lines (1,983,580 bytes) matched the delivery audits. Each Codex session used `gpt-6.3-astra` at high
effort. All 88 turns completed. Every group synthesized on turn 2, then searched until a pass found no new issue of
either kind. The search counts include reports later filtered or withdrawn and omit duplicates. No open leads, unread
ranges or outstanding questions between groups remained. These are source and contract checks only.

| Group                                                                                                                                            | Patch lines | Codex session                        | Turns | New per search                                  |
| ------------------------------------------------------------------------------------------------------------------------------------------------ | ----------: | ------------------------------------ | ----: | ----------------------------------------------- |
| link — ACP tunnel approval, terminal parity and revised link rules                                                                               |        1661 | 01a26874-b354-7362-ab7e-c111d2127b3b |     7 | 8, 5, 2, 1, 0                                   |
| badge — Experimental launch warnings, search, recents, radio and goldens                                                                         |        2582 | 01a26874-b37d-7e41-868d-a539ccf49c60 |     6 | 2, 2, 1, 0                                      |
| clear — New conversation input, attention, ACP driver, runtime and tests                                                                         |        4328 | 01a26874-b31b-7b00-bda9-5d071547662a |     9 | 9, 2 + 1 uncertain, 5, 1, 0 + 1 uncertain, 1, 0 |
| restore — Clear persistence, binary fixtures (git binary patches), reload, service and end-to-end tests, startup protocol and checkpoint changes |        3230 | 01a26874-b395-7bf0-a720-40fd9244144d |     8 | 3, 2, 1, 1, 1, 0                                |
| slash — Desktop slash command selection, keyboard, focus, prompt alignment and integration                                                       |        4127 | 01a26874-b36a-7261-af29-c613cc0791b6 |    14 | 3, 2, 5, 1, 2, 1, 1, 1, 1, 3, 1, 0              |
| send — Mid-turn sends, usage handling and early cancellation across client and server                                                            |        3493 | 01a26874-b379-72c0-b244-b4f7aca9463c |     6 | 5, 2, 1, 0                                      |
| ready — Startup and failure presentation, transcript, readiness and protocol refinements                                                         |        4020 | 01a26874-b382-77b1-be62-4cdf9ae113b9 |    11 | 5, 3, 2, 3, 2, 2, 1, 1, 0                       |
| queue — Discard queued ACP prompts on clear across protocol, runtime and desktop                                                                 |        3184 | 01a26874-b37e-7bc2-9ac8-228f9aa96593 |     6 | 3, 2, 1, 0                                      |
| agents — Codex Guarded review, OpenCode session routing, Claude stale waits and tests                                                            |        2264 | 01a26874-b39a-7ef2-a930-9f01659145b2 |     4 | 2, 0                                            |
| retire — Cursor retirement in product rules, storage, launch, legacy sessions, CLI, protocol and supervisor                                      |        3322 | 01a26874-b3a7-7590-b838-fd288efbebee |     6 | 1, 2, 1, 0                                      |
| picker — Cursor retirement in desktop launch, session actions, templates and goldens                                                             |        3411 | 01a26874-b3b4-73d0-bf4c-7fefec1ceba2 |     8 | 2, 1, 1, 1, 1, 0                                |
| drift — Cursor retirement across test tooling, drift and integration tests                                                                       |        1444 | 01a26874-b3bc-7e21-978e-b795458f2500 |     3 | 0                                               |

The reviewers logged 242 active findings and 225 candidates. Consolidation yielded 198 verified groups, 2 unverified
after investigation, 224 excluded and 26 rejected. No stale, conflicting or undecided records remained. The queue adds
145 items (33 highest, 11 high, 101 other) and extends 17. Related findings can share a file.

Nine fresh consultations checked 38 proposed exclusions (including four withdrawals) and two proposed priority
reductions. They agreed to 32 exclusions. Those include the early interrupts R-HCKBW covers, a corrected spec summary,
unchanged link behavior, an existing manifest report, the attachment plan, and cases matching the filters for rare
diagnostics, partial failures, upgrades or missing prerequisites. The two reports of a blocked queue after a failed
write (DR18 and DR19) stay together. The obstruction goes beyond an inaccurate status. I also kept the stale failure on
Restart, tunnel refusal, repeated-link preview and obscured prompt warning (DR28, DR30, DR34 and DR36). After this
range, bcc99b7af appears to address DR28 and DR36. I kept the findings at the reviewed revisions and flagged that later
change in both.

I kept the erased recovery notice at highest (DR12). Its first line can be the user's entire remaining copy. I accepted
the lower priority for an unchanged, explicitly warned clear becoming ready before redraw (DR14). I kept the higher
bucket where an established route could lose a conversation, grant permission or end work beyond the action shown. The
timing descriptions in R-BPTZ2 and R-5NHH8 alone did not settle those cases.

Two findings remain **unverified after investigation**. Both match the missing-route filter (DR25 and DR39) and stay in
the review evidence. In clear/l29 the driver can ignore a fresh conversation's command list during opening if the agent
never repeats it. The opening tests and fake agent supply no such ordering. In clear/l40 the first unrestricted mode,
reported only in an update, could incorrectly latch YOLO without a switch. The fake supplies the mode on opening and the
test repeats a known mode. The receiver code permits both sequences. Establishing either needs a supported agent's trace
or a guarantee about its initial reports.

Private run `f187755b-4a23-460b-8dec-d25b17040ee8` holds `commits`, `inventory.tsv`, `current.json`,
`dispositions.jsonl`, `consolidated.json`, `register.json` (40 entries) and `check-*/verdict`. Each group directory
holds `source.patch`, `manifest.json`, `findings.jsonl`, `record.json`, `coordination`, and the turn prompts, replies
and audits. For turn N, `turnN.audit.json` identifies the session, snapshot, lines and delivery evidence. The last turn
is the final audit and its reply records the empty search. Primary reviewer usage was 584,695,576 input tokens
(572,351,360 cached) and 710,900 output tokens.
