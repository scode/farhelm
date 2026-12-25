### What this was about

A dictated prompt was lost whenever something interrupted it. The microphone failed, the agent exited, the host
disconnected or was suspended, the upload failed, you switched to another session, or Farhelm quit. In each case
everything said so far was gone, and it had to be said again.

You decided on 2026-12-24 that dictated speech is kept in all these cases. Farhelm now saves a recording on the computer
you dictated on and keeps it until its prompt has been handed over to the session or you discard it.

The work was built in a first round. The plan was then blocked, because the review of the new wording could not run on
the machine that built it. The answer of 2026-12-25 had the landing monitor run that review. This second round applied
its findings.

### Things you should know

- **Farhelm never sends a kept recording by itself.** Its session shows a bar with the reason, the length, and Discard,
  a microphone button, Continue and Send. When that bar isn't on screen, a notice says where the recording is. If the
  session has been deleted, the notice offers to send the recording to the open session.
- **Farhelm never discards a recording on purpose.** Only you do: with Cancel, Escape while recording, Discard, or by
  pressing another key while holding the dictation key.
- **Switching away right after Send** no longer stops the upload. The prompt isn't typed into a session you left. The
  recording waits there, and the next Send types the prompt without uploading again.
- **A lost connection or a suspended host right after Send** keeps the recording for a new Send, because there is
  nothing to upload to. Quitting Farhelm starts no upload for a recording that was still waiting its turn. The next
  start says that it wasn't sent.
- **Second copies.** When Farhelm can't tell whether an upload got through, the bar says that sending again may add a
  second copy on the host, and so does the Send button's hover text. In this round a review found that the warning
  disappeared if you pressed Send again and that attempt failed for another reason. It now stays until you record more,
  the upload succeeds, or you send the recording to another session.
- **What can still be lost.** Leaving a session while recording can cost about the last tenth of a second, a crash about
  the last second, and a power loss more. A recording counts as delivered once its prompt is handed to the terminal's
  connection. If that connection breaks at that very moment, the prompt can be lost and the copy on your computer is
  already deleted, but the uploaded file is still on the host. These limits come from the planner, not from a decision
  of yours. New sound is saved about every tenth of a second, without forcing it onto the disk each time. The last tenth
  is given up so that nothing has to keep running for a session view that is already closed. A recording was defined as
  delivered once the prompt is in the terminal.
- **Recordings stay on disk** without an expiry or a total limit, readable only by you, until you send or discard them.
  The planner chose this because an automatic limit would throw speech away. Ten minutes take about 19 MB. Uninstalling
  keeps them like other user data, and a settings export leaves them out.
- **Rules changed beyond the plan's list.** Four product rules in the spec needed small additions to agree with your
  decisions. If a chat's agent ends during the upload, a recording waits for a new Send instead of becoming an
  attachment (R-1S9PD). Open session on a recording's notice shows the agent's tab, not the shell tab you used last
  (R-NQFDG). When the app loses its connection to the helm and starts over, it keeps a recording whose upload that cut
  off (R-B403W). A fourth rule said that everything you start in a chat session carries on after you leave it. It now
  names the exception: a recording stops, and what you said is kept (R-CZFGC).

### Open questions and possible follow-ups

Nothing here needs a decision before you approve.

- **Double-click on Discard.** With two kept recordings in one session, a double-click on Discard may discard both,
  because the second takes the first one's place. Holding the button down is safe. Left over because guarding against a
  quick second click (a delay, a question, or an undo) is a product choice.
- **Right-to-left text in one older message.** If changing the microphone in the menu fails with a reason in Hebrew or
  Arabic, that message can still show its words out of order. Left over because it is older than this work and in a
  message this work doesn't change.
- **User docs.** The page about working in a session still says that these interruptions discard a recording. Code
  changes may not edit those pages, so a note for the next docs refresh covers it.
- **macOS is untested.** The part that talks to the Mac's microphone changed too. It can't be compiled or run on Linux,
  where this was built, and no Mac was available. Until someone builds it and tries it once on a Mac (dictate, switch
  away, come back, press Send), we don't know that it compiles or records there. Do this before the next release. It
  need not hold up your approval.

