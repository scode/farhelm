# Measuring plan reviews

Count real review assignments so we can tell which reviews cost time and tokens and what they catch. Only the caller
records them. Do not start a reviewer, wait, retry a review, or delay delivery or landing for measurement.

## Recording a pass

Keep the native child IDs alongside the findings paths in your private working notes when launching. Use the Codex child
thread UUID or Claude Code agent ID (starts with `a`), never the parent's ID. For Codex, ask each child in the original
prompt to include its own `CODEX_THREAD_ID`, if available, in the private handoff. After each pass, before the next
ordinary records push, run once from the checkout root, in shard order:

```
scripts/spec-review-cost.ts record DIR STAGE SUBJECT PASS SCOPE ID=RESULT ...
```

- For `planning`, use the private host-local directory `~/.fh-records/review-cost` (expand to an absolute path).
  Planners have no claim and cannot write the plan record. For `execution`, use `notes/` in the plan record. For
  `landing` and `cross`, use the round record's top directory. Use the directories already opened by the flow. The usual
  records pushes carry the latter two directories. Never copy measurements into reports, PRs or goals.
- SUBJECT is the plan slug. For the independent cross-plan review (`cross`) or one review of several plans' corrections
  use `round-N` and name the covered plans in the private round notes. Count shared work just once.
- PASS is a unique label within that stage and subject, e.g. `claimid-01` or `round-72-02`. Use lowercase letters,
  digits and hyphens. Record each routing command's group separately when it has separate reviewers. Count each reviewer
  once, including when one covers multiple commands. Use the same label and arguments after a resume for a pass already
  recorded.
- SCOPE is `full`, `delta` (scoped follow-up) or `retry` (replacement for missing coverage). A new attempt gets a new
  label. For a policy skip use `skip none=skipped` and log why. A local correction with no new reviewer needs no row.
- Give one ID=RESULT argument per reviewer, including the lead. RESULT is the reviewer's headline outcome, one of
  `clean`, `fix`, `decision`, `incomplete` or `failed`. If the ID is unavailable use `unknown=RESULT`. Do not guess. For
  fixes, note in the existing private log which came from integration and which were already in the plan, where known.
  Note the times of concurrent validation and any wait on review alone, so we can tell what held up landing.

The script reads only the named child logs on this host. Run it promptly while the logs are available. A missing count
means the tool could not get reliable usage for that many reviewers. Leave it missing. If recording fails, note the gap
in the working log and proceed. Do not copy transcripts or search unrelated sessions for a replacement.

## Reading the results

Run `scripts/spec-review-cost.ts summary DIR_OR_FILE ...` with the plan and round directories of interest. For planning,
select individual `spec-cost-v1.planning.<slug>.<pass>.json` files from the planning host. Passing that whole directory
includes unrelated and abandoned drafts. Each file counts once. Compare the records with the expected plans, review
passes and shard counts in the logs. Entirely absent passes are invisible to the tool. Include failed and repeated work.
Keep shared round costs separate when attributing costs to individual plans.

Input includes cached reads and writes. Output includes reasoning where the harness counts it. Totals cover only
measured children, exclude parent work, and are token counts, not prices. Active seconds count overlapping reviewer
lifetimes once within each reported group. Do not sum group times. Compare with queue timestamps and the monitor's
validation and wait notes to estimate how much time a change could actually save.
