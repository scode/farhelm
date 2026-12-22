### What this was about

When you dictate a prompt to an agent running in a terminal, Farhelm uploads the recording, pastes a short instruction
with the file's path, and presses Enter for you. It leaves Enter to you if you typed something or opened a dialog in the
meantime, because Enter would then submit your own text or land somewhere you didn't intend.

That check started too late. The recording pill disappears as soon as you send, but macOS can take a moment longer to
deliver the last bit of audio, and Farhelm only began watching once it had arrived. If you typed or pasted into the
terminal in that gap, or a dialog opened and closed, Farhelm didn't notice and still pressed Enter. Your half-written
text went to the agent together with the voice prompt.

You decided in triage to start the check when you send, and to say so in the voice dictation rule. Farhelm now does that
for all three ways to send: releasing the held key, pressing the shortcut again, and clicking Send. The prompt itself is
still pasted, as before; only the Enter is held back.

### Things you should know

- At the ten-minute limit Farhelm sends the recording by itself, so there is no moment when you pressed Send. There the
  check still starts when the recording is handed over for upload, as you decided. Text you type just before that
  handover can still be submitted with the prompt.
- Text you type before you send is not covered. Hands-free recording leaves the terminal usable on purpose, and anything
  already on the input line when you send is still submitted with the prompt. That was so before.
- If the microphone fails right after you send and there is earlier audio to keep, the recording goes back to waiting
  for another microphone. The check then starts over with your next Send. Otherwise anything typed while the recording
  was paused would have stopped that prompt from ever submitting itself. The plan didn't mention this case.
- Dictating to an Antigravity (ACP) session is unchanged. It decides from your draft as it is when the upload finishes,
  so it never had this gap.
- The rule's summary and detail are the plan's text word for word (R-D30DP).
- There is no new changelog entry. Voice dictation has only been in the 0.48.0 release candidates, so its unreleased
  entry got a sentence instead.

### Open questions and possible follow-ups

- The docs page on working in a session says Farhelm presses Enter only if you didn't type or open a dialog "while
  uploading". The check now starts a little earlier, when you send. I left the page alone because plans don't edit docs
  pages; the next docs refresh will see the changed rule and changelog text.
- The TODO entry about dictation and held link presses now covers only the link presses. That half has its own plans in
  the queue.

### PRs

- [#5948](https://github.com/scode/farhelm/pull/5948/changes): the earlier check, the rule and its tests. It also
  removes the review finding from the queue, archives its triage record and shortens the TODO entry.

### Checks

- Run: the 88 voice tests of the desktop app, passing on the final code apart from one comment reworded afterwards
  (recorder run `e98266d1-2d14-494a-b9d6-2626eabed468`). Five of them are new. The command was
  `cargo nextest run -p farhelm-gui --lib --locked`, filtered to voice.
- Run: the new tests with parts of the fix taken out, to show that they catch the problem. All failed as they should:
  - ignoring the check made at Send, three tests fail because Enter is sent (recorder run
    `8f2c0a20-0102-4ccc-855b-56c9da3d836f`);
  - keeping the first check after the microphone fails, one test fails (recorder run
    `94f0d1ed-8950-42ea-ab01-10fceef59057`);
  - letting a second Send, pressed while the first is still finishing, start the check over, one test fails (recorder
    run `707f4ad4-6f71-49b1-9a09-f72b7472e214`).
- Run, all passing: `cargo fmt --check -p farhelm-gui`,
  `cargo clippy -p farhelm-gui --all-targets --locked -- -D warnings`, `scripts/check-test-sleeps.py`,
  `releasing/check-changelog.py format`, `scripts/spec-for check` and `scripts/todo-picker.py check`.
- Reused: none.
- Skipped: a real recording on a Mac. The tests use a stand-in microphone that holds back the last audio for as long as
  a test needs, which is the only way to hit the gap reliably.
- Skipped: the reference pictures, because nothing the app draws changed. Also the rest of the desktop app's tests and
  the helm, supervisor, browser and installer tests, because the change is limited to sending a voice recording to a
  terminal.

### Review gate

- Code review (opus, high): no defects in the app. Three small findings in the tests, all fixed: nothing tested a second
  Send, one comment was inaccurate, and a failure didn't say which case it came from.
- Spec-compliance review: reviewed, then corrected locally. The one finding was a code comment that said an Antigravity
  (ACP) session keeps nothing to compare with. It does note one thing when the upload starts, but only to tell whether
  you left the session or it disconnected before the upload finished. Whether your draft is in the way is still decided
  when the upload finishes, as described above. I reworded the comment without another review, since no code or rule
  changed.
- User-facing text review: skipped, because no text in the app changed.