### The PRs

- #6180: a recording survives a failed microphone, a quit or a crash.
- #6187: it survives an agent's exit, a lost host, and switching away while recording.
- #6217: it survives a failed or cut-off upload.
- #6244: a recording you have sent still uploads after you switch away.

### Checks

Run in this round:

- The whole GUI and desktop test suites (`cargo nextest run -p farhelm-gui -p farhelm-desktop`, run
  fc3221f8-3c6d-4a29-a248-d81a4f117d33) at 3af2be058810: 5673 passed, 19 skipped. The skipped ones are always skipped in
  a normal run: 14 benchmarks, and 5 that are run by hand or by the picture check. Clippy was clean and all reference
  pictures matched, so no picture had to change in this round.
- After that only two test files and one sentence of a rule changed. The voice, upload and notice tests
  (`cargo nextest run -p farhelm-gui -E <filter>`, run fc81ec46-879e-4306-a6ed-5022fbb1a156) ran with the changed test
  files, at 0eb3d29541fb: 341 passed. Clippy is clean for the GUI there. The sentence came last and touches no code.
- The lints for the GUI, crate layering, test delays, changelog drafts and agent instructions pass.
- The spec check reports four errors, all on main and not from this work: the queued plan
  `restart-finds-the-conversation` cites a rule (R-NEB0H) whose pull request hasn't landed yet.

Reused from the first round: a check that the tests of two fixes really fail without them (a press that could hit the
next recording's Discard, and an error text from the host that could reorder Farhelm's own words). The same nextest
command with a filter, run f2be0610-fe8c-4c25-bb40-4728d6c24c78, at f9b4fbf3e2e6 with the two fixes taken out, failed as
it should. This still applies: the wording around that error text changed in this round, but not the two protections,
and their tests passed again in the full run above.

Skipped: tests of the helm, the supervisor and the installer, because the work changes no behavior there. Nothing ran on
macOS, because no Mac was available.

### Review gate

- **Code:** every PR had an independent review, and all findings were fixed. The small code changes of this round had
  one too. It found the disappearing warning described above and three minor points, all fixed. A second reviewer
  checked that fix and asked only for more test cases, which were added.
- **Rules:** the whole stack was reviewed in the first round, then corrected and verified by a second, narrower review.
  This round's changes and the move to a newer main were reviewed again, with nothing to fix. All three optional remarks
  were taken. The last, the sentence about leaving a chat session, went in without another review, because it is text
  only.
- **Wording:** the landing monitor ran the review on the model the repository's rules require. All twelve findings were
  taken:
  - The three upload errors read more clearly, end properly, and name the host where a copy may already be there.
  - The reasons for "not sent" say plainly what ended or was waiting.
  - The bar no longer says "1 more uploading" when the recording it shows isn't uploading.
  - The hover texts of Discard, Send, the microphone button and a waiting Continue say what will really happen.
  - The notice about a deleted session, and its Send button, read properly when a session has no title.

  Two went slightly further than the words. If a chat has no free attachment slot after Send, the recording now says so
  as a reason, instead of repeating a button's advice. When Farhelm's own service can't be reached, the technical
  details go only to the log. The wording review didn't run again. The attachment-slot reason and the warning that now
  stays use sentences the review had already covered, and the shorter text for Farhelm's own service carries out its
  finding.

### Landing

#### What else landed

