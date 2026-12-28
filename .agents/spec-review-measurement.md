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
- SCOPE is `full` (ordinary full review or escalation), `delta` (ordinary scoped follow-up), `packed` (the 60K delta
  exception), `single` (one independent landing reader after delivery or the round's integration lead), `targeted`
  (additional interaction review), `audit` (sampled full pass alongside a single reader), or `retry` (replacement for
  missing coverage). Use separate pass labels for different scopes, even when concurrent. A new attempt gets a new
  label. For a policy skip use `skip none=skipped` and log why. A local correction with no new reviewer needs no row.
- Give one ID=RESULT argument per reviewer, including the lead. RESULT is the reviewer's headline outcome, one of
  `clean`, `fix`, `decision`, `incomplete` or `failed`. If the ID is unavailable use `unknown=RESULT`. Do not guess. For
  fixes, note in the existing private log which came from integration and which were already in the plan, where known.
  Note the times of concurrent validation and any wait on review alone, so we can tell what held up landing.

For landing and delta assignments add one line to the private log per pass from the routing already done:
`PASS bytes=N shards=N scope=S reason=... replaces=PASS-or-none`. Give the default listing's must-read plus legacy bytes
and default shard count, and link retries and fallbacks to the earlier pass. Use `unknown` for missing data. For a
single reader or specialist include the actual selected shard numbers and ranges. The recorder numbers assignments in
argument order. Its first row need not be routing shard 1.

For `cross`, record the independent lead as `single`, additional readers as `targeted`, replacements as `retry`, or a
bookkeeping close as `skip none=skipped`. Older rounds used `cross full`. Log the ranges, division of work, reason for
each extra reader or skip, and any interaction coverage reused in step 2. Never count a reused assignment twice. If a
later check exposes a missed interaction, name the original round and failed case in the current log. For a repair, log
the changed premise or the evidence for local verification per `.agents/spec-compliance-review.md`, "Repeating a
review".

For `cross` children only, instead of recording before the next push, record each child once after its last use, before
round-end, even if it worked across snapshots. Never record a resumed ID twice. If final usage is unavailable, record
the gap. A resumed child's active seconds include idle time between assignments.

For each independent cross-plan snapshot append this line to the private monitor log. Replace placeholders, using
`unknown` for missing evidence. Copy the four counts from the lead's first check JSON before filling gaps.

```
cross round=N snapshot=N hunks=N uncovered=N joins=N open_joins=N supplements=N new_inputs=N review_only_seconds=N
```

Count requests to complete missing coverage as supplements and requests due to changed inputs against the new snapshot
as new_inputs. Record child IDs and UTC validation and review finish times. Count only seconds when this review alone
held up landing, excluding overlap with validation, other reviews and repairs. Use zero for known full overlap. For each
interaction log who first found it (reader, supplement, monitor, plan review or later), the failed case or reason it was
harmless and whether the verdict changed. The coverage check gates review even if recording fails.

The script reads only the named child logs on this host. Run it promptly while the logs are available. A missing count
means the tool could not get reliable usage for that many reviewers. Leave it missing. If recording fails, note the gap
in the working log and proceed. Do not copy transcripts or search unrelated sessions for a replacement.

## Reading the results

Run `scripts/spec-review-cost.ts summary DIR_OR_FILE ...` with the plan and round directories of interest. For planning,
select individual `spec-cost-v1.planning.<slug>.<pass>.json` files from the planning host. Passing that whole directory
includes unrelated and abandoned drafts. Each file counts once. Compare the records with the expected plans, review
passes and shard counts in the logs. Entirely absent passes are invisible to the tool. Include failed and repeated work.
Keep shared round costs separate when attributing costs to individual plans.

Compare cache reads (`cached`), writes (`written`), other input (`input - cached - written`) and output separately. When
writes are unknown, report the combined non-read input instead. Compare compactions and review-only seconds alongside
these counts.

Input includes cached reads and writes. Output includes reasoning where the harness counts it. Totals cover only
measured children, exclude parent work, and are token counts, not prices. Active seconds count overlapping reviewer
lifetimes once within each reported group. Do not sum group times. Compare with queue timestamps and the monitor's
validation and wait notes to estimate how much time a change could actually save.

`trace.measured` counts samples with diagnostics. Older samples still contribute tokens and time. `compacted` counts
reviewers with at least one logged context reset, `compactions` counts resets and `peakInput` is the largest observed
single request's input including cache reads. `afterChars` counts characters (UTF-16 units) in tool output lines at
least 40 characters long after the first reset. `repeatedChars` counts the subset matching a line from any earlier
context exactly, including repeated copies. These are proxies for rereading. They miss reformatted text and unlogged
events, and include necessary rereads. Do not convert them into token savings.
