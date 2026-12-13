# Trailing code review checkpoint

Last reviewed commit: `fca597bcf592c2bdb32b49cc7ac4c7c090312381`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through fca597bc

The review covers `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381`. Of 94 commits,
32 touched product code, tests, executable tooling or the spec tree. The other 62 touched only excluded material. The
inventory classifies all 950 per-commit paths. The 447 in scope (297 product code and tests, 143 spec tree, 7 maintainer
tooling) are preserved as per-commit patches (40,570 raw patch lines; 40,750 lines / 2,187,416 bytes with commit
headers; 0 binary patches). The 503 excluded paths are review bookkeeping (317), plans and reports (111), release prose
(26), ordinary documentation (19), history (12), TODO and flake records (11) and workflow instructions (7).

All 40,750 mandatory patch lines (2,187,416 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 46
turns completed across 14 functional groups. Every group synthesized on turn 2, then ran discovery passes until an
explicit empty pass after its last cross-group input. The search counts list newly verified findings per discovery pass
(reopened `acp-attach` ran a second discovery cycle after `link-tunnel/f8`). No open leads, unread ranges or pending
cross-group inputs remained, and the run ended quiescent. These are source and contract checks only.

| Group                                                                                          | Patch lines | `agy` session                        | Turns | New per search |
| ---------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| acp-attach — ACP 32-file attachment limit before upload and product spec                       |        2310 | 99d799f0-ac2a-4914-9ff8-a65751225356 |     5 | 0, 2, 0        |
| opencode-release — OpenCode 2.x model choice and release-notes commentary tooling              |        1548 | a54539e2-b81d-4f36-992c-085ca223529a |     3 | 0              |
| grok-sup — Grok Build 2.x launch choice — supervisor layer                                     |        4259 | 9ea553e7-31d1-485c-92a9-cf5baa060898 |     3 | 0              |
| grok-core — Grok Build 2.x launch choice — product specs, proto, helm, and CLI                 |        4292 | f4be1c93-a4e4-458b-8ee8-088a3ca0c587 |     4 | 1, 0           |
| grok-gui — Grok Build 2.x launch choice — desktop GUI and goldens                              |        2255 | d71b9aae-728f-4e4a-874f-80448180677e |     3 | 0              |
| grok-tests — Grok Build 2.x launch choice — e2e tests, drift tests, and scripts                |        3029 | 67057d2d-ea3f-45c9-b14d-d5017ffba0c6 |     3 | 0              |
| visible-ctrl — Visible-control-actions consent fixes and Replace-with spec update              |        1846 | 3725d005-26f9-49ea-9d51-0f8ff77e40c6 |     3 | 0              |
| bulk-replace — Bulk replacement resume preservation and excluded-session guards                |        3984 | 8c536e5a-987f-4c4c-8531-e3fb9d9ff3e5 |     3 | 0              |
| tab-protect — Protect newly opened shell tabs during Delete and Replace                        |        3349 | f7fa819d-d4a6-46cc-aad0-d9ffef671718 |     3 | 0              |
| failed-run-sup — Bind failed-agent actions to displayed run — spec, proto, and supervisor      |        2937 | cf21f9d5-4142-4efe-8154-628f9e723d2f |     3 | 0              |
| failed-run-gui — Bind failed-agent actions to displayed run — helm, GUI, and e2e               |        2377 | 6b3c9624-350c-40c6-a1d8-7ee285883e05 |     3 | 0              |
| host-cleanup — Recipe Claude login cleanup, Mac uninstall mount guard, and security spec fixes |        1054 | 53f21f8c-d0af-4e0d-bca1-9ec8ba18d314 |     3 | 0              |
| ssh-creds — SSH host credential save, sync, delivery confirmation, and takeover retry          |        4400 | f824d1f0-7335-4c32-b128-cd5d05477a46 |     3 | 0              |
| link-tunnel — Formatted link spoofing, localhost/tunnel consent, and screen-reader warnings    |        3110 | e2fe5ba9-1d3b-4ebf-b86b-3f35585ffab4 |     4 | 1, 0           |

Reviewers logged 40 active findings and 67 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
38 deduplicated verified finding groups (with `grok-gui/f3` deduplicated into `grok-core/f2` and `ssh-creds/f1`
deduplicated into `host-cleanup/l1`), zero unverified-after-investigation groups and 67 excluded candidate groups, with
zero undispositioned, stale or conflicting records. The queue adds 32 new items (15 `highest`, 4 `high`, 13 `other`,
with `grok-gui/f1` and `grok-core/f3` sharing one file and `grok-core/l1` and `tab-protect/f3` sharing one new file
after #5366 closed `trailing-module-manifests-under-declare.md` on `main`).

Two fresh-context independent drop-check consultations (outside `persistent-review`, using `gemini-4-neon` at high
effort) judged all 4 proposed drops in `register.json` (`DR1`–`DR4`) and returned `AGREE` for all four: `DR1`
(`acp-attach/f2`, already covered by `trailing-direct-agent-composer-attachments-and-refusals.md` and
`TRIAGE_OUTCOMES.md:5474-5511`), `DR2` (`link-tunnel/f6`, already covered by
`trailing-direct-agent-link-detection-and-disclosure-bugs.md` and `TRIAGE_OUTCOMES.md:5380-5434`), `DR3`
(`failed-run-sup/l2`, `highest`, covered by unlanded `plans/queue/agent-run-cleanup.md` PR 03 and
`trailing-direct-agent-delete-skips-recorded-hosts.md`), and `DR4` (`grok-core/f1`, filtered by `FILTER.md` as an
unconfirmed non-first-class harness payload edge case with no established route).

Per the unattended bucketing rule, uncertain buckets were placed in the higher bucket with the uncertainty recorded in
each feedback file: `highest`/`high` for `host-cleanup/l1`+`ssh-creds/f1`, `visible-ctrl/f2`, and `link-tunnel/f2`;
`highest`/spec-boundary for `failed-run-gui/f1` and `failed-run-gui/f2`; and `high`/`other` for `grok-gui/f2` and
`link-tunnel/f8`. One retained item (`grok-tests/l1`) carries `likely` confidence pending live confirmation of whether
`grok` accepts a bare trailing `--`.

Private run `77f58fd5-a0cb-4808-9be0-ed27e884dd68` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`current.json`, `dispositions.jsonl`, `consolidated.json`, `register.json` (4 entries) and `check-1-gui.md` /
`check-2-sup-grok.md`. Each group directory holds `source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`,
`record.json`, `progress.md`, `conversation_id` and the turn prompts, streams, replies and `turnN.audit.json` reports
(the highest turn is the final audit and empty discovery pass). Cumulative primary reviewer usage across the 14 sessions
(latest `result.usage` per session) was 11,341,080 uncached input tokens, 385,205,275 cache-read tokens and 1,572,869
output tokens (1,011,069 thinking).
