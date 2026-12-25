# Every keyboard layout types its own characters

## What this was about

The review queue held nine problems with keys and pasted files. Most hit people who don't type on a US keyboard:

- **On Linux, the Compose key leaked its steps.** Typing é with Compose, ' and e could send the ' to the program as
  well.
- **Alt shortcuts were wrong or dead on other layouts, on Linux.** On a Russian layout, Alt+B did nothing in a terminal.
  On a French one, Alt+& arrived as Alt+7.
- **Some keys sent nothing**: Ctrl+/ everywhere, and Ctrl+Option+Enter and Ctrl+Option+Tab on a Mac.
- **On a Mac, accent keys didn't compose in a terminal.** Pressing ^ and then e gave ^e, not ê.
- **On a Mac, the first press of the dictation key after returning to Farhelm could be ignored**, when the key had been
  let go in another app or while macOS asked for the microphone.
- **Someone typing through an input method, Japanese for example, didn't count as busy.** A launch that finished in the
  meantime could switch to its session and take the keyboard from them.
- **Files with [, ], ^ or | in their names were left out without a word** when pasted from COSMIC's file manager. If
  such a file was the only one, its path was typed as text instead.

On 2026-12-24 you decided that all nine are fixed in code. For the terminal, the keys have to be right in the cases
programs really use. The plan changed the code for all nine. The Mac parts and COSMIC are untried, as described below.

## Things you should know

- **Nobody has tried the Mac parts on a Mac.** There are four: the accent keys, the dictation key, Ctrl+Option with
  Enter and Tab, and typing through an input method. What Farhelm does with the keys it is told about was tested on
  Linux. The code that only runs on a Mac was only type-checked, and the unit tests for the accent keys and the
  dictation key need a Mac to run. No automatic test covers two links: that returning to the window makes the next press
  of the dictation key count, and that the system's input method reports its typing to Farhelm, on a Mac or on Linux.
- **An accent key on its own now shows nothing in a Mac terminal until the next key.** On a layout where ~ or ' is an
  accent key, such as US International, you see it only once you press the next key.
- **One risk to try on a Mac.** Use Left Command as the dictation key, switch away with Cmd+Tab and come back the same
  way. If macOS itself reports that Command is held when you arrive, dictation could start by itself, or a hands-free
  recording could stop and be sent. I found nothing in the app's own window code that would report it. Whether macOS
  does can't be seen from Linux.
- **On Linux, Ctrl+Shift+7 on a German keyboard still runs template 7** and doesn't send Ctrl+/. There, / is on the 7
  key, and Farhelm's own shortcuts go by the key's position. Other layouts that put / on a shifted number key have the
  same limit. On a Mac the same keys send Ctrl+/.
- **On Linux, typing through an input method is recognized by its text, not its keys.** So these also count as you
  typing: a key held down, and a desktop that sends the text again or commits it because you clicked elsewhere. A result
  can then wait although you did nothing new. Such text can also end two protections early: the one that keeps a second
  Escape, right after the one that closed a dialog, from reaching the agent, and the one that keeps a key still held
  from acting where the focus has moved. The rules list this as a known gap, not as accepted behavior, in the wording
  you approved on 2026-12-24. No desktop is known to do it at a bad moment.
- **Which Linux desktops let Compose keys through one by one is unknown.** Many compose them before Farhelm sees them,
  and there nothing changes.
- **COSMIC's file list is known only from its source code.** Nobody has tried the paste on a COSMIC desktop.
- The code review also found that a file whose name ends in a letter and | or a colon, such as `ab|`, still couldn't be
  attached. That is fixed too.
- The plan asked for no separate release note. Four PRs have ordinary draft changelog entries. The one for COSMIC is
  marked as having nothing for users, because the Linux app has no installer yet.

## Open questions and possible follow-ups

None of these needs an answer now.

