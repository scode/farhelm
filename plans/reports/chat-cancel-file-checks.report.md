### What this was about

Hovering over a file path in chat asks the host to check it. A switch to a shell tab could leave the check running
indefinitely because the chat might never draw again. You asked to cancel that check at the switch.

### Things you should know

Leaving chat now cancels the check, even if it was about to start. If you return to the same path, Farhelm waits for a
fresh answer. A late reply from the old check can't make the path clickable. Downloads and copies you started keep
running.

### Open questions and possible follow-ups

None.

### PRs

- [#6980](https://github.com/scode/farhelm/pull/6980/changes) cancels file checks when you leave chat.

### Checks run, reused and skipped

- On Linux,
  `cargo nextest run --locked -p farhelm-gui -E 'test(/hiding_chat|hover|parked_chat|checked_path|dimmed_chat|terminal::files::|tunnel/)'`
  passed 289 tests on 76f9608a (dcc10cc9-29d6-4c42-9036-4798084c42e4). After strengthening the test, I reran the same
  selection on 75983b4f, identical to the PR tree at 9564b8ea (9c974d4a-6702-47bd-b616-1fb0ffbe09ff). All 289 passed
  again. Both runs used four slots and no retries. A simulated host held the old reply across the switch. Separate tests
  checked that hiding chat keeps a pending copy and download alive.
- Formatting, whitespace, instruction, changelog, test delay and TODO checks passed. The spec checker reported 384
  warnings and no errors. I reused the tests from 9564b8ea after a comment-only edit and rechecked formatting,
  whitespace and spec coverage. I skipped screenshots and broader system tests because the change affects only when the
  desktop starts and cancels a check, with no new layout or host behavior.

### Review gate

Opus High flagged a test that could pass if the pointer missed the file. The test now verifies the path first. No in-app
text changed, so I skipped the wording review. Spec review found no compliance issues on 9564b8ea. I clarified one
comment about copying from the host and verified it locally at c6a84e96.
