## What this was about

When an agent asks to do something, Farhelm shows an approval card. Four findings from reviewing the code had one theme:
you could allow something the card had not shown you. As far as is known, nobody has run into any of them. You decided
on 2026-12-24 that a card shows everything you agree to, or says what it isn't showing.

What could go wrong, and what happens now:

- **A long command or message looked complete.** A text box shows about six lines, and nothing said that there were
  more. Now "6 more lines" stands beside the box's label. A path or name too long for its line says how many more
  characters it has. Both numbers go down as you scroll and are gone at the end.
- **A session could be started with a first message you never saw.** The heading said only "Start a new session", and in
  a short window the message was out of view. Now the heading, and the list of waiting requests, say that a first
  message is sent. A card with more text than fits also says "N more lines" directly above its buttons.
- **A folder or command could hide characters that draw as nothing.** Those are now spelled out as codes such as
  `<U+FE0F>`. Real emoji look as they did. An emoji joined from several still shows a code between its parts.
- **On Linux, a long Hebrew or Arabic message ran out of its box.** About one character of it was visible. Now all of it
  is inside the box. When it wraps, though, its last line stands at the top and its first at the bottom, so it has to be
  read from the bottom up. You decided to leave that part until before a Linux release.

## Things you should know

- **Hebrew and Arabic messages are drawn a little differently from what the plan said.** The plan wanted every value on
  a card forced to run from left to right, as values inside Farhelm's own sentences do. Review found that this would
  swap the words around a file name: "delete src and not docs", in Hebrew, would read as if it said the opposite. That
  would also have happened on the released Mac app, where such a message reads correctly today. So messages, names,
  titles and the reason an answer was refused run in the direction of their first letter, as they do today. Commands,
  permission flags and links are forced left to right, as planned. A Hebrew message that begins with an English word
  still runs left to right, as it does today, so its parts can still trade places, and it can seem to say something
  else. Going by the first letter is the usual rule for such text, and doing better would mean guessing the language, so
  I left it.
- **The rendering check you asked for confirms that nothing leaves its box, but nobody has seen real Hebrew or Arabic
  letters on a card.** I rendered a card on Linux with a mixed Hebrew title and message and long Hebrew and Arabic
  lines. The fonts there have no Hebrew or Arabic letters, so the picture shows placeholders for them. The file names in
  it are real letters, and they stand in the right order for a Hebrew sentence. A test with the real text layout, also
  on Linux, confirms the positions of the letters. None of this was looked at on a Mac.
- **The spelling out of hidden characters reaches further than approvals.** It applies wherever the app or the command
  line shows a name, path or command, because all of them share one list of such characters.
  - The plan named two effects. Japanese and Mongolian text shows codes where it uses the invisible characters that
    choose between shapes of the same letter (variation selectors). And a template field that holds such a character is
    read-only in the editor. To change it, remove the whole field from the template and add it again.
  - Two more came up during the work and are new to you. The first message in the New session dialog already locked when
    certain hidden characters were typed or pasted into it, and now it does so for more of them (see the leftovers). The
    plan expected this only for a message that comes from a template. And on the command line, a host whose name holds
    such a character is listed with a code, so its exact name has to come from the `--json` output.
  - Saved templates, custom agents and settings that hold one still work.
- **What Farhelm refuses or removes did not change.** There are now two sets of characters. The larger one decides what
  is spelled out and which fields become read-only. The smaller one is as it was. It decides which values are refused,
  and what is removed from a notification or from quoted command output. The plan chose that, because refusing more
  would break custom agents that work today.
- **Forms that an agent asks you to fill in changed too, which the plan did not describe.** An agent can put a suggested
  answer in a form's text box. The box has to hold the real text, so a hidden character in the suggestion was invisible,
  and a short form is sent without a review step. While the box holds such a character, the answer now also stands above
  it with the character spelled out, under "This answer has hidden characters:". Review found this. I fixed it instead
  of leaving it, because the plan says that hidden characters are spelled out in all text in the chat view.
- **The number above the buttons is approximate.** The card's text has rows of different heights, so the number is about
  how many lines are hidden. It is never missing while a whole line is out of view. The numbers beside boxes are exact.
- **An empty first message keeps its empty box on the card, but the heading doesn't mention it.** Farhelm does pass an
  empty message on, so hiding the box would hide something. The plan says an empty one counts as none for the heading.