- **Try the four Mac parts on a Mac, the Cmd+Tab case first.** Left over because no Mac was available to this run.
- **Three older gaps for terminal keys are written down in the code's notes, but not in the list of differences you
  accepted** (R-PT2FR), which calls itself complete. On Linux, Alt with a digit on the number pad sends nothing, and
  neither does Ctrl+Alt with a character that isn't on a US keyboard, such as é (with plain letters it works). Ctrl with
  a symbol other than / sends nothing on layouts where that symbol takes Shift. You can have them fixed or add them to
  the accepted differences. I recommend accepting the first two, which few programs use, and fixing the third only if
  someone misses it. Left over because they are older than this plan, and because the decision about Alt with symbols
  said to leave Ctrl as it is.
- **A related finding stays in the review queue**, `input-method-typing-counts-as-idle`. On a Mac, the reminder that an
  update is ready waits while you type only through an input method, because that typing still doesn't count as recent
  activity. Left over because it is a separate finding that has not been triaged. I updated its text to say what this
  plan changed.
- **A folder at the root of the disk named with one letter and |, such as `/c|`, is still misread when pasted**, as a
  Windows drive. Before, its files were left out silently; now each shows an error that it couldn't be attached. Left
  over because the library that reads the addresses makes that change without reporting it, so Farhelm would need a
  check of its own, and nobody is known to have such a folder.

## The PRs

