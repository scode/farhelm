## What this was about

The review queue holds problems that code reviews found and nobody has fixed yet. On 2026-12-24 you went through part of
it and dropped 197 of them, through eight answers:

- 90 rare and harmless glitches
- 38 that were wrong (7) or already decided (31)
- 26 about tests that can't catch what they claim to
- 16 about agent behavior that no agent has been seen to show
- 12 very rare cases whose result would be serious
- 8 faults in your own tools
- 6 internal loose ends
- 1 about stray input

They still sat in the queue as if they waited for a plan. This plan took them out, all in one pull request, as you
asked.

Nothing changes for someone using Farhelm.

- All 197 decisions moved from the open ledger to its archive. Each is unchanged, apart from the line that says what
  became of it.
- Their 197 files and their entries in the queue's index are gone. None had been removed earlier.
- 839 findings remain in the queue, and the index lists each of them.
- One comment on a test pointed at a dropped finding. It now points at the note in the code that explains the same
  leftover.

## Things you should know

- **Almost all dropped findings describe something real.** Only 7 of the 197 were found to be wrong. 31 more repeat
  something you had already decided to live with. The rest are only not worth your time now. The archive keeps each
  one's assessment and your answer. From now on the full text of a finding is only in the repository's history.
- **One promised rule sentence is still to come.** With the answer about wrong or already decided findings you also
  approved a sentence for the rule on link warnings. It isn't part of this plan. The decision on another finding still
  carries it, and that one has no plan yet (`dot-lookalikes-missing-from-table.md`).
- **Other records still name some dropped findings.** Council decisions, earlier plans, a report, the review history and
  eight findings that remain in the queue do. I left them alone, as the plan says, because they are records. The names
  can be looked up in the archive.

## Open questions and possible follow-ups

None.

## The PRs

- #6162: drop the 197 settled findings from the review queue.

## Checks

Run:

- A comparison with the starting commit: every decision is in exactly one of the two ledgers with the same text, exactly
  the 197 selected findings' files and index entries are gone, and the index matches the files that remain. The code
  reviewer repeated this with a script of their own and got the same result.
- `cargo fmt --all -- --check`, `scripts/spec-for check` and `scripts/check-agents-md.py`: passed, with no errors.
- `dprint check` on the open ledger and the queue's index: passed. The archive doesn't pass it, as before this change.
  The added entries do.

Skipped:

- All product tests. The only change in the code is a comment on a test.

## Review gate

- Code review (Opus, high effort): no findings.
- Spec-compliance review of the whole change: reviewed clean at the delivered revision. No rule, script or code comment
  refers to a dropped finding any more.
- The review of in-app wording was skipped, because no text in the app changed.
