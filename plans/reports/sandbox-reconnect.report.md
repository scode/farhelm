## What this was about

While a sandbox or container is unreachable, deleting one session can mean removing the entire environment. If it
reconnected while the question was open, confirming could still destroy other sessions and their files.

## Things you should know

Farhelm now withdraws that offer when it sees the reconnect. It asks again about just the selected sessions and explains
that deleting the last one removes the environment. A click on the previous question sends nothing, even before the
screen updates. In a batch, other unreachable environments keep their own warnings.

An explicit Delete from Hosts still removes the whole environment. A reconnect cannot undo a deletion already accepted.

## Open questions and possible follow-ups

None.

## PRs

- [#6987](https://github.com/scode/farhelm/pull/6987/changes) asks again after a reconnect for single and batch Delete.

## Checks

All 188 focused GUI tests passed on the tree at `8a664976`. After the PR link and a wording fix, all 101 batch tests
passed again. The single-session and shared prompt results still apply because only batch help text changed in the app.
The tests cover a click before redraw, repeated disconnects, mixed batches and removal of the last session. An initial
fixture compile error and a test looking for a status message by the wrong selector were corrected before the pass.

Rust formatting, whitespace, spec structure, test delays, agent instructions and changelog checks passed. The spec
checker still reports 384 existing warnings. Markdown formatting passed outside the triage archive, where existing
entries have formatting differences and must stay unchanged. The full suite and screenshots were skipped because the
risk was in the timing of confirmation and the requests sent. The revised question uses the existing layout.

## Review

Independent review caught a missing follow-up question after a second disconnect. The fix and its regression test are
included. User-facing text review led to one wording fix. Spec review deferred to landing (#6855).
