# Typing in the Farhelm interface does what the screen says

## What this was about

The review queue held seven problems with typing, copying, pasting and hovering. Most were in sessions where Farhelm
draws the conversation itself, shown as Antigravity (Farhelm), and some in the session launcher and the template editor.

- **Keys that did something else.** If you made a block selection (Alt+drag, which gives one selection per line) and its
  first line was empty, Ctrl+C in the agent's message box cleared your draft instead of copying, and Cmd+X in the
  launcher started the shortcut for launching a template instead of cutting. On Linux, Ctrl+Insert, which should only
  copy, could clear the draft or stop the agent.
- **Pasted text that locked a field or stayed invisible.** Text with Windows line endings or a combined emoji made a
  first message in the launcher read-only until you cleared it. In the template editor a warning appeared, but the field
  didn't show where such characters were until you opened the template again.
- **A paste that came too late.** On Linux with Wayland, text from another program arrives some time after you paste. If
  the agent's session closed in between, the text could go into the draft you no longer saw, without a word.
- **Hover help and link addresses that came and went wrongly.** A link's address disappeared when you pressed a key, and
  a line's help stayed away after the pointer had crossed a link in it.

On 2026-12-24 you decided that the launcher's message and the template editor's fields stay editable while you edit them
and show each invisible character as a code such as `<U+200D>`, that only loaded text nobody has edited is locked, that
a stray key or a late paste must not change your draft or stop the agent, and that a message goes away with what it is
about. Two problems, the block selection and the link address that disappeared while you typed, were recorded without
asking you, because Farhelm's written rules already said what should happen. All seven are fixed.

## Things you should know

- **A code in a loaded text becomes the character once you edit that field.** If a template's message mentions
  `<U+200B>` as ordinary text and you change anything in that message, the character itself is sent or saved. You chose
  this on 2026-12-24.
- **Undo starts afresh when codes replace characters in a field.** Otherwise Undo would bring back the raw character,
  which would turn into its code again at once. Edits made before that can't be undone.
- **The launcher's wrapper prefix still locks** when you paste an invisible character into it, until you clear it. Left
  as it was because your decision covered only the launcher's message and the template editor; changing the prefix too
  would be a follow-up.
- **The late paste and Ctrl+Insert concern Linux**, where the desktop app isn't supported, so neither is in the entries
  drafted for the release notes. After a late paste Farhelm shows "The prompt editor closed before your paste finished,
  so the text wasn't added." and leaves the clipboard alone. On a Mac that sentence can appear only if you paste in the
  instant between the session closing and the message box going away.
- **Two quick pastes can miss that sentence.** If two pastes are on their way when the session closes and the newer one
  turns out to hold no text, nothing says that the older one was dropped. The draft is untouched. Left as it is because
  the plan says that a new paste gives up the older one.
- **Undo in the draft now ends when the agent's session closes**, on every platform: the draft is kept, but you can't
  undo edits made before the close. This is new with this plan. It follows from making the closed editor read-only,
  which is what keeps a late paste out of the draft.
- **Four small additions to the rules beyond the wording you approved.** Each describes what was built and changes no
  decision. After you click a control, its hover help stays hidden until you move the pointer. Windows line endings in
  pasted text are now turned into ordinary ones, but not in forms that an agent asks you to fill in, which the approved
  text already said further down. The note about a late paste can also stand beside the message box, when a restarted
  agent has brought it back before the text arrives. And the rule about late pastes names the case of two quick pastes.

## Open questions and possible follow-ups

None of these needs an answer now.

- **A line's help can blink while the agent is writing a table.** If the help is showing and new output changes the
  table's columns, it goes away and comes back. Left over because before this plan it went away for good, and the plan
  doesn't ask for more.
- **On a Mac, copying selected transcript rows while the message box has a block selection has no automated test.** A
  reviewer noted it. Left over because the tests run on Linux. Reading the code is the only check this case has had.

## The PRs

