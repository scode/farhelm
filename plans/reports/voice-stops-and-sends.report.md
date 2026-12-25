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

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521); `tools-spec-lookup` (#6429 to #6431); `tests-end-to-end` (#6461 to #6467);
  `tests-supervisor-sessions` (#6468 to #6476); `tests-agent-requests` (#6483 to #6488).
- After it: `keyboards-type-their-letters` (#6497 to #6501); `terminal-scrolls-and-draws` (#6512 to #6520);
  `tests-real-agents` (#6489 to #6496); `tests-installer-and-app` (#6502 to #6506); `tests-host-setup` (#6522 to #6528);
  `tests-gui-hosts-and-settings` (#6507 to #6511); `tests-launcher-and-templates` (#6529 to #6535); `tests-helm-store`
  (#6536 to #6539, #6541, #6543 and #6545).

Two of the other plans meet this one:

- `keyboards-type-their-letters` changes how Farhelm learns that an input method took a key. A dictation message still
  goes when such a key joins the shortcut.
- `terminal-scrolls-and-draws` changes the same rule about pressing Enter after a dictated message (R-D30DP). Both
  changes are in: Farhelm types nothing for a session that reads as ended, and moving the mouse with no button held no
  longer keeps Farhelm from pressing Enter. I shortened the rule's summary to fit both, in that plan's #6515.

Main had also gained work since this plan was built, and I read it against this plan. One part comes close:
`direct-composer-keys` changes the chat view's message box. A recording is still kept when the agent ends. The rest
doesn't conflict. Main had gained the twelve plans of the round before this one, on what launches say, the message box,
SSH sign-in, uninstalling, reconnecting, host settings, how the app starts, app updates, the release tools and three
sets of tests (#6301 to #6459, with gaps). Otherwise main gained only bookkeeping: plans, and entries in the TODO.md
list of decisions to revisit.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. They found no
broken rule, no bug, and nothing that needs a decision from you. I changed nothing in this plan apart from bookkeeping
where both sides had added entries. The landing made small fixes in other plans of the round. None touches this plan. No
words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- "The entry for this one was not on main yet": it is now. It is in TODO.md as "Revisit the size of the microphone name
  fix".
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's follow-up still stands: nothing of this has been tried by hand on a Mac, because neither the executor nor
I had one to try it on. The hosted Mac run under Checks only runs the app's automatic tests.

From the landing's reviewers. I left all three alone:

- **Three tests would also pass without this plan's changes.** They check what must stay as it is: that you can start to
  record while the status still says ended, that a recording is kept for you to send again when `/clear` opens a new
  conversation before the microphone has closed, and that the message stays after the key is pressed alone. I left them
  because they guard behavior that the plan meant to keep. By the reviewers' reading, each fix also has a test that
  fails without it.
- **The docs pages about dictation don't mention the new limits.** A plan like this one may not edit them. It left a
  note with all three limits for the next refresh of the docs.
- **A kept recording can show old advice after a restart.** If the microphone didn't close in time, the message on the
  kept recording can say to quit and reopen Farhelm. After you have done that, the recording can still show the same
  words. You can still send it. I left it because it loses nothing, and the text review had already seen it.

#### Checks

Checks run now, on the fifteen plans of this round together. What lands is the content of commit 4c05e318. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe. They change
tests, comments, a note for developers about key mapping, the text of two rules and six open review findings, and
nothing that the product does.

On the test worker (Linux on arm64):

- On commit 4c05e318: the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`; 2615 passed, and 2 are
  ignored by design (run f1775559-e625-4229-a3fd-d70027a0a030). The corrected test of leftover Tensorlake machines also
  passed by itself (run 5b8bd20e-d721-4c7b-ac16-da474a0d2bc9).
  `cargo clippy --locked -p farhelm-helm -p farhelm-gui --all-targets -- -D warnings` passed.
- On commit fa623a29, which differs from 4c05e318 only in comments, open review findings and one test of the helm:
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed. So did all unit tests of the desktop app,
  `cargo nextest run --locked -p farhelm-gui --lib`; 5929 passed, and the 19 others are ignored by design (run
  8d54142b-2b49-4050-add9-f85bd370827b). The tests around most of the fixes outside the app passed as well, 69 of 69
  (run fe7de3b8-4094-4bf4-aad7-bbdaab9b0e78). That selection was meant to include the corrected test of leftover
  Tensorlake machines and missed it, which the reviewers noticed. The run above covers it.
- On commit abd4010b, before the last fixes: the app's unit tests; 5928 passed and one failed, with 19 ignored by design
  (run 15f9c514-993c-48c5-b190-efffb6f9f57c). That is the test about the two forms for the Tensorlake key, which the
  notes of `host-commands-do-not-wait` explain. I corrected the test, and it passed in the later run above.
- Also on abd4010b: the unit tests of the supervisor (the part of Farhelm on each host) and of the code they share; 3101
  passed, and 13 are ignored by design (run c9e4076b-f8b1-496a-b3e9-f9abf2a34b05).
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed. These results still count: in this code the later
  fixes change only comments and one test, which is among the 69 above.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit 6cf66b85,
  before the last fixes: of 49 steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  930e6a37-426f-478c-98d8-21c19a566307). Every step of the second passed (run 89721dee-3135-40e3-afb5-490033be0b37).

On a rented cloud machine (Linux on x86_64), before the last fixes. The end-to-end tests and "all other test programs"
ran on commit abd4010b, the first run of the helm's tests on an earlier state, and the rest on commit 6cf66b85. The
later changes to what these runs cover are only to tests, comments, documentation and the text of rules, so the results
still count:

- All end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 665 passed, and the 114
  others are ignored by design or left out by that selection (run 3a6d1425-0b54-4c78-9c19-f4fa3df2d106). One of the 665
  checked nothing, because it needs zsh and the machine had none.
- That container test, `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`, passed
  (run ac2c4a0b-6d89-4c39-80a2-6c381dededa1).
- All other test programs, among them those of the two small programs that keep agents and terminals running:
  `cargo nextest run --locked --workspace` without the end-to-end tests, the app, the desktop program and the unit tests
  of the helm, the supervisor and the shared code; 1022 passed, and the 52 others are ignored by design or left out on
  purpose, as said (run 9dd0e115-a568-4c9e-a873-576dc650aa62).
- The desktop program around the app, `cargo nextest run --locked -p farhelm-desktop`, 202 of 202 (run
  f9f9302f-2336-42a2-ac0e-4f47045efaf4), and its lints, with and without the feature that lets agents drive it.
- The tests of the outside code that Farhelm carries with changes of its own, the terminal emulator and the window
  toolkit, all passed (runs 5276e7bb-2607-428a-97b1-7e89c7a7b397, 12da6ab7-e0be-4829-8941-8e73a54a9bfc,
  44ab9b1c-b477-479f-b281-d4c85f56224b, fa96bc3b-8c0d-4d92-904f-32766f8a9d44 and f0e668ad-14f6-462a-99ef-de90eb2a3cc6).
- While I fitted the plans to main, a first run of 121 of the helm's tests had one failure (run
  7e196384-fb7f-48c0-92fd-9a652d6562ff). I had written the wrong word into a test that I adapted. It is fixed, and
  passed in the later run of the helm's tests.

On a Mac hosted by GitHub, started for this landing because several plans change code that only a Mac runs:

- On commit fa623a29, which differs from 4c05e318 only in comments, open review findings and one test of the helm: the
  tests of the app, of the desktop program around it, of the terminal's text model and of the key mapping,
  `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`; 6299
  passed, and the 19 others are ignored by design. The tests of the window toolkit's Mac part,
  `cargo test --locked -p gpui_platform_macos --lib`; 23 passed, and one is ignored because it needs someone logged in
  at the Mac. Both are in GitHub's run 51847653919.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit 2c911ec3, before the last fixes.
  Nothing differs from the plans' own new pictures (run cd2b2ffd-cffa-4c0f-a31d-d451bafd135c). The fixes don't change
  how anything is drawn.
- These passed on 4c05e318: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- The tests of the project's own tools that this round changes: the rule lookup, `python3 scripts/test-spec-for.py`, 234
  passed (run 5fb5f8a9-7ad5-444b-879b-f7ff37f0dbad); the runner of the checks with real agents,
  `python3 scripts/test-run-harness-drift.py`, 35 passed (run 2050201d-a661-4018-a8bb-c44d6ce62c49); and
  `python3 scripts/test-gui-agent.py`.
- `dprint check` (Markdown formatting) on the changed files names only files that main already had unformatted.

Skipped:

- Trying the changes by hand on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account and a Mac that can be restarted, for the plans about them. Tests imitate the first.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.
