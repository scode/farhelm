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

### Landing

I checked the reconnect change against the intervening changes on main. The new launch and restart warnings concern
requests already sent. The wait after an unanswered container creation applies to a pending container in Hosts. Neither
changes which sessions a Delete question covers. Checkout Trash has its own confirmation. Switching sessions and
cancelling file checks in chat don't authorize deletion. The rule lookup change brought the tests into review without
changing any rule.

On the aarch64 worker, `cargo nextest run --locked -p farhelm-gui --lib` with
`-E 'test(/session_list::|session_pane::|prompt::|environment_delete|bulk_tests|reconnect/)'` passed 1,473 tests on
`9bfabb36` (recorder `e4c7b9a8-c9eb-4873-8a9d-70174b949cc6`). After the corrections I widened the filter to
`-E 'test(/session_list::|session_pane::|prompt|environment_delete|bulk_tests|reconnect/)'`. All 1,713 passed on
`befd9f08` (`a840151d-2324-40dc-b3ec-ea4c5e163844`). I reran that selection after keeping the refusal visible in both
orders. All 1,713 passed on `ed1f6925` (`f059851e-0af5-4750-a8ca-70afe180c68a`). No run had runtime skips. I reused the
final result after clarifying the client spec. That edit only documents the case where the host connection drops before
the reply deadline.

`git diff --check`, `cargo fmt --all -- --check`, `python -B scripts/check-test-sleeps.py`,
`python3 -B scripts/spec-for check` (376 warnings) and `dprint check` on the changed Markdown passed. I compared the new
triage archive entry alone with dprint output to leave earlier entries untouched. I reused
`python3 scripts/check-agents-md.py` and `python3 releasing/check-changelog.py format` from `9bfabb36` because the fixes
changed no instructions, headings or fragments. I skipped the full workspace and screenshots. The changes concern when
an answer counts and which request goes out. The tests exercise those orderings directly with the existing prompt
layout.

The full independent review found two cases where the first Delete's reply arrived late. If the agent failed before the
new question opened, confirming after a reconnect could delete a later run instead. The retry now carries the failed run
from the row that supplied the question. A reconnect can also replace a warning before it appears on screen. The row
keeps the original refusal even if the follow-up opens or you dismiss it. That way you can see why the question came
back regardless of which arrived first, the reply or the reconnect. I also fixed the debug check that catches a
developer using automatic refresh in an inline prompt, which can't refresh. Fresh independent reviews checked the
corrections and the clarification to the client spec. The cross-plan review found no conflict.

For the earlier checks in the executor's report, `plan/sandbox-reconnect` identifies the 188 focused GUI tests as run
`e34a50ec-3bff-4628-9e3a-e5f76d59ce27` and the 101 batch tests as `a138f0c2-b96f-49fe-8187-f56364f7102a`. The record
doesn't give the exact commands. I used the fresh landing runs above for verification.
