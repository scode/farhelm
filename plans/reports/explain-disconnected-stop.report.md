## What this was about

In the desktop chat editor, if the connection dropped mid-turn, pressing Escape or Ctrl+C to stop it could leave the
user wondering whether the agent had stopped.

## Things you should know

Farhelm now says which key failed to stop the agent and why. It sends nothing and never tries again on reconnect. If you
pressed Stop before the connection dropped, you may also see a separate note that the earlier stop may not have gone
through. Both can be true. The new warning stays through a quick reconnect so you can read it. Editing the draft,
sending a message or stopping the agent clears it.

The warning depends on what was on screen. Escape still puts a form away or asks for a waiting message back first.
Ctrl+C still copies selected text or clears a draft first. A pending approval can cover a permission question without
preventing you from stopping a running turn.

## Open questions and possible follow-ups

No decision needed. The separate plan `explain-queued-turn-waits` covers why a message waits after Stop and how to tell
that a take-back is in progress. I left those parts of the feedback open because this change covers only a failed stop
while disconnected.

## PRs

- [#7080](https://github.com/scode/farhelm/pull/7080/changes) explains when a disconnected session could not send Stop.

## Checks

I ran the direct-agent GUI tests to cover the real keyboard paths, reconnects and warning display.

`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Direct chat controls' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`

- `76d66be2-83c2-4378-8fc1-0ff2eff8b772` passed all 1,167 selected tests at `5d7b05a3`.
- `ee32ebae-4422-4038-afd0-4baa5f3fdbf2` passed 1,169 of 1,170 at `48f50a5f`. A new test expected an approval card to
  block a turn stop and lacked the approvals collection. I separated inactive and hidden chats from the approval test
  and checked both a turn and a permission question.
- `28b38ab6-72c3-4774-bab5-6f2b7bdfb343` passed all 1,173 at `cc02a594`, including a redraw replaced before
  presentation. I reused that result for unaffected tests after the wording change.

I ran the focused regression cases after correcting the approval test and again after changing the warning text.

`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Offline stop regressions' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::tests::action_notes::offline_stop_/)'`

All seven passed at `7e94588e` in `39fe019d-21e6-4161-be8e-586a8b58b84c`. All eight passed at `3c6d4c45` in
`6fb7c943-ce69-40bc-941e-8191668b7ed3`.

Only a line wrap in the test changed after that run, so its result still applies.

`cargo fmt --all -- --check`, `dprint check` on the configured Markdown files, `git diff --check`,
`scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`, `scripts/todo-picker.py check`,
`releasing/check-changelog.py format` and `scripts/spec-for check` passed. Spec warnings concerned existing rules. I
skipped wider suites because only the desktop editor changed. The tests checked rendered text and its screen reader
announcement.

## Review gate

Opus caught missed warnings after a previous take-back and when automatic retries end. I corrected those cases.
Independent spec review and two rounds of review of the fixes verified the approval and presentation behavior. The last
review was clean. I applied both wording suggestions to use “session” and verified the copy changes locally.
