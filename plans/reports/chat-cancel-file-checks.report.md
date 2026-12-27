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

### Landing

The independent cross-plan and full spec reviews found no conflict. Tab now moves focus to permission answers inside
chat. Switching to a shell tab or another session still hides chat, even with the new quick switcher. That stops the
hover check. Copying a recovered first message can still supersede a copy from chat, as any later clipboard write can.
The changes to Checkout Trash and container deletion don't affect file checks.

The aarch64 test worker passed all 3,986 selected tests on the combined tree at `4db08880` with no runtime skips.
Recorder run `c1a27656-b6c0-40b1-8f04-2aa1350c9da5` ran
`cargo nextest run --locked -p farhelm-gui -p farhelm-helm --lib -E 'test(/direct_agent|file_link|quick_switcher|session_list|trash::|templates::|podman|container|launcher::/)'`.
The fixtures cover the shared selection, cancellation and cleanup paths. I skipped live agents and the full workspace
because the changes stay within those paths and the rule lookup tool.

`python3 -B scripts/spec-for check` passed on each rebased plan (382 warnings on the first four, 376 on the last). The
combined tree passed all 239 tests in `python3 -B scripts/test-spec-for.py`, `git diff --check`, `dprint check` on
changed Markdown, `cargo fmt --all -- --check`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check` and
`python -B scripts/check-test-sleeps.py`. I reused these results where only plan bookkeeping changed.
