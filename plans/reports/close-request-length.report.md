# Long permission requests in chat

## What this was about

When an agent asks permission to run a long command, the answer buttons can be in view while part of the command is out
of view in the scrollable text. Someone could approve it without realizing there was more to read.

## Things you should know

You chose to drop this report. I removed it from the queue and archived the decision. The behavior is unchanged.

## Open questions and possible follow-ups

None. The other two reports covered by the same decision have separate plans.

## PRs

- [#6873](https://github.com/scode/farhelm/pull/6873/changes) closes the report about long permission requests.

## Checks run, reused and skipped

I verified the single removal and checked that the other decisions stayed intact. The instruction and spec checks
passed. The Markdown formatter passed on the index, active ledger and new archive entry. Older entries have formatting
drift and are frozen. No test runs were reused. I skipped runtime tests because only records changed.

## Review gate

Opus High found no issues. I checked the final link and labels locally. An existing effort brief cites this report by
name. That name remains in the archive. Editing the brief falls outside this decision. Spec review deferred to landing
(#6855). No in-app text changed, so I skipped the wording review.