### Rules that changed

These were in the plan, with the wording you approved, except the last four.

- Approval cards: boxes and one-line values say how much is out of view (R-NXJE0). A card with more below says so above
  its buttons, and that line stays visible while the card scrolls, like the buttons (R-ZGZWJ, R-AVDHZ, R-83KZX). A
  launch that sends a first message says so in its heading (R-2Q33Z).
- Hidden characters: which ones are spelled out, with the exception for real emoji (R-07RYQ, R-99X1Y). The rules on
  notifications, template saves, the template editor and agents' forms now say that what they refuse or remove is the
  smaller set (R-7CNC8, R-MHSFN, R-FFS9P, R-FW5K0).
- Screen readers: the list of approval text that is not read out got shorter, because boxes, wrapped values and refusal
  reasons are now read out (R-R42A3).
- **Different from the approved wording: how a value from a host is drawn (R-V21EK).** Such a value can be marked to run
  in a direction of its own, which keeps it inside its box and keeps it from reordering the words around it. The plan's
  sentence listed the only places where Farhelm may do that. It already did it in at least eight other places, so the
  sentence would have been untrue. The rule now allows it anywhere. That weakens nothing, because it only ever keeps a
  value more contained. On an approval card, the rule requires it for every value that can wrap onto more lines. It also
  says which direction: that of the first letter for messages, names, titles and refusal reasons, and left to right for
  the rest.
- **Different from the approved wording: why the refused set stays small (R-99X1Y).** The approved explanation said that
  refusing more "would make saved agents, templates and settings unusable". That is true only for custom agents. It now
  says that saved custom agents would stop launching and saved templates could not be saved again. The rule itself is as
  you approved it.
- **Not in the plan: agents' forms.** An answer with hidden characters is also shown spelled out above its box
  (R-YC4WY). This adds a guarantee and takes none away.
- **Not in the plan: a template's first message in the New session dialog.** The rule now names the larger set as what
  makes it read-only there (R-C4JRZ). The plan expected a template's message to become read-only for these characters,
  but did not list this sentence.

## Open questions and possible follow-ups

There are no open questions. These are left over:

- **On Linux, the dialog that asks whether an agent may add a host can still hide most of a long Hebrew or Arabic
  text.** It can happen to the name of the session that asks and to the alias of the new host. You approve something
  there, but it is a dialog of its own and not an approval card, so the plan did not include it. I found it while
  listing what remains. No Linux app is released, so nobody can run into it yet. The change made on the cards should
  work there too. I recommend doing it together with the proper wrapping, before a Linux release. The finding stays in
  the review feedback queue and names this dialog first (`approval-hides-right-to-left-prompt.md`).
- **On Linux, wrapped Hebrew and Arabic lines stand in reverse order on cards, and elsewhere such text is cut off.** The
  cut-off places include notices, session titles and launch progress. This is the part you left for before a Linux
  release. It is the same finding. I moved it from the highest priority to high, because an approval card no longer
  hides text.
- **The first message in the New session dialog locks when it gets a hidden character.** The box turns read-only, and
  the only way on is to clear it and write the message again. It did that before, for fewer characters, and this work
  adds to them. An ordinary emoji such as ❤️ doesn't cause it, but an emoji joined from several still does, as before. I
  left the locking alone because it has a finding of its own, and what should happen instead is a separate decision.
  That finding is still in the queue with high priority, and I recommend settling it there
  (`pasted-line-endings-lock-prompt.md`).
- **One log can still hold a hidden character.** When an agent reports a conversation ID, Farhelm writes it to the log
  of what agents report, after removing only the smaller set. Two IDs that differ in one of the other hidden characters
  look the same there. It was like that before, it is not about approvals, and the plan keeps that check as it is, so I
  left it alone (R-RJVZX). It takes an agent that makes up such IDs, so I recommend no work on it.

## The PRs

