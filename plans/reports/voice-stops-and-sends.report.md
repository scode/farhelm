### What this was about

Dictation on a Mac did not always do what the screen said. A prompt you had dictated could be typed at an agent whose
session already read as ended. In the chat view, it could send itself into the new conversation after `/clear`. If macOS
never finished closing the microphone after Send, nothing said what became of your prompt, and the dictation shortcut
stayed dead. Using Right Option to type a character in a shell tab left a dictation message on screen for eight seconds.
Settings accepted the keys for Undo and Redo as the dictation shortcut, and pressing one in the prompt editor then
started the microphone instead of undoing or redoing. And a microphone name or error in Hebrew or Arabic was joined to
Farhelm's words as plain text, against Farhelm's rule for text from outside. On 2026-12-24 you decided to fix the first
five. The sixth was recorded without asking you, because the rule already requires it. This plan does all six. Dictation
has not been in a release yet.

### Things you should know

**When Farhelm sends or types nothing**

- If the session's status says that the agent has ended when the upload finishes, Farhelm types nothing and keeps the
  recording at its session. Send then uses the copy already uploaded.
- After a Restart, the status can go on saying "ended" for a moment. A prompt that arrives in that moment is kept with
  the words "Not sent because the session's status showed the agent had ended.", which stay true although the agent is
  running again. Pressing Send again sends it. Where the terminal or the chat itself lost its agent, the words are still
  "Not sent because the agent ended."
- The new message is saved with the recording as a new kind of reason. An older development build doesn't know it, so it
  doesn't offer such a recording, but it leaves the files alone. No released version is affected.
- If you run `/clear` after Send, the prompt waits in the message box. If the new conversation opens before the
  microphone has closed, the recording is kept instead, for you to send again.

**A microphone that doesn't close**

- Ten seconds after Send, Farhelm says so, sends nothing and keeps the recording. Its last moment may be missing. If
  something was heard, the message says that it is kept, and to send it before quitting Farhelm. If nothing was heard,
  it says that nothing was recorded.
- Nobody has seen macOS hang there, so this is tested only against a simulated microphone. Whether macOS lets you open
  another microphone while one is stuck is not known, and I know of no way to make it hang on purpose to find out.
- The automatic stop at ten minutes of audio has no such limit, as the plan decided. Its controls stay on screen, and
  Send there starts the ten seconds. That last part has no test of its own: until the microphone reports that it has
  closed, Farhelm can't tell an automatic stop from an ordinary recording, so Send takes the same path in both, and that
  path is tested.

**The dictation message after typing**

- The message still appears when you press the key, and goes when another key joins. One departure from the plan, with
  no effect you can see: clearing the message reuses the code that cancels a recording. The plan ruled that out because
  it used to lose the reason why an earlier recording ended. It no longer does.

**Microphone names**

- **#6482 is larger than its limit, and was accepted at that size.** The triage limit was about 100 lines. The change
  adds 112 lines and removes 63, so about 175 changed lines, 38 of them its test. This plan stopped to ask, and the
  agent that lands the plans accepted the size on your behalf. It records such calls in TODO.md for you to revisit; the
  entry for this one was not on main yet when this report was written.
- You will probably see no difference. In both lines the name or error comes last, and a code reviewer concluded,
  without drawing it, that Farhelm's words keep their order there anyway. The changelog draft says so.

### Open questions and possible follow-ups

- **None of this has been tried on a Mac.** Worth trying once: dictate in a session, type an accented character with
  Right Option in a shell tab, and run `/clear` right after Send. It is left over because this executor has no Mac.

### The PRs

- #6477: Settings refuses Undo and Redo as the dictation shortcut.
- #6478: the dictation message goes once the key is used to type.
- #6479: nothing is typed at an agent whose session reads as ended.
- #6480: a prompt dictated before `/clear` doesn't send itself into the new conversation.
- #6481: a microphone that never closes is reported after ten seconds, and the recording is kept.
- #6482: microphone names and errors are drawn apart from Farhelm's own words.

### Checks

Run now, on Linux, at the final revision:

- `cargo nextest run --locked -p farhelm-gui --lib -E '<filter>'`, limited to dictation, recordings, `/clear`, the
  session pane, attachments, notices, banners, keyboard actions and Settings: 1083 of 1083 passed, run
  `4edb1cb1-5869-4991-aa2a-c7ccc087d0b7`.
- The run before it had one failure, run `d602a7dc-308d-435a-b0a2-7a98673f297b`: a check I had just added to a test
  expected only the first sentence of a longer text. I corrected the check, not the code.
- Clippy for the desktop app and the shared types, tests included: clean.
- Changelog format, test sleeps, formatting and the spec tree check: no errors.

Reused, from the agent that built the PRs:

- The app's reference pictures: no picture differed, run `f514f2a1-9671-486e-81c6-0aa5cf3d824b`. After it only the
  sentences above and the saved name for one of them changed, and no picture shows them.
- A type check of each pull request on its own, tests included, at the revision before those changes.
- An earlier run of the dictation tests had one failure, run `3d383995-4f74-4c21-8ed1-8a9919e26f1f`: a new test expected
  the wrong file number. The test was corrected, not the code.

Skipped, with the reason:

- Anything on a Mac: none is available to this executor.
- The helm's and supervisor's tests: apart from the shared list of refused shortcuts, nothing they run changed. The list
  has a test in the desktop app, which ran.

### Reviews

- **Code review** (Opus, high effort), once per PR. It found no bug in what the PRs ship. What it reported was mostly
  about tests that proved less than they claimed and about wording, and all of it is fixed. A further review of the
  final corrections found two tests that checked too little of the new sentences. Both now check them.
- **Spec-compliance review.** PRs 2 to 6 were each reviewed on their own, then the whole stack. #6478 and #6481 were
  clean. #6479 needed one sentence of rule text widened, corrected locally. #6480 needed one more entry in the list that
  says which rules apply to which code. A second, limited review confirmed it. The stack review found nothing else to
  fix. It said, like the review of #6482, that the size of #6482 needed your decision, and this plan stopped to ask. The
  final corrections touch what is saved with a recording, so a limited review of them ran too. It was clean. Only two
  tests changed after it.
- **User-facing text review.** The agent that lands the plans ran it on its own machine, because the tool it needs is
  signed out here. It covered the whole stack as it was before the final corrections. It had three findings about two
  messages: two about the microphone and one about the ended agent. All three are taken, word for word. The third is
  used only where the session's status is the reason, since it would be untrue in the other places that showed the old
  message.
