### What this was about

After leaving an approval, pressing Enter could send an unfinished chat draft or answer, stop a turn with unsent
answers, or discard speech. A separate timing problem could hide the only warning that a recording would be lost on
Quit. This plan covers the four follow-ups adopted after the earlier focus and recording fixes.

### Things you should know

If you left a draft or answer field that’s still available, you return to it with the cursor in place. Enter there still
does what it normally does, including sending a draft. If the previous control is gone or would discard work, Farhelm
prefers a safe place in the same editor. In chat the fallback is the question frame for a question you started
answering, or the transcript for a draft or untouched question. Enter at either fallback sends nothing. Only in that
case do you need to move back to send. This also works when chat first appears as a dialog closes.

The same protection follows Add host opened from an approval through setup, a refusal that reopens Add host and a
request expiring under Quit. Returning to a terminal still lets Enter run a command. You can still cancel live dictation
deliberately with Cancel or Escape, including when adding to an earlier recording.

If saving fails while you press Hide notice, the warning stays visible even if Farhelm learns of the failure before it
redraws. Hide notice keeps keyboard focus. A fresh press can hide the warning, and quitting can still lose the unsaved
audio.

### Open questions and possible follow-ups

The keyboard shortcuts page says Escape returns focus where it was. The next docs refresh should mention the exception
for dialogs opened from approvals. Returning to a button that would discard work can put focus on the question or
transcript instead. This plan excludes website edits.

### The PRs

- [#7496](https://github.com/scode/farhelm/pull/7496/changes) keeps a new recording warning visible through a click.
- [#7500](https://github.com/scode/farhelm/pull/7500/changes) restores focus safely after approvals and host setup.

### Checks run, reused and skipped

The Linux worker ran selected GUI tests through `python3 scripts/record-test-run.py` and
`cargo nextest run --locked -p farhelm-gui --lib`. Each draft has the same file contents as its final tested revision.

- Recording notices and voice controls at `b3e1341f` passed 157 of 157 (`580502dd-2570-42e2-aa0e-e7f5c4cb1623`).
- Approvals, dialogs, chat and voice at `a96d5e69` passed 820 of 820 (`64a67e29-c8f3-443d-86a4-75b159f0c3d1`).
- After review, the expanded selection at `0e4c2092` passed 910 of 910, including focus recovery on the first frame,
  Quit over Add host in chat and terminal, and continued dictation (`9c0ade84-a571-4ce5-a697-9b22383ca3a0`).

Formatting, whitespace, instruction links, TODOs, changelog and test-delay checks passed. The spec checker reported 369
warnings and no errors. I skipped the full suite and screenshot tests because the changes concern input timing and
focus, with no layout changes. The GUI tests simulate the inputs and recording failures.

### Review gate

Opus reviewed both drafts at high effort. The second review caught a gap when chat first appears after a dialog closes.
I corrected the fallback, extended the tests and clarified the button documentation and release note. Opus verified the
corrections. No in-app wording changed, so the text review did not apply.

Both reviewers found the combined changes compliant with the specs at `081bf623`. The keyboard shortcuts note above came
from that review.

### Landing

The rebase kept Claude’s dictation restriction alongside the new recording warning. The Settings changes in this round
affect ordinary saves. They leave the special return from an approval in place.

The independent review found that Queue could disappear as a turn ended and hand focus to the prompt before the app
noticed the missing button. Escape from a card could also lose track of the previous control before the first redraw.
The landing fix keeps the return protected through that redraw, including when Queue, Copy or Cancel Replace goes away.
The follow-up reviews caught two more timing cases. A chat can gain an attachment while focus returns, and a terminal
must get the first key even before the screen redraws. The final change waits only where the chat needs the new frame
and passed independent review of the changes.

This round covered approval and dictation controls, recipe imports, Mac removal advice, launcher setup, marked actions,
CLI prompt paths and retries, and Settings feedback. I ran full independent spec reviews on each rebased plan and
checked how the changes work together, including the Claude work on main.

On Linux x86-64, `python3 scripts/record-test-run.py` recorded two runs of
`cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib -E '<selection>'` with four slots and no retries.
The first passed 3,164 tests at `bc1cf4b5` (run `77397d34-388d-4e55-9790-4f4e453e532e`). After the landing fixes I reran
the selection and added permission Copy, steering and chat questions. All 3,270 passed at `aed379d0`, the same tree as
`04224be1` (run `210e074d-c9fb-43fb-a439-078cff66e761`). No selected test skipped at runtime. The final selection was

`test(/^installation::/) | test(/^settings::/) | test(/^launcher::/) | test(/^operations::/) | test(/^session_list::bulk/) | test(/^session_list::marking_tests::/) | test(/^approvals::/) | test(/^session_pane::/) | test(/^voice::/) | test(/^focus/) | test(/^layers::/) | test(enter_on_a_recent_setup) | test(approval) | test(dictation) | test(credential_delivery) | test(recording) | test(return_focus) | test(permission_copy) | test(steering) | test(/^direct_agent::tests::questions::/)`

The final tree passed `git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown, the test
delay, instruction, TODO and changelog checks and `scripts/spec-for check` (370 warnings, no errors). I used no earlier
test results in place of these runs. I skipped unrelated suites and screenshots because the fixes concern input timing
and a warning outside the captured scenes. The Mac change is advice only, so I didn’t install or reboot. The CLI plan
changed only written rules.