- [#6301](https://github.com/scode/farhelm/pull/6301/changes): a key press no longer counts as the pointer leaving a
  link.
- [#6316](https://github.com/scode/farhelm/pull/6316/changes): hover help comes back after the pointer crossed a link.
- [#6320](https://github.com/scode/farhelm/pull/6320/changes): Ctrl+C and Cmd+X act on a block selection with an empty
  first line, and Ctrl+Insert only copies.
- [#6325](https://github.com/scode/farhelm/pull/6325/changes): pasted text stays editable and shows its invisible
  characters.
- [#6376](https://github.com/scode/farhelm/pull/6376/changes): a paste that comes after the session closed stays out of
  the draft, and Farhelm says so.

## Checks run, reused and skipped

The work was built on an older version of the project and then moved onto a newer one. These checks ran after that, on
the finished code of all five PRs:

- All of the desktop app's unit tests (`cargo nextest run -p farhelm-gui --lib`): 5654 passed, and 19 more are marked in
  the code to be skipped in ordinary runs (recorder run d176fd96). Afterwards only the layout of one new test's table
  changed, and the 62 tests about pasting passed again (run 5fcdebab).
- Clippy on the desktop app, the formatter, the test sleep check, the changelog format check and the spec tree check:
  clean.
- For the last PR, each part of the fix written after the move was also switched off once, to see a test fail.

Reused: the same switch-off trials for the parts of the last PR written before the move. They still apply because the
move didn't change those parts.

Skipped:

- Trying it by hand on a Mac: no Mac was available to this run. The Mac shortcuts are checked only by tests that run the
  Mac rule on Linux and by reading the code.
- Trying it by hand on a Wayland desktop: the tests simulate another program's clipboard instead.
- The comparison of rendered pictures of the app. No picture shows the new note.
- Everything outside the desktop app, which didn't change.

## Review gate's outcome

- **Code reviews** (a fresh Opus reviewer at high effort for each PR) found one medium problem, in the second PR: a
  click could bring up a tooltip under a resting pointer. All other findings were low or optional. All were fixed but
  three: the blinking help and the missing Mac test named above, and an optional change to two older tests, left out
  because the plan didn't ask for it and your triage of that problem limited how large its fix could be.
- **After the move onto newer code**, another fresh Opus reviewer checked all five PRs against what had changed
  meanwhile and read the last PR again in full. It found no conflict, and two low and three smaller problems in the last
  PR. The one a user could notice: if the host's connection dropped right after the session closed, the sentence about
  the paste never appeared. Four are fixed. The fifth is the case of two quick pastes named above. The fixes were not
  sent through another code review, because they were small and each change in behavior has its own test.
- **Spec-compliance reviews** of each PR found small gaps in rule texts and comments and, in the last PR, a rare case in
  which a late paste could still reach the draft. All are fixed. After the move, two fresh reviewers checked the whole
  stack again. One found nothing to change. The other found that a rule didn't mention the case of two quick pastes, so
  one sentence was added to the rule and one to its history. That was checked locally, not reviewed again.
- **The wording review** was run by the landing monitor, on Gemini Neon, because the tool it needs is signed out on the
  machine this plan ran on. It had one finding, about the sentence for a late paste, which used to read "Your paste
  arrived too late and wasn't added." The finding was taken word for word. The new sentence is true in every case in
  which it shows, also beside a restarted agent. "Prompt editor" is what the user docs call the message box; the app's
  other messages say "the editor". No other text in the app changed afterwards, so the review wasn't repeated.

### Landing

#### What else landed

Twelve plans landed together in this round.

- Before this one: `launch-answers-tell-the-truth` (#6322 to #6324, #6336, #6368 to #6371, #6391, #6392 and #6440).
- After it: `ssh-sign-in-completes` (#6334, #6335 and #6345 to #6350); `host-uninstall-is-complete` (#6384 and #6386 to
  #6390); `hosts-reconnect-with-reasons` (#6404 to #6412); `host-settings-keep-edits` (#6415 to #6418, #6420, #6422,
  #6424 and #6426); `app-starts-and-explains` (#6419, #6421, #6423, #6425, #6427, #6428 and #6454);
  `app-updates-keep-choices` (#6397 to #6400); `tools-release-checks` (#6393 to #6396, #6401 to #6403, #6413 and #6414);
  `tests-restart-and-launch` (#6450 to #6453); `tests-protocol-and-hosts` (#6433 to #6439); `tests-supervisor-store`
  (#6455 to #6459).

`launch-answers-tell-the-truth` meets this plan. Both change how the launcher keeps its fields up to date. I merged the
two by hand in #6325, with both kept. None of the other ten changes how you type, copy or paste.

Main had also gained work since this plan was built, and I read it against this plan. Launch templates (#6292 to #6299)
and closing terminal tabs (#6337 to #6344) touch some of the same files, without a conflict. The rest doesn't meet this
plan: approval dialogs (#6280, #6291, #6300, #6306, #6319 and #6321), actions on several sessions (#6308 to #6315, #6317
and #6318), agents started through wrappers (#6358 to #6367), session status and alerts (#6372 to #6375 and #6377 to
#6383) and ready checkouts (#6326 to #6332). All else was bookkeeping of plans and two decisions noted in TODO.md
(#6460).

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. Nothing needs a decision from you. They found one bug, which I fixed (#6325):

- **Undo could still change a stored command.** The box for the command that runs after cloning keeps the line endings a
  command was saved with, also through Undo. That failed when you deleted several characters in a row, back over a line
  ending, and then pressed Undo: the line ending came back as another kind. Now every earlier text comes back as it was.
  The test for this covered only replacing a selection. It now covers this case too, and fails without the fix.

One review finding that this plan had already fixed was still listed as open: Windows line endings pasted into the
command that runs after cloning were saved, and could make that command fail in every new checkout. Now they become
ordinary line breaks. I removed the finding (#6325). The report doesn't mention this fix. I added it to the draft of the
release notes.

Three more reviewers then read the fixes of the whole round without having seen the first reviews. They found one gap,
in a fix to `launch-answers-tell-the-truth`. I closed it, and one more reviewer read that and found nothing. One test
changed after that. The notes of `ssh-sign-in-completes` describe it. The landing changed none of this plan's words on
screen, so the wording review was not repeated.

#### What changed in the report

- "All seven are fixed" was not quite true for stored commands, as described above. It is now.
- The report's comparison with "newer code" is about an earlier move, by the executor. The landing compared the plan
  with everything main gained after that.
- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report.

From the landing's reviewers, two points that I left alone:

- **A pasted command can keep its Windows line endings in one case.** This needs a stored command that has them. If you
  clear the box and paste exactly the same text from another program on Linux with Wayland, the line endings stay. To
  Farhelm this looks the same as Undo. I left it because the result is what was stored before.

- **A paste can leave you with one cursor instead of several.** This needs several cursors, a clipboard with another
  number of lines than cursors, and Windows line endings in it. The text is pasted correctly at every cursor. I left it
  because only the extra cursors are lost.

#### Checks

Checks run now, on the twelve plans of this round together. What lands is the content of commit dae87d0e. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe.

On the test worker (Linux on arm64):

- On dae87d0e: `cargo clippy --locked --workspace --all-targets -- -D warnings` passed; the desktop app's unit tests,
  `cargo nextest run --locked -p farhelm-gui --lib`, 5873 passed, and the 19 others are ignored by design (run
  aba155f1-0b11-4f4d-a64d-0fb4a0a87c3a); and the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`,
  2544 passed, and the 2 others need a real Mac (run 2446f9bf-d866-49ae-93dc-86688083ff19).
- On commit 0455a9c5, before the last fixes: the same lint and `cargo clippy --locked -p farhelm --bins -- -D warnings`
  passed. So did the app's unit tests; 5872 passed, and the 19 others are ignored by design (run
  de8aa561-faea-4b70-b205-f0ecc99cb0d5). Of the unit tests of the helm, the supervisor (the part of Farhelm on each
  host), the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`,
  6003 passed, one failed, and 15 are ignored by design (run 68c1dc63-a177-4b7f-9ffe-8fbec4a90060). The failure is the
  test about the checked Tailscale machine, which the notes of `ssh-sign-in-completes` explain. After that commit only
  four things changed: the fix for the launcher's question about setting up Restart for an agent (see the notes of
  `launch-answers-tell-the-truth`), its test, the Tailscale test, and a paragraph in a draft for the release notes. So
  the results of the other parts still count.
- That test again, on dae87d0e, 12 at a time: 600 of 600 passed (run 9c6e348c-73fa-4966-93ef-4abc12ced482). Without the
  fix to the test, 300 of 600 failed (run f16bb541-efa6-47ae-8bed-4f5c11d25e5f). The new test for a host where Farhelm
  is already running passed 300 of 300 times (run 563ae5a2-97af-4003-b2e1-924fac6cd3ae). An earlier count with the fix
  showed 252 failures of 600 (run 0abcc150-cfe0-439d-b724-3cc5680d4f19), because it still used the build that I had made
  without the fix. After a forced rebuild there were none.
- One earlier try of the app's unit tests didn't compile, because a new test of mine had a mistake in it (run
  de7261bd-1aac-4760-95bc-7e30e516244d). The same mistake stopped a run on the rented machine (run
  03b45dd5-4b2d-4b60-813b-83f9564c8e17). I fixed it, and dae87d0e has the fix.
- The first full try, on commit db4861b8 before the fixes: the lints passed, and so did 5870 of the app's unit tests,
  with 19 ignored by design (run 6b841fc2-48e2-4a2e-bb13-73344c3abb38). Of the others 6002 passed and one failed, with
  15 ignored by design (run d7afdc50-4080-4590-97f3-bbcd77965358). That is the test about the size of the configuration,
  which the notes of `hosts-reconnect-with-reasons` explain. It then failed in 90 of 90 repeats, and passes since the
  fix.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on dae87d0e: the
  second, which starts, updates and ends the app, passed (run 951f5e07-f4a3-4b46-9d38-a972d4fd3f92). Of the first, 48 of
  49 steps passed, and the one that pastes is always skipped on Linux (run 89d5aeac-421c-495a-b3c5-bfffd508b51a).

On a rented cloud machine (Linux on x86_64):

- On db4861b8, before the fixes: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 660 passed, and the 114
  others are ignored by design or left out by that selection (run e0b22d64-2d31-45e1-954c-653698fb3ac3). One of the 660
  checked nothing, because it needs zsh and the machine had none. I didn't repeat them after the fixes, because the unit
  tests above cover what those change.
- On 0455a9c5: the end-to-end test that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`, passed (run
  71e222df-e549-49ea-be49-db35b39e9026), and so did 12 unit tests of the helm about forgetting a host (run
  8363e0e1-0aa1-4471-b1ca-8def1574fb13).
- On dae87d0e: all other test programs, among them those of the two small programs that keep agents and terminals
  running, `cargo nextest run --locked --workspace --exclude farhelm-desktop --exclude farhelm-gui` without the
  end-to-end tests and without the unit tests named above; 1018 passed, and the 52 others are ignored by design or left
  out by that selection (run f9fedebd-cfce-4902-b6eb-5d90c9475499).
- With the fixes: the five tests of the landing's fixes up to 0455a9c5 passed (run
  9ebfca7f-e770-4ffe-adbe-e1cd36d4eed6). Then I took the four fixes to the product out, and the four tests for them
  failed as they should (run 8eaa237f-3ebe-4b90-b24a-6abb2f263109). An earlier try of the same tests failed once because
  my new test for Undo was wrong (run 11678b5a-9fc4-4bba-a574-1184574fc261). The test for the question about setting up
  Restart passed on dae87d0e with the 59 tests near it (run 7d84fb8d-cea9-40df-8493-c333ad373dcd), and failed as it
  should with that fix taken out (run 080d9767-f8fe-450f-8def-3ceda57a22f5).
- While I fitted the plans to main, a compile check failed in three tests, because main or another plan had changed the
  code that they use. I fixed the tests.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on db4861b8; nothing differs from the plans' own
  new pictures (run d40d1728-b0f2-4fc6-8a2b-8a1dbe62f0ec). The fixes don't change how anything is drawn.
- These passed on dae87d0e: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- All 527 tests of the release tools for the Mac,
  `python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py'`, passed (run
  2e372470-dbb7-4eae-acf4-716f20dfe08e), and so did the tests of the app's test driver,
  `python3 scripts/test-gui-agent.py`.
- `dprint check` (Markdown formatting) names one of the files that this round changes, `TRIAGE_OUTCOMES_ARCHIVE.md`. It
  fails on main too, and its old entries are not to be reformatted.

Skipped:

- Anything on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- Real Tailscale machines, a real uninstall of a host and a real release test, for the plans about them. Tests imitate
  these.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- On-demand CI. Landing does not require it.
