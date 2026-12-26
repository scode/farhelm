## What this was about

Nothing changed in the app. Seven findings in the review queue said that a test, or a check used when taking the
reference pictures (the stored screenshots that the app's appearance is compared with), would keep passing if the thing
it guards broke, or that nothing tested it at all. None of them was about wrong behavior in the app. The risk was that a
later mistake would reach a release unnoticed. On 2026-12-24 you decided to fix such tests where the repair is obvious
and they guard real behavior, and to fix the project's development tools, such as the check behind the reference
pictures, where they give a wrong result. Six findings are settled here. The seventh, on closing the microphone when you
leave the window or open another tab, had already been settled by the plan on dictated speech (`keep-dictated-speech`),
which has landed.

- **Reference pictures of a suspended session.** They are meant to be taken only once Resume can be clicked. The check
  read a flag that nothing sets, so it never waited. It now asks whether the button accepts clicks. No picture changed.
- **Telling Farhelm that you are looking at a session.** While a session waits for you, the app sends that signal at
  most every two seconds and holds back one that comes sooner. If the session stops waiting in the meantime, the
  held-back signal must be dropped. You would hardly notice if it weren't, since a late signal can't silence a newer
  alert, but it would be a request for nothing. A new test checks that it is dropped.
- **Keyboard focus after you have clicked elsewhere.** When a control disappears, focus goes to the place the action
  named, unless you have done something since. Otherwise focus could jump there although you had already moved on. The
  old test for that exception still passed when the exception was taken out of the app. The repaired test fails then.
- **A long title in the narrowest sidebar.** The title has to be cut short so that the session's age stays in its row.
  The test now checks the "…", and that the age ends before the row's menu button.
- **A click on a file path that has just changed.** If the text under the pointer changes right before the click,
  Farhelm must not download the file that was named there before. The test let the screen update first, so it never
  tried that moment. It now clicks before the update.
- **The card in place of a session whose host can't be reached.** Tests now pin its heading, explanation and diagnostics
  for a host with a changed identity, one whose identity can't be verified, one whose connection was stopped, one
  managed by another Farhelm, and one being deleted or whose deletion failed. Four other cases (a host being connected
  to, one that needs an update, a duplicate, and one that is suspending) had been compared only in part, and are now
  compared in full.

## Things you should know

- **Every new or repaired test was seen to fail.** For each I switched off what it guards, watched it fail, and restored
  the code.
- **The click on a changed file path is protected four times, not three.** The plan expected the test to fail once three
  checks were gone. It still passed, because a fourth one also stops the click. The test fails only when all four are
  gone, and says so. Losing up to three of them would go unnoticed, but as long as one is left, nothing wrong is
  downloaded. I left it at that because the plan decided to test what you see, not each check: that would have needed
  extra test access to the code that handles the click.
- **The finding on the age in the narrowest sidebar was partly wrong.** The old test did notice an age pushed out of the
  row completely. It missed one pushed out in part, and it never checked that the title was cut short.
- **One test now holds a known mistake.** For a host that another Farhelm manages, the card's heading reads "host
  managed by another farhelm", with the product's name in lower case. That mistake was already in the review queue
  (`unavailable-card-lowercases-farhelm`), waiting for your decision, and this plan was not to change the app. The test
  says that the wording is wrong, and that fixing it means changing that line.
- **I added three entries to the lookup of written rules.** Agents use it to find which rules apply to a file before
  they change it. Someone changing the card was not shown the rules on the states a host can be in, which the helm
  decides. The plan called for one entry to fix that. A separate review of the changes against the written rules found
  two more gaps of the same kind: the code that words the card's headings had no such entry either, and the card's own
  code was not led to the rules on sandboxes and containers that are starting or suspending. I added those entries too.

## Open questions and possible follow-ups

- **The card's heading with "farhelm" in lower case**, described above, is left over because this plan was not to change
  the app. It is already in the review queue.
- **The launcher, where you start a new session, may need the same lookup entry.** It also uses the states of a host,
  and the lookup doesn't list the helm's rules on them for it. The last reviewer noticed this in passing, and whether
  those rules matter to the launcher has not been checked. I left it because this plan changes nothing there. It is not
  in the queue or in TODO.md. The next plan that works on the launcher could check it; I don't think it needs one of its
  own.

## The PRs

- [#6729](https://github.com/scode/farhelm/pull/6729/changes): the check behind the reference pictures, and the
  held-back signal. The rule about that signal now names the new test as what enforces it.
- [#6730](https://github.com/scode/farhelm/pull/6730/changes): keyboard focus after a click elsewhere.
- [#6731](https://github.com/scode/farhelm/pull/6731/changes): the age beside a long title in the narrowest sidebar.
- [#6732](https://github.com/scode/farhelm/pull/6732/changes): the click on a file path that has just changed.
- [#6733](https://github.com/scode/farhelm/pull/6733/changes): the words on the card of an unreachable session, and the
  three lookup entries. The rule about the card also names its new test.

## Checks run, reused and skipped

- The app's tests for the terminal, the session pane, the session list and keyboard focus, on the stack's final code
  (only rule files changed after it): 1,918 passed, none failed, none skipped at run time (recorder run `e00896ad`).
- The failing runs, each with a guard switched off: `ee4118b6` (focus, signal, narrow row, card), `504a416a` (changed
  file path, card), `30fc2b54`, `1fff206e` and `f2c626e7` (narrow row, one for each new comparison), `475137d2` (a
  sandbox being deleted), and `5f6f6348` (reference pictures).
- `cargo clippy` for the app with warnings as errors, `cargo fmt`, the check for unexplained delays in tests,
  `scripts/spec-for check` (0 errors) and `scripts/check-agents-md.py`: passed.
- Reused: the comparison of the reference pictures of the suspended session's card (`e9c4db73`) and of the two toolbars
  (`2ba14a8c`), made on the first PR: unchanged. It still applies because nothing they draw has changed since. The
  toolbars are included because the same check waits for their Resume buttons.
- Skipped: the rest of the app's tests, the other programs' tests and the other reference pictures, because no product
  code changed. The review of user-facing texts, because no text in the app changed.

## The review gate's outcome

- **Code review**: each PR was reviewed by a separate Opus agent at high effort. They found no serious fault. One
  pointed out that the narrow-sidebar test should also compare the age with the row's menu button, and I added that. The
  other points were small, mostly wording, and are fixed. The reviewers did not look again after those fixes. The tests
  were run again, and the added comparison was seen to fail as well.
- **Review against the written rules**: PRs #6729 and #6733, which edit rule files, were each reviewed, and then the
  whole stack. The review of #6733 found one sentence of its description wrong, which I corrected and checked myself.
  The review of the whole stack asked for the two extra lookup entries. A fresh reviewer then checked those and found
  nothing to fix. No rule changed its meaning, so no rule change needs your approval.

### Landing

#### What else landed

Four plans landed together in this round. `accept-six-edge-cases` (#6735 to #6738) landed before this one.
`stop-first-then-clear` (#6721 to #6723) and `direct-agent-reply-spacing` (#6742) landed after it. None of them changes
what these tests check.

Since this plan was started, main had gained the six plans of the round before this one (#6649 to #6720, with gaps), and
a documentation note on the interface toolkit (#6741). It also gained two small fixes in the app: later clicks of a
double-click no longer answer permission requests, forms and approval cards (#6734), and the warning about importing
settings stands at the top of its question (#6739). Before those came the last PRs of the rounds before: corrections to
written rules, and small fixes to menus, the trash and the supervisor. Two places in this plan conflicted with that, and
I kept both sides: the list of helpers that the focus tests use (#6730), and the lookup of written rules for the session
list (#6733). The records of triage and the review queue conflicted too.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read the tests for mistakes.
One more read all four plans against each other and against what main gained. They found nothing wrong in the tests and
nothing that needs a decision from you.

The landing changed two texts and no test:

- **The description of #6729.** It said that nothing sets the flag which the check behind the reference pictures used to
  read. Since `screen-readers-reach-controls` landed (#6655), buttons do set it. The description now says so.
- **The queued finding about "farhelm" in lower case** (#6733). It still said that this plan might pin the wrong name
  one day. It now says that the test pins it, and that a fix changes that line too.

I checked both myself. The last reviewer of `stop-first-then-clear` also read the second and found it right. No reviewer
looked at the first again.

#### What changed in the report

- **"The check read a flag that nothing sets, so it never waited."** That was true when the plan was started. Since
  #6655 the old check would have worked too. The new one asks directly whether the button accepts clicks, which is what
  the pictures need, so it stays.
- **The reused comparisons of reference pictures.** The report says that they still apply because nothing they draw has
  changed. Main has since changed the code of buttons and of the session's header. I compared all reference pictures
  again, as listed below.
- The other test results in the report are from before the landing's rebase too. The results below are from after it.
  The runs that showed each test failing were not repeated. The reviewers judged by reading that the tests can still
  fail.
- The PRs are no longer drafts.

#### Leftovers

The executor's two follow-ups still stand, with the reasons given in the report:

- The card's heading still says "farhelm" in lower case. It waits in the review queue for your decision.
- The launcher may need the same entry in the lookup of rules. That is still neither in the queue nor in TODO.md. I left
  it because nobody has checked yet whether the launcher needs it.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit 9400c79d. Merging gives
the commits new ids. While I was checking, main also gained #6753, which lets agents compare the reference pictures on a
rented machine. It changes only a script and instructions for agents, none of which these plans touch, so I repeated
nothing for it. One run is from an earlier state of the round, ac8ad8e0. Between that and 9400c79d, the landing changed
only the app's code and tests, the text of a rule, the explanation for the size of a rule file, and review records.

On the test worker (Linux on arm64), all on 9400c79d:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6310 passed, and the 19 others
  are ignored by design (run 18a575e1-5731-48df-86de-d769e80c3b43).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 steps in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run d97f13dc-1c22-4980-b852-fe56a8a0df62). Every
  step of the second passed (run 30519fbc-fd9e-468d-a2fd-2eb9a075bbfd).

Also there, the tests for the landing's own fixes to `stop-first-then-clear`, each with its fix taken out: the first
three failed (run 1e309b80-c1d9-48d9-84f6-2416da72fbc0), and so did the fourth (run
c52b9a64-86a8-4f51-9395-65c421114d65). That is what they are for.

On a rented cloud machine (Linux on x86_64):

- On the earlier state, ac8ad8e0: all tests except the app's,
  `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7671 passed, and the 180 others are ignored by design
  (run a8c05a7f-2a1c-4387-ab8b-4712b2ad5bd9). The end-to-end tests are among them, also the one that builds a real
  container image. One of those that passed checked nothing, because it needs zsh and the machine had none.
- A first attempt ended while it was still compiling, probably because the machine ran out of memory (run
  791fe527-2c47-4e20-9c02-3425cf4da603). It says nothing about the tests. The run above was built in smaller steps.

On the development machine, all on 9400c79d:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  4b3115c0-c45c-43af-b5ed-117be385d939).
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98 passed (run
  0fdf4a47-e586-45eb-a9d4-6d786d335c7b).
- These passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's 13 commits),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) on the changed files names only one file, which main already had unformatted.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The tests of the installer. The round changes nothing that they cover.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase.
- The project's own on-demand CI. Landing does not require it.
