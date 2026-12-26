## What this was about

An agent can leave a build or a server running after it finishes a turn or exits. Restart can stop that work even when
it resumes the conversation. The old help explained resuming the conversation and left out the risk to the job.

## Things you should know

You chose to explain this in the existing help. Restart, Restart with and the action for marked sessions now warn about
background jobs even when the agent is idle or has exited. Separate terminal tabs keep running on Restart. The marked
action can also Replace sessions, so its help explains that Replace can stop jobs too and closes those tabs.

The warning is in hover and screen reader help. Someone who clicks directly can still restart an idle or ended agent
without seeing a question. Cleanup and the conditions for asking have not changed.

## Open questions and possible follow-ups

None.

## PRs

- [#6886](https://github.com/scode/farhelm/pull/6886/changes) explains which jobs Restart can stop.

## Checks run, reused and skipped

- On Linux, the test recorder ran `cargo nextest run --locked -p farhelm-gui --lib` with four slots and retries off. The
  first run covered restart, the launcher, session list and session pane (ec602939-8e7e-4298-b5a8-6750f1d45870, 2,353
  passed). After review, the restart, context menu, recovery card, header, marked action and launcher search tests
  passed on d175a643 (ac1204d2-118a-49b1-b9f2-f6e092d93eb5, 472 passed). Neither run reported runtime skips. After the
  final wording edit, the same 472 passed on bb851db3, the identical tree to b36cf51f
  (fcd0f80c-6f3e-45c7-9362-b6a8e7b82469), with no runtime skips. No tests reused.
- Rust formatting, Markdown formatting of the changed text, changelog, agent instructions, test delays and spec checks
  passed. The spec checker reported 385 warnings and no errors. Only the new archive entry was checked for formatting
  because older entries have unrelated formatting differences.
- Skipped live agents, the full suite and CI. The change concerns help text and leaves process handling alone. The tests
  inspect the help and spoken text. I skipped screenshot comparisons because the existing scenes do not show this hover
  help at the minimum window size. The warning uses existing paragraph help without a line limit. I saw no evidence of
  clipping, but the tests do not establish where that tooltip fits at the smallest window size.

## Review gate

Opus High found four minor issues. I clarified the difference between Restart and Replace, checked the marked menu and
recovery card, tested idle and exited agents independently and updated stale test descriptions.

Spec review deferred to landing (#6855). The change follows the approved plan, so the landing monitor will review the
rebased change.

Gemini 4 Neon High via Antigravity suggested explaining Restart before Replace to match the button. I applied that
wording fix and checked the result locally.