- [#6497](https://github.com/scode/farhelm/pull/6497/changes): the Compose key, Alt with letters and symbols, Ctrl+/,
  and Ctrl+Option with Enter and Tab in terminals.
- [#6498](https://github.com/scode/farhelm/pull/6498/changes): typing through an input method counts as being busy.
- [#6499](https://github.com/scode/farhelm/pull/6499/changes): accent keys compose with the next letter on a Mac.
- [#6500](https://github.com/scode/farhelm/pull/6500/changes): the first press of the dictation key counts after
  returning to Farhelm on a Mac.
- [#6501](https://github.com/scode/farhelm/pull/6501/changes): pasting files with [, ], ^ or | in their names from
  COSMIC.

## Checks run, reused and skipped

Run on the finished stack. After these runs, except the one marked last, only comments, rule texts, the lists that say
which rules a file is reviewed against, links in the archive of review outcomes and one test changed. That test, for an
accent key in a quick-launch sequence, is in the last run.

- The key mapping's tests, `cargo nextest run --locked -p farhelm-input-mapping`: 25 passed, run
  `45c76303-c4c2-4baa-89ef-9cbce9c7fb1b`. They send keys through the real encoder and compare the bytes.
- The encoder's tests, `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/^grid_input::/)'`: 34 passed,
  run `a8c940f8-2d58-44f8-8bb3-7cfa4150b885`.
- A selection of the app's tests, for shortcuts, terminal keys, focus, launches, dialogs and dictation:
  `cargo nextest run --locked -p farhelm-gui --lib -E '<filter>'` with `test(/^actions::/)`,
  `test(/^terminal::attached::tests::/)`, `test(/^focus_tests::/)`, `test(/^launcher::launch_tests/)`, `test(/voice/)`
  and `test(/^layers_tests::/)`: 541 passed, run `19afd71a-3459-4669-8d2d-25bf361fe894`.
- Last, after the final changes, another selection from the same package, with `test(/^templates::/)`,
  `test(/^focus_tests::/)` and `test(/^terminal::attached::tests::/)`: 711 passed, run
  `d58f3a32-88ef-4f4c-b8eb-6c0d1e2e4222`.
- The tests of the patched window toolkit (GPUI): 10 passed for its Linux part (`cargo test -p gpui_platform_linux`, the
  clipboard, key and drop tests), run `97887138-036a-4b90-8883-9bf9a52bcffc`, and 5 for its core
  (`--test native_key_metadata`), run `41a5fef0-7547-4cb7-85c5-8d3ca27c6f43`.
- The toolkit's Mac part and its unit tests were type-checked from Linux: clean.
- Clippy on the four changed crates, the formatter, the test sleep check, the spec tree check, the changelog format and
  the agent instructions check: clean.
- With the old code put back, the new tests for the key mapping and for typing through an input method failed, as they
  should.

One failure on the way: the new test for accent keys did not compile at first (run
`07a03f5e-85db-454c-bb26-a1b4e937c5dc`). The final run above includes it.

Reused: none.

Skipped:

- Running anything on a Mac, for lack of one.
- Trying real layouts, input methods and COSMIC by hand. The tests build the key presses themselves.
- The app's reference pictures and end-to-end tests. Nothing that is drawn changed, and no message or stored format did.

## Review gate's outcome

- The code reviews (a fresh Opus reviewer at high effort for each PR) found one medium problem, in the first PR: some
  characters were sent as the wrong key with Alt. Everything else was low: one more in the first PR, one in the second,
  two in the third and one in the fifth. The fourth had none. All are fixed, and the fixes were tested but not sent
  through another code review.
- The spec-compliance review found no broken rule. For the first two PRs it asked for one stale comment to be corrected,
  which I checked myself, and for two more rules to be listed for review whenever the patched toolkit changes, which a
  follow-up review found clean. For the whole stack it found that one rule about quick-launch sequences was wrong for a
  Mac's accent keys, and that a third rule should be listed. Both are corrected, and a follow-up review of those
  corrections was clean.
- The review of on-screen wording was skipped, because no text in the app changed.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521); `tools-spec-lookup` (#6429 to #6431); `tests-end-to-end` (#6461 to #6467);
  `tests-supervisor-sessions` (#6468 to #6476); `tests-agent-requests` (#6483 to #6488); `voice-stops-and-sends` (#6477
  to #6482).
- After it: `terminal-scrolls-and-draws` (#6512 to #6520); `tests-real-agents` (#6489 to #6496);
  `tests-installer-and-app` (#6502 to #6506); `tests-host-setup` (#6522 to #6528); `tests-gui-hosts-and-settings` (#6507
  to #6511); `tests-launcher-and-templates` (#6529 to #6535); `tests-helm-store` (#6536 to #6539, #6541, #6543 and
  #6545).

Four of the other plans meet this one:

- `voice-stops-and-sends` is about the same dictation key. Both work side by side.
- `terminal-scrolls-and-draws` changes how the wheel is passed on, in the same part of the code. The keys are untouched.
- `tests-installer-and-app` tests that What's new doesn't open over someone who has pressed a key. Keys that go to an
  input method count there too, thanks to this plan.
- `tests-launcher-and-templates` changes one test of shortcuts in a terminal.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts. Main had
gained the twelve plans of the round before this one, on what launches say, the message box, SSH sign-in, uninstalling,
reconnecting, host settings, how the app starts, app updates, the release tools and three sets of tests (#6301 to #6459,
with gaps). Otherwise main gained only bookkeeping: plans, and entries in the TODO.md list of decisions to revisit.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. Nothing needs a
decision from you, and they found no bug. Two sentences were not true: the notes for the key mapping said that only Ctrl
with / works on layouts where the symbol takes Shift, and a comment in a test said that shortcuts never carry text on
Linux. I corrected both (#6497). Two open review findings still pointed to findings that this plan settled. They now say
so (#6497 and #6499).

Three more reviewers, who had not seen the first reviews, read the fixes of the whole round. They found two mistakes,
both in fixes of other plans, which I corrected. No words on screen changed at landing, so the wording review was not
repeated.

#### What changed in the report

- "Ctrl with a symbol other than / sends nothing on layouts where that symbol takes Shift": two more symbols work, `_`
  and `@`.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. Try the Mac parts first, above all Cmd+Tab
with Left Command as the dictation key. The hosted Mac run under Checks runs the plan's own tests for a Mac, but nobody
has pressed the keys.

From the landing's reviewers. I left both alone:

- **Two links have no automatic test**, as the report says: that coming back to the window on a Mac makes the next press
  of the dictation key count, and that the system's input method reports its typing to Farhelm, on a Mac or on Linux.
  The first needs a real Mac window. For the second, the tests create the report themselves instead of getting it from a
  real input method.
- **On Linux, Alt with a few rare Latin letters is sent as the US key**, as for another script. Hardly any keyboard
  types them.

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