- [#6150](https://github.com/scode/farhelm/pull/6150/changes): boxes and one-line values on an approval say how much is
  out of view.
- [#6151](https://github.com/scode/farhelm/pull/6151/changes): the heading says that a first message is sent, and the
  line above the buttons says how much more there is.
- [#6152](https://github.com/scode/farhelm/pull/6152/changes): characters that draw as nothing are spelled out, in
  approvals and wherever else text is shown. It also holds the change to agents' forms.
- [#6153](https://github.com/scode/farhelm/pull/6153/changes): Hebrew and Arabic text stays inside the card on Linux.

They belong together: the reference screenshots match only the finished set.

## Checks

Tests ran through the repository's recorder, on a rented Linux machine unless noted.

- **The app's whole test suite and the linter, on the final code:** all 5271 tests that ran passed, four are always
  skipped there, linter clean (`952396d0-9e3f-483a-ac4c-c3dacdbe6d6d`; `cargo nextest run -p farhelm-gui --lib`,
  `cargo clippy -p farhelm-gui --all-targets -- -D warnings`). After it, only one sentence explaining a rule changed.
- **The app and everything else that shows or refuses text, on the code just before the wording review:** 6999 of 7001
  tests passed, linter clean (`833f0a30-9e57-4b23-8be0-a118df13dfdc`). This is the same pair of commands over the app,
  its shared libraries, the command line, and the helm's and supervisor's tests for approvals, notifications, templates
  and agents shown in the chat view. The two failures were new tests that looked for the wrong control. After this run
  only the app's code and tests and the wording of rules changed, and the run above covers the code and tests.
- **The same selection before the change to agents' forms:** all 6999 tests passed, linter clean
  (`d1617455-13b9-4674-8cc2-2bf4ea32e460`).
- **The app's reference screenshots, locally (`scripts/check-gui-goldens.py`):** all matched before the wording review
  (`8a76d241-f900-420e-b4c2-807764aa53e8`). After it I rendered all of them again with the final wording
  (`8157507e-f0d1-4d43-ad47-0c5d8f9371e4`), and one scene changed, by its new heading. Those are the published pictures
  now, so the set matches the final code. Over the whole stack, twelve existing pictures changed on purpose, and four
  more are new: two cards, each in the light and the dark theme. One has a cut-off box and a cut-off folder, the other
  has more text below its visible part. I looked at all sixteen and published them.
- **The repository's own checks, locally:** rules (`scripts/spec-for check`), instructions, test delays, changelog
  fragments and formatting. All pass, except that the formatter names eight files that were already unformatted on main.
  This work doesn't change how any of them is formatted.

Twelve test failures came up on the way, in five runs. All were in tests this work added or had to update, none in the
app, and all are fixed:

- `33fb73da-3dee-4a4f-b530-8009d1311a43`: one test expected the wrong list of labels.
- `5cbab28b-e369-48fb-b5fa-5399784f2c60`: the same one again, three tests that had not yet followed the change to Hebrew
  and Arabic text, and one that started from a wrong assumption.
- `04cd1e2c-d538-4294-a659-279478c74e13`: a wrong expected YOLO setting, a box whose text turned out to fit, and a test
  that didn't count the empty last line of a message.
- `ad61dc57-318b-40d4-b4c9-9044e69c9e51`: that last one again, before its cause was found.
- `833f0a30-9e57-4b23-8be0-a118df13dfdc`: the two named above.

One more run stopped before any test because a test file lacked an import (`3d247e84-391e-4461-9c6b-00b7e27babca`).

Reused: none.

Skipped:

- **Tests on a Mac:** this run had only Linux machines. Text layout differs between the two systems, so that a card
  looks right on a Mac is expected and not observed. I recommend opening one approval with a long command and one with a
  Hebrew message on a Mac before the next release.
- **The desktop end-to-end tests:** they do answer approval cards, but they only press Allow, Deny and the button that
  always allows and check what reaches the agent. This work changes neither those buttons' names nor what an answer
  does, and the tests check neither layout nor wording. What a card shows is covered by the app's own tests and the
  screenshots.
- **The rest of the helm's and supervisor's tests:** only the parts that show, refuse or remove text could be affected,
  and those ran.

## Reviews

- **Code review:** one fresh reviewer per PR. The most important finding was that a Hebrew message could have appeared
  to say the opposite, as described above. It was fixed before anything was pushed. Everything else they found was
  smaller and is fixed too, such as a line count that was slightly off on high-resolution screens. The change to agents'
  forms got a review of its own. It found that a line break counted as a hidden character and that the spelled-out
  answer could be out of view in a long form. Both are fixed.
- **Rules review of each PR:** reviewed, then corrected, and all corrections are in the PRs. The first two needed
  nothing but the screenshots, which were published after the reviewed version. The third led to the change to agents'
  forms and got a second review of its corrections. The fourth led to the different wording on how a value from a host
  is drawn.
- **Rules review of the whole stack:** reviewed, then corrected without another review. Three of its four parts were
  clean. The fourth asked for clearer wording about a template's first message, which is in the PRs. The reason for the
  smaller set was corrected after this review. Both change only wording, so neither was reviewed again.
- **Review of the wording users see:** two suggestions, both taken. The heading now ends in "and send a first message"
  instead of "and send it a first message", because "it" seemed to mean the wrong session in most headings. The hover
  help of a cut-off path now says what the number counts: "Scroll right to read 123 more characters".

### Landing

#### What else landed

This plan landed together with `warnings-name-the-loss` (#6144, #6145, #6146 and #6148), which makes Delete, import and
uninstall say what they destroy. This plan went first. The two don't affect each other: approval cards are drawn by
their own code, not by the code for Farhelm's own questions.

Main had gained other work since this plan was built: held keys and double-clicks no longer answer Farhelm's own
questions (#6120 to #6129), changes to how the chat view lays out its rows, pasted text that loses hidden control
characters (#6141), a settings flag that is refused among Claude's custom permission flags (#6142), and proxy passwords
that stay hidden in container errors (#6143). None of it touches approval cards. The rebase met conflicts only in the
triage and history documents, where I kept both sides.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. Nothing they found had to be decided by you before this landed. Three things in the plan
were wrong, and I fixed them in #6152:

- **A form's warning about hidden characters could be out of view.** An agent can suggest an answer in a form's text
  box. The report says that an answer with hidden characters is also shown spelled out above the box. With a suggestion
  of about a dozen lines, the spelled-out copy and its heading were above the visible part. The box looked clean, and
  Enter would have sent it. Now the words stand above the form's buttons, which are always in view. They changed from
  "This answer has hidden characters:" to "This answer has hidden characters, spelled out above."
- **The box you type in could move out of view.** When you typed or pasted a hidden character into an answer in a long
  form, the spelled-out copy appeared above the box and pushed it below the visible part. Now the form scrolls back to
  the box when the copy appears or gets another line. A long line that wraps can still push the box down (see the
  leftovers).
- **The draft for the release notes promised too much.** It said that a folder, command or message can no longer hide
  characters that don't show on screen. A few still can: the invisible selector inside a real emoji, which you decided
  to leave alone, and some blank symbols that Unicode doesn't list as invisible, such as the blank Braille pattern. The
  draft now says that more of these characters show as codes.

I had the new words checked by the review of user-facing text (`gemini-4-neon` at high effort). It had no findings, but
it judged them directly above the text box, before I moved them to the buttons. The words are the same.

Two more reviewers then checked the fixes of both plans. My first version of the form's warning put it directly above
the text box, and both reviewers found layouts where it could still be out of view. I moved it to the form's buttons, as
one of them proposed, and didn't have that last change reviewed again.

#### What changed in the report

- The report's test results are from before the rebase. The results below replace them.
- The report quotes the form's old words, "This answer has hidden characters:", and says that the spelled-out answer
  being out of view was fixed. That was true only for short answers. A long spelled-out answer can still be partly out
  of view, but the form now always says that it is there.
- The report says that it is still open what should happen when the first message in the New session dialog gets a
  hidden character. You have decided that since, on 2026-12-24: a field you are editing stays editable and shows the
  codes. That fix is recorded and waiting to be carried out (`pasted-line-endings-lock-prompt.md`).

- The report lists a new rule for agents' forms: an answer with hidden characters is also shown spelled out above its
  box. The rule now also says that a line above the form's buttons points this out and stays in view with them
  (R-YC4WY). It no longer says that the spelled-out answer itself comes into view with the box, since a long one can't.

#### Leftovers

The landing leaves these behind. The reviewers found them:

- **In a long form, typing a long line can push the box you type in out of view.** Each time the line wraps, the box
  grows downwards. That happens with any answer, so it was there before the plan. A spelled-out copy above the box adds
  to it, since the copy wraps too, and sooner. One reviewer wanted this fixed now, the other called it minor. I left it:
  scrolling at every key would make a very tall box jump, so a good fix needs more thought than a landing allows.
- **Blank symbols that Unicode doesn't list as invisible are still not spelled out,** for example the blank Braille
  pattern at the end of a folder's name. The rule you approved goes by Unicode's list, so I left them alone. Adding more
  would be your decision.
- **In a window too short for a card's fixed parts, the next request can open scrolled down,** with its heading out of
  view and Allow in view. That was so before the plan. A reviewer estimates that it takes a window well below the app's
  smallest size, so I left it alone.
- **When Farhelm can't take your answer to a request, the message about that moves the card's buttons down a line,**
  without a new pause before they work. That was so before the plan, and no rule asks for a pause there, so I left it
  alone.
- **A few error messages that quote another program's output spell a hidden character twice,** for example as
  `<U+003C>U+FE0F>`. Main already did this for the characters it spelled out. It hides nothing, so I left it alone.

The executor's leftovers still stand, with the reasons in the report: on Linux, the dialog for adding a host can hide
most of a long Hebrew or Arabic text, and wrapped lines of such text stand in reverse order on a card and are cut off
elsewhere, both to be settled before a Linux release; and one log can hold a hidden character in a conversation ID,
which the report recommends leaving. The locking first message in the New session dialog is the one you have decided
about since.

Nobody has seen real Hebrew or Arabic letters on a card, or any of this on a Mac.

#### Checks

Checks run now, on the two plans of this round together. What lands is commit 78405509, whose position on main can
change. The tests ran on commit 3a2a4e88 or earlier ones. The two differ only in planning and review documents: main
gained some, and I added to one finding in the review queue. Commit b9335d83 has both plans without the landing's fixes,
and commit 5a64b674 has the first version of the fixes, before the form's warning moved to the buttons.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`, on commit 3a2a4e88; 5336 passed,
  and the 19 others are ignored by design (run 04da2adf-f3ee-436c-a746-c96287211830). Each plan's report gives a smaller
  total, because the executor ran them without the other plan's tests, without main's newer ones and without the
  landing's.
- The same tests on commit b9335d83, with those of the terminal's data model; 5371 passed and 1 failed, the out-of-date
  test of the sandbox Delete question that the landing fixed (run ec1f7039-1021-4825-b0c5-9760f06fe050).
- The changed tests with the landing's fixes to the app taken out: six ran and five failed, as they should (run
  b6d2b1cf-6ab1-4d13-bd6d-4b735ae74e02). The sixth covers the import question's line about unsaved changes. It checks
  that the line can be read, but not that it is read only once, so it passes either way.
- `cargo clippy --locked --workspace --all-targets -- -D warnings`, on commit 3a2a4e88, and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`, on commit b9335d83; both passed.
- These ran on commit b9335d83. They still count, because the landing's fixes change only the desktop app:
  - the unit tests of the helm, the supervisor, the `farhelm` command and the messages between them; 5257 passed. Three
    of them (two host setups and the end of a running session's process during an uninstall) skipped themselves, because
    the program they need wasn't where they look for it (run 765d3c4f-be02-44aa-9a9b-4fdab7f054ba);
  - 187 end-to-end tests of listings, agents' requests, new sessions, chat sessions, starting and stopping, and
    duplicate hosts; all passed. One of them skipped the part that needs zsh (run c6632d79-2db4-4faf-aba8-7d62e0a999b3);
  - the tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
    d05c3091-c0ce-4b13-b7ae-4f1709e5ba42).
- The real app, driven from outside, on commit 5a64b674. In the smoke run 48 of 49 steps passed, and the paste step was
  skipped, as it always is on Linux (run ee8a8d9f-7b87-474c-b0f2-f39c21608d0e). In the lifecycle run, which quits and
  reopens the app, every step passed (run 681b90f8-8078-4435-b214-886f80bfac71). I didn't repeat them, because only an
  agent's form with hidden characters changed after that, and they open none.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all matched on commit b9335d83 (run
  f734038b-c9ed-4c9a-b714-90f2979aab79) and on commit 5a64b674 (run 1d265519-a029-4a11-aea2-a47134054987). They still
  count, because no picture shows a form with hidden characters.
- These passed on commit 3a2a4e88, and all but `check-gui-lints.py` again on commit 78405509: `cargo fmt --all --check`,
  `python3 -B scripts/spec-for check`, `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`,
  `python3 -B scripts/test-gui-agent.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check` and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) passed on the plans' documents, except the archive of triage decisions, which
  fails on main too.

Skipped:

- The rest of the end-to-end tests. Neither plan changes the parts of the helm, the supervisor or the command that they
  cover.
- Anything on a Mac, because none was available.
- On-demand CI. Landing does not require it.
