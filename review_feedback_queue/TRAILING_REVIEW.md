# Trailing code review checkpoint

Last reviewed commit: `e734645f07093eba5de0e895f525f62ace42e65b`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through e734645f

The review covers `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b`. Of 119 commits
(0 merge commits), 21 touched product code, tests, executable maintainer tooling or the module spec tree; the table
lists their PRs. The other 98 touched only excluded material. The inventory classifies all 685 per-commit paths. The 311
in scope are product code and tests (220), spec tree (89) and maintainer tooling and configuration (2). The 374 excluded
are plans and reports (214), review feedback queue (64), historical records (30), release prose (20), TODO, flake and
bug records (16), decision ledgers (16), agent instructions (5), ordinary documentation (5) and effort briefs (4).

The review is complete and ended quiescent. The eight groups ran as Claude Code `claude -p` sessions with
`claude-opus-5-6` at medium effort, the commissioning session's own configuration. The delivery audits matched every
mandatory patch line (31,275 lines, 1,723,012 bytes) with no missing ranges, rejected packets or unfinished calls. Their
only `unrecognized` records were `system:status` stream records, which carry no tool output. Each group synthesized on
turn 2 and ended with an empty discovery pass. Reviewers worked from source and contracts and ran no repository tests or
builds. They read the rules that govern their changes in full but not every index-tier rule or neighbouring spec
summary.

| Group                                                       | Patch lines | `claude` session                     | Turns | New per search |
| ----------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| acp-approvals (`#6002`, `#6022`, `#6030`, `#6033`, `#6035`) |        4809 | 829d3b8c-61d4-422d-8ebc-c81ebead83ce |     5 | 0, 1, 0        |
| direct-listing (`#6008`)                                    |        2767 | 1f1ac252-f210-41be-a43a-bef7609b5d51 |     4 | 0, 0           |
| direct-restart (`#6001`, `#6004`, `#6010`)                  |        3760 | 1545829a-da40-436b-9100-89d26bec7174 |     5 | 0, 1, 0        |
| prompt-ids (`#6026`)                                        |        4290 | 1b1dc031-4e80-4c46-91cb-d756b5ccc626 |     4 | 0, 0           |
| gui-prompts (`#6028`)                                       |        3947 | 6ab7ccea-17fc-4d18-b769-f3aa0a2c583a |     6 | 1, 1, 0, 0     |
| gui-consent (`#5993`, `#6006`, `#6009`, `#6024`, `#6027`)   |        3680 | d40ec69c-19e4-4f50-9b16-7d8eaeb5a8fc |     4 | 1, 0           |
| launch-options (`#6029`)                                    |        3479 | b49ecaab-d411-484b-ada7-111fd87df613 |     3 | 0              |
| helm-config (`#5995`, `#6003`, `#6005`, `#6007`)            |        4543 | ec19d355-32d9-4fb6-9073-cde19abed663 |     3 | 0              |

Reviewers logged 34 active findings and withdrew three records that later findings replaced (`direct-restart/c9`,
`helm-config/l1` and `helm-config/l2`). Three of the 34 duplicate items already in the queue (`DR11`). Two more are the
same defect as another group's finding: `prompt-ids/f2` as `gui-prompts/l1`, and `gui-prompts/l4` as `prompt-ids/f1`.
One finding, `direct-listing/l1`, stays unverified after investigation and is not queued (`DR10`). Several others are
only likely, and their files name the unverified premise. The commissioner turned one set-aside candidate,
`gui-consent/c6`, into an item after the drop check disagreed with setting it aside. Its reviewer's session was already
closed, so its log still calls it a candidate. The other 87 set-aside candidates stay in the logs.

Two fresh-context agents judged the drop register, one the approval entries and one the rest. "No route" means
`FILTER.md`, "Harm whose route is not established in shipped code":

- `DR1` (`acp-approvals/f1`, a tool message behind other text on its line; candidates `c4` and `c10` are variants):
  `AGREE`, no route, and outside `highest`.
- `DR2` (`acp-approvals/f2`, output lost between turns together with a refused `/clear`): `AGREE`, no route only.
  `R-2G0T3` describes this gap without accepting it, and the question about it in
  `plans/reports/lost-tool-details.report.md` stays open.
- `DR3` (`acp-approvals/f4`, an update for a tool call never announced): `AGREE`, no route, and outside `highest`.
- `DR4` (`acp-approvals/f5`, approvals that leave out `rawInput` and `_meta`): `AGREE` for the part `R-2G0T3` accepts.
  The conflict with `R-N40W8` is recorded.
- `DR5` (`acp-approvals/f6`, output lost under an older build): `DISAGREE`, so it is recorded.
- `DR6` (`acp-approvals/f7`, a request without a call ID): `AGREE`, no route.
- `DR7` (`acp-approvals/l1`, tool activity after a turn's answer): `AGREE`, no route.
- `DR8` (`direct-listing/f2`, Uninstall after a supervisor restart): `DISAGREE`, so it is recorded.
- `DR9` (`gui-consent/c6`, bulk Replace with open tabs and confirmations skipped): `DISAGREE`, so it is recorded.
- `DR10` (`direct-listing/l1`, a refused agent host keeping a sandbox running): `AGREE`, no route. `R-0AT2H` does not
  cover it.
- `DR11` (`gui-prompts/l3`, `l6` and `c4`): `AGREE`, already queued.
- `DR12` (`gui-prompts/c6`, a paste lost while a refused prompt returns): `AGREE`, under `FILTER.md`, "Rare,
  self-correcting glitches and imprecise diagnostics".
- `DR13` (whether losing a submitted prompt's text is outside `highest`): `DISAGREE` for `gui-prompts/l7` and
  `direct-restart/f5`, `AMBIGUOUS` for `gui-prompts/l1` and `l9`, so all four are `highest`. `AGREE` for
  `direct-restart/f1`, whose defect is the missing warning.

The queue adds 21 new items (5 `highest`, 3 `high`, 13 `other`). Five existing items gained new routes or evidence.
`trailing-bulk-replace-loses-unpublished-conversation.md` stays `highest` and
`trailing-closed-run-cutoff-retraction-maybe-sent.md` stays `other`. Following `DR13`,
`trailing-bind-run-clears-retracting-on-replacement.md` and `trailing-multiple-before-clear-in-flight-dropped.md` moved
from `other` to `highest`. `trailing-retracting-missing-before-clear.md` moved from `other` to `high`, to match the new
`trailing-cutoff-prompt-note-claims-not-received.md`, which has the same consequence.

Private run `49f55b64-44ef-47fe-afb9-c8dfd78b50e8` holds the inventory, the group patches, manifests, briefs, findings
logs, turn streams, audits, dispositions, `consolidated.json`, the coverage answers, and the drop register with its
verdicts. Reviewer usage across the 34 turns was 5,622,235 uncached input tokens (cache writes included), 65,872,138
cache-read tokens and 574,640 output tokens.
