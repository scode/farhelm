# Screen reader announcements in open chats

## What this was about

A screen reader user waiting in an open chat might miss a question or permission request. The session stays quiet, and
the next key they type could answer a request they never heard.

## Things you should know

You chose to drop this report. I removed it from the feedback queue and archived the decision. Farhelm behaves as
before. That leaves the possible missed announcement and unintended answer unchanged. Actual speech remains untested.

## Open questions and possible follow-ups

None. The two other reports from the same decision have separate plans.

## PRs

- [#6869](https://github.com/scode/farhelm/pull/6869/changes) closes the report about open chat announcements.

## Checks run, reused and skipped

I checked the diff for the single removal and preserved decisions. The instruction and spec checks passed. The Markdown
formatter passed on the index, active ledger and new archive entry. The full archive still fails on older entries, which
I left alone to preserve unrelated records. I reused no test runs and skipped runtime tests because only records
changed.

## Review gate

Opus High found no issues. I verified the subsequent PR link locally. Spec review deferred to landing (#6855). I skipped
the wording review because no in-app text changed.
