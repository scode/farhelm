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
