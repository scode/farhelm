# Trailing code review checkpoint

Last reviewed commit: `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through b0f61124

The review covers `ee83080ac531a020e31579c8274936a4ec8ba21a..b0f6112436cd59e7108ffe899fa2f1cc6779ddaf`. Of 124 commits
(0 merge commits), 19 touched product code, tests, executable maintainer tooling or the module spec tree: `#5917`,
`#5920`, `#5921`, `#5926`, `#5937`, `#5938`, `#5939`, `#5941`, `#5942`, `#5943`, `#5944`, `#5945`, `#5946`, `#5947`,
`#5948`, `#5949`, `#5950`, `#5952` and `#5954`. The other 105 touched only excluded material. The inventory classifies
all 533 per-commit paths. The 169 in scope are product code and tests (126), spec tree (38) and maintainer tooling and
configuration (5). The 364 excluded are plans and reports (238), review feedback queue (56), decision ledgers (30),
release prose (16), historical records (12), TODO, flake and bug records (5), effort briefs (4), ordinary documentation
(2) and agent instructions (1).

The review is complete and ended quiescent. The four groups ran as Claude Code `claude -p` sessions with
`claude-opus-5-6` at medium effort, the commissioning session's own configuration. The delivery audits matched all
11,950 mandatory patch lines (639,171 bytes) with no missing ranges, rejected packets or unfinished calls. Their only
`unrecognized` records were `system:status` stream records, which carry no tool output. Each group synthesized on turn 2
and ended with an empty discovery pass. `session-prompts-consent` needed four passes: turn 4 found `f5`, turn 5 found
`l2`, and turn 6 was empty. Reviewers read source and contracts only, apart from one passing run of the six `ReviewPage`
tests in `scripts/plans-landing/test-landing.py`. They read the governing rules in full but not every index-tier rule,
and several reported most of the helm's `sessions.rs` outside Replace as unread context.

| Group                                                                                                                   | Patch lines | `claude` session                     | Turns | New per search |
| ----------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| recipe-labels — recipe labels (#5917)                                                                                   |        2372 | 32239a8f-87ad-4504-abd3-feeb66b47baf |     3 | 0              |
| recipe-delete-and-disk — hosts blocking a recipe's delete, disk too small for its snapshot (#5920, #5921)               |        3761 | 16bb8e01-d7ae-4e16-91fa-1f9fa14ad710 |     3 | 0              |
| session-prompts-consent — session prompts and consent (#5937–#5939, #5941–#5943, #5945, #5952)                          |        2020 | 7d689a85-b766-4afa-80dc-d6b6ecc26528 |     6 | 0, 1, 1, 0     |
| settings-focus-terminal-tooling — Settings, voice, Trash, terminal links and tooling (#5926, #5944, #5946–#5950, #5954) |        3797 | fb223c89-fa61-4ca1-96e4-d8e96b35c6f6 |     3 | 0              |

Reviewers logged 12 active findings, all verified, and 39 open set-aside candidates. No finding was withdrawn or
lowered; the 5 withdrawn records are leads reopened under another ID. `f4` was recorded at the commissioner's request on
turn 4, from wording points the reviewer had set aside.

One fresh-context agent judged the drop register:

- `DR1` (`settings-focus-terminal-tooling/f1`, save-at-once switches in a host's settings act on an unshown value):
  `AGREE` for the six host switches, covered by the pending plan `act-on-shown-frame.md`; `DISAGREE` for the App
  section's automatic updates switch, which that plan leaves out. The commissioner dropped that remainder under
  `FILTER.md`, "Harm whose route is not established in shipped code": only the user's own press changes that value
  (`desktop/updates.rs`), and the checker did not consider it `highest`.
- `DR2` (`session-prompts-consent/f3`, late import, environment Delete and uninstall questions accept unseen answers):
  `AGREE`, covered by the same plan.
- `DR3` and `DR4` (`session-prompts-consent/f1` and `f2`, same-text failed runs): `AGREE`, accepted by the detail of
  `R-G7ACS` and `R-2PHC8`.
- `DR5` (`session-prompts-consent/c6`, a second quick Enter on the Trash and host removal questions): `AGREE` on the
  plan's coverage only, not on `R-YNKQ8`.
- `DR6` (`session-prompts-consent/l2`, Settings' delayed close question and the recipe editor's "Delete anyway"):
  `AGREE`, covered by the same plan.

`DR1`, `DR2`, `DR5` and `DR6` rest on `act-on-shown-frame.md` landing with its current scope. If it is dropped or
narrowed, those findings need recording.

The checker also noted that Settings' delayed close question starts on Save, although `R-DJG9G` says late questions
start on their harmless answer. The commissioner did not record it: Save keeps the user's edits, and `R-W310D` starts
the matching template question on Save on purpose. This is a judgment call that triage can revisit.

The queue adds 7 new items (1 `highest`, 0 `high`, 6 `other`) and extends none. The `highest` item,
`trailing-session-switch-keeps-shell-tab-link-press.md`, was raised from the reviewer's `other` because the same defect
on tab switches was `highest`; its file records the uncertainty.

Private run `e8b5f226-58d4-447b-8d4a-899122f1c799` holds the inventory, the group patches, manifests, briefs, findings
logs, turn streams, audits, dispositions, `consolidated.json` and `register.md`. Reviewer usage across the 15 turns was
3,191,812 uncached input tokens (cache writes included), 29,279,439 cache-read tokens and 271,750 output tokens.
