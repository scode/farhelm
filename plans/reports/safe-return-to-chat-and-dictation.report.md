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