Four plans landed together in this round. This one came first, then `direct-history-survives-restart` (#6258, #6259,
#6268, #6273, #6274 and #6277), `sandbox-setup-recovers` (#6190, #6194, #6207, #6218, #6233 and #6245) and
`config-transfer-is-safe` (#6260 to #6267). I found no conflict between them and this plan. Two of them meet it: when
Farhelm drops a hidden chat view because its session is gone, a recording in it is kept, and an import of a
configuration keeps your recordings too.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts:

- **Questions before something hidden is lost** (#6253 to #6257). They changed what happens when you press the close
  shortcut just after a terminal tab went away, in code this plan changes too. Both changes are kept. The questions
  before you delete or replace a session don't mention a kept recording. It isn't lost: a notice offers it once the
  session is gone.
- **Restart and conversations** (#6185, #6188, #6202, #6204, #6220, #6221 and #6231) and **host updates** (#6196 to
  #6201, #6203, #6205 and #6206). They work on other parts of Farhelm.

The rest was bookkeeping of plans.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. All four found that the plan follows the rules, and nothing needs a decision from you. One
of them found two bugs. Both take a second press before the window has caught up with the first one. I fixed both, in
#6217:

- **Send, pressed twice in the notice about a deleted session.** The second press dropped the upload that the first had
  started. The recording then showed as uploading, without buttons. In the open session you had sent it to, no other
  recording or file could be uploaded until you left that session or the connection was reset. The second press now does
  nothing.
- **Continue, then Discard.** Discard removed the recording while the microphone was still adding to it, so what you
  said next was lost without a word. Such a Discard now does nothing.

I also corrected two sentences in the draft changelog entry: they now say that a recording stays on your computer until
it is sent or discarded, and that quitting, too, can cost about the last second. The comment of one test claimed more
than the test checks, and I corrected that as well. Both are in #6244. In #6187 I corrected an open review finding that
named one this plan has settled.

#### What changed in the report

- The report lists how you can discard a recording yourself. One way is missing: a click in the terminal while you hold
  the dictation key also discards it.
- The spec check no longer reports errors. The rule it missed has landed.
- The report's test results are from before the rebase onto a newer main. The results below are from after it.

#### Leftovers

The executor's four leftovers still stand, with the reasons given in the report: a double-click on Discard,
right-to-left text in one older message, the docs page, and the untested Mac. A second docs page, about security,
doesn't say yet that recordings are saved on your computer. The note for the next docs refresh covers both. The Mac
matters most. The code that talks to its microphone has never been compiled or run on a Mac. One reviewer read it and
found no mistake, but reading is not a build. Someone should build it and dictate once on a Mac before the next release.

From the landing's reviewers. I left all of these alone. The first is older than this plan, the others came with it:

- **A recording can still be lost if a terminal agent ends just as you send it.** Farhelm can learn that the agent ended
  a moment before the terminal shows it. A prompt sent in that moment goes to the ended agent, and the copy on your
  computer is deleted. The uploaded file is still on the host, but nothing tells you where. I left it because it is an
  open review finding (`trailing-terminal-voice-fails-open-on-ended-status`), and the plan `voice-stops-and-sends`
  covers it.

- **Choosing a microphone can continue an old recording.** If a recording stopped because its microphone failed,
  choosing a microphone in the session's bar or in Settings starts recording again and adds to it. Only the button on
  the recording's own bar says so. The plan wants the choice to continue the recording. But a recording no longer
  expires after ten minutes, so this can now happen days later. I left it because saying so in those menus needs new
  wording and a decision where it belongs.
- **After a full disk, a recording can come back incomplete without saying so.** If the disk fills up while you dictate,
  Farhelm says that the recording isn't saved. If Farhelm then restarts, it offers the part it had saved like any other
  recording. Only its length shows that the end is missing. I left it because it takes a full disk and a restart, and a
  message for it needs new wording.
- **A recording you just discarded or sent can come back.** This happens if you quit Farhelm in the same moment, before
  its file is deleted. The next start then offers the recording again. I left it because nothing is lost and the moment
  is very short.
- **A crash can leave a small file behind.** It holds the session's title and the introductory text that Farhelm puts
  before each recording, not what you said. Only your account can read it. It takes a crash within a few milliseconds. I
  left it because removing it would need a cleanup at startup, and the project's rules ask for your approval before
  adding one.
- **One reason names the helm.** When an upload could not start, the bar says that "the request did not reach the helm".
  A reviewer suggested a simpler word. I left it because the wording review had seen these words and objected only to
  the technical details after them.
- **Some things are only partly tested.** One is a switch from a chat to another session before the recorder has handed
  over its last sound. The same moment is tested for a terminal, and for a chat hidden behind a terminal tab. Another is
  the Mac's recording itself, which has no test. I left them because the first shares its code with the tested cases,
  and the second needs a Mac.
- **Nine open review findings about dictation still describe the old behavior in part**, for example that a recording is
  lost where it is now kept. What they complain about is still open. I left them because only their descriptions are out
  of date.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit 62f855b9. Merging gives
the commits new ids. The first full set of checks ran on commit e790cfec, all four plans rebased onto the newest main.
After it, the landing made the small fixes that the notes of these plans describe: in dictation, in the question about
unsaved changes in Settings, and in one sentence about setting up a Tensorlake host. So I ran the lints and all unit
tests again, on commit cf4531dd. After that only text changed: a few open review findings, the text of two rules, and
one changelog sentence. No code or test did. The end-to-end tests and the reference pictures from before the fixes still
count, because the fixes don't touch what they cover.

On the test worker (Linux on arm64):

- On cf4531dd, with the fixes: `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- On cf4531dd: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5539 passed, and the 19
  others are ignored by design (run 57af9f84-6dd3-4cd1-9d66-0afa17094e96).
- On cf4531dd: the unit tests of the helm, the supervisor (the part of Farhelm on each host), the `farhelm` command and
  the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`;
  5788 passed, and the 15 others are ignored by design (run 5b59a46a-3168-41df-a7f1-7b9ac0ac73e0).
- On 62f855b9: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. 48 of
  49 steps of the first passed, and the step that pastes is always skipped on Linux (run
  8f4b40ea-437d-465a-89eb-10b99c0b37de). The second, which starts, updates and ends the app, passed (run
  c3be2231-8fd7-4900-9257-1b06a790eaea).
- On e790cfec, before the fixes: the same lints passed, and so did the second set of unit tests (5788 passed, run
  5d270db5-1326-4168-87b1-e789954b0844). Of the desktop app's tests, 5537 passed and 1 failed (run
  31b52653-a0d6-4d62-8399-6b41abae101c). The failure was the new test of `config-transfer-is-safe` that still used an
  old name for a Delete button. Two of the landing's reviewers had predicted it. It is fixed and passes now.
- I stopped one earlier run, because the merge of `sandbox-setup-recovers` with main did not compile yet.

On a rented cloud machine (Linux on x86_64):

- On e790cfec: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 657 passed, and the 114
  others are ignored by design or left out by that selection (run 4f88ae94-3f83-4405-bb92-2294b21258ce). One of the 657
  checked nothing, because it needs zsh and the machine had none.
- Before that, the same command failed to build, for the reason given above, and ran no tests.
  `cargo check --locked --workspace --all-targets` passed once the merge was right.
- On cf4531dd: do the tests notice a missing fix? I ran the three tests that cover the landing's fixes in the app, and
  the corrected test about the Delete button. All four passed (run e33943a6-6141-4ae7-9433-bf3e322f008f). With the three
  fixes taken out, the three tests failed, as they should, and the corrected test still passed (run
  30f4c48d-a46f-45a0-87e8-119f80aefb68).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, before the landing's fixes; nothing differs (run
  a3af8ab1-d6db-45c1-a6e2-ff666cc3d825). The app's code was the same as on e790cfec. The fixes draw nothing new.
- These passed on 62f855b9: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
  `python3 -B scripts/check-gui-lints.py` passed before the fixes.
- `dprint check` (Markdown formatting) passed on the review findings that the landing changed. In the whole repository,
  it names only files that fail on main too.

Skipped:

- Anything on a Mac, because none was available. That matters most for `keep-dictated-speech`, whose Mac microphone code
  has never been compiled, and for quitting during an export in `config-transfer-is-safe`.
- A real microphone, a real Tensorlake account and real agents. The last two cost money and need their own request. The
  tests use stand-ins.
- The end-to-end test that builds a real container image. These plans don't change how images are built.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the smoke test
  above drives the real app through its basic steps.
- On-demand CI. Landing does not require it.
