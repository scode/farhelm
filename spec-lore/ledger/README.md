# Migration ledger

NOTE: This is provenance data for the move from the two root specs to the module spec tree, kept so that any rule's
origin and any old citation can be traced. The migration generated it, and it is frozen: the files its destinations
record are where rules were then, and they go stale as rules move, so `scripts/spec-for --old` takes each rule's current
file from the tree (where its `### R-XXXXX:` section is now) rather than from the recorded destinations. It is not a
source of rules.

## `old-index.jsonl`

One line per unit of the frozen old specs (`spec-lore/frozen/`): its source file, heading path, line span, the files and
rules it went to (`destinations`), every obligation of the unit (7,483 in all) with its final disposition, and a
retirement note. `scripts/spec-for --old` reads this file, taking each unit's text from the frozen copy.

An obligation's `disp` is one of these:

- `rule`: it became the rule in `rule`.
- `merged`: the same promise as another rule, the one in `rule`.
- `partial`: a residual rule (`rule`) that builds on another; `detail` names that base, the rule the residual rule's own
  text builds on ("Beyond R-XXXXX"), in the extraction's wording (`R-XXXXX`, `cites R-XXXXX`, `beyond R-XXXXX`, or a
  sentence) or, where the rule names more than one, one of them.
- `placement`: it decided where something lives, and became a manifest key in `file`.
- `enforcement`: an acceptance scenario or test list that became part of the `enforced_by` of the rules `detail` names
  (a bare rule ID, or prose naming the rules and often their tests); `file` is the spec file of the main one.
- `intro`: it became part of the opening prose of the spec file in `file`, not a rule.
- `history`: it went to the history file in `file`.
- `dropped`: a code doc comment states it with the same strength. `file` is that code file, and `detail` is the pointer
  object: `file`, `symbol`, `excerpt`, and `also` where a second place states it too.
- `drop`: nothing was kept, because it was a cross-reference to another unit's rule, a lead-in line, or a process the
  migration superseded; `detail` says which.
- `meta`: a statement about the old documents themselves (a stub heading's tombstone, a routing note), not a rule;
  `detail` says what it was.

A unit's `retired` is null when at least one of its obligations went to a rule (`rule`, `merged` or `partial`).
Otherwise it is `no live rule: ` followed by the unit's obligation dispositions, sorted and comma-joined
(`no live rule: enforcement`, `no live rule: history, placement`).

An obligation whose sentence was later split across rules keeps the main one in `rule` and lists the others in `also`
(I0045.7 and I0570.3); each of them is also in the unit's `destinations`, and `--old` shows them all in both directions.
Some `detail` fields name rule IDs that were pre-minted for an obligation and then merged into another rule; those IDs
never existed as rules.

The first build of this file skipped the 33 obligations the writers never gave a disposition, because the obligation map
had already sent them to drop or meta. The migration's review restored them with the dispositions above: 16 `dropped`
(the pilot writers' code pointers), 11 `drop`, 3 `meta`, 2 `intro` and 1 `enforcement` (P0585.1, acceptance item 12,
enforced by R-WN0VK like items 1 to 11).

## `conflicts.jsonl`

Every place the migration found two texts disagreeing about behavior. Most are two old texts; some are an old text
against the code, where one side has no `unit` and its `code` field describes what the code does instead (C01, C06, C17,
C20, C23, C30, C31 and C33, and the amendments NEW-8, NEW-10, NEW-11 and NEW-16, whose notes say so).

The base lines carry `cid`, `kind` (`behavioral`, `ambiguity` or `stale-mechanism`), the two sides `a` and `b` (unit,
obligations, rules, code), `evidence` and `note`. The migration settled no behavioral or ambiguity conflict: each became
an `open-question:` on the rules in its `open_question_rules`. Stale-mechanism conflicts, where one side describes
mechanism that has since changed, were corrected under the stale-mechanism exception of
`.agents/spec-compliance-review.md`, "Disagreements", and carry no open question: C03, C08, C09, C14, C20 and C30. C01
is stale-mechanism too, but its rule R-PWT2K kept an open question.

Lines with `"amendment": true` were added during the migration's review. They use their own fields and overlay the base
lines in file order, keyed by `conflict` (a base line's `cid`, or a new `NEW-n`):

- `change: new`: a conflict found during the review, with its obligations in `units` and its rules in `rules`; those
  rules carry the open question.
- `change: add_rule`: the rule in `rule` joined the conflict.
- `change: reclassify`: the conflict's kind became `to` (C24, now behavioral).
- `change: misclassified`: not a conflict after all. C35 is the one case: its open questions were removed from the rules
  its note names, so its base line's `open_question_rules` no longer applies.

C35's note ends with a maintainer confirmation that was still pending when the ledger froze. Pending confirmations like
it are not tracked here; the migration's final summary lists them.
