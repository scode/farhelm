### What this was about

Four review findings described the same kind of gap: a question that asks before something destructive left out part of
what it was about to do, or let that part slip out of view. Your triage decision about this covered eleven findings. The
other seven are in other plans.

- **Deleting a session in a sandbox or container.** The warning that the whole sandbox may go shared a scrolling line
  with the session's title. A very long title, which an agent can set, pushed the warning out of view while the Delete
  button stayed visible.
- **The same Delete, about the checkout.** It didn't say that the checkout skips Trash. An ordinary session's checkout
  goes to Trash, so a user would expect to get uncommitted work back.
- **Importing a configuration.** The question mentioned only "checkout settings". An import also replaces folder trust,
  what agents may do without asking, and the commands run in new checkouts.
- **Finishing a cut-short uninstall.** When the first try stopped halfway, Farhelm can finish without a connection to
  the host. It offers the same when its service there has stopped and been removed. It can't list sessions then, but it
  ended whatever still ran there without saying that there might be any.

During triage on 2026-12-24 you decided that a question must show everything the user agrees to, or say what it isn't
showing. For the import that means one fixed sentence, not a list of what the particular file turns on.

All four questions now say what they do. In the Delete question, only the line with the sandbox's name and the session's
title scrolls, with the wheel or the keyboard. The warning and both answers stay in view.

### Things you should know

- **The new wording:**
  - Delete in a sandbox or container: "The checkout is deleted permanently (not moved to Trash) unless another session
    uses it." The bulk Delete question says the same for such a session.
  - Import: "It also replaces folder trust, what agents on imported SSH hosts may do without asking, and the commands
    run in new checkouts."
  - Uninstall without a connection: "Farhelm couldn't check this host for running sessions. Any still running there will
    end."
- **In a small window, the import warning can still start below the visible part.** The import question is long and
  scrolls, while its buttons stay visible, so a user could confirm without having scrolled down to the warning. Cancel
  has the focus when the question opens, the keyboard and the wheel both reach the warning, and screen readers get all
  of it. The plan asked only that the warning can be reached. Keeping it always in view would need a different layout,
  so I left that as a possible follow-up.
- **The uninstall warns; it doesn't refuse.** The files left on such a host don't reliably show whether a session still
  runs, and refusing could leave a host whose uninstall can never be finished.
- **One refusal was corrected too.** When Farhelm can't connect to a Linux host but its service still runs there,
  uninstall refuses and suggests stopping the service. It used to say that this ends the sessions, which isn't always
  true. It now says that stopping may end them, and that the uninstall ends any that are left.
- **Screen readers now get the warnings in Farhelm's questions.** The warning lines of Delete, Stop and other questions
  were drawn without being announced. Moving the sandbox warning to a line of its own would have silenced it as well, so
  I fixed this for all questions. The review feedback queue already had a finding about this. I cut it down to what is
  left (see the follow-ups).
- **The product rules changed only as you approved in the plan:** what the Delete, import and uninstall questions must
  say. I worded two of them more briefly than the plan did, because of a file size limit, with the same meaning.

### Open questions and possible follow-ups

Nothing here needs a decision from you.

- **Some other lines are still silent for screen readers:** the line under a dialog's title, and the reason a failed
  answer gives when it is in Farhelm's own words. None of them says what an answer destroys. I left them because this
  plan is about warnings, and these lines are drawn by other code. They stay in the review queue, moved from high
  priority to other.
- **Another queued plan adds to the same sandbox warning** (`deletes-spare-what-you-use`). It adds that snapshots which
  a recipe builds on are kept. Whichever of the two lands second has to keep both sentences. That plan's file already
  says so.

### The PRs

- [#6144](https://github.com/scode/farhelm/pull/6144/changes): keeps the sandbox or container Delete warning in view
  with any title, and gives screen readers the warning lines of all questions.
- [#6145](https://github.com/scode/farhelm/pull/6145/changes): says that such a Delete skips Trash.
- [#6146](https://github.com/scode/farhelm/pull/6146/changes): says that an import replaces trust, permissions and
  commands.
- [#6148](https://github.com/scode/farhelm/pull/6148/changes): warns when an uninstall can't check for sessions, and
  corrects the refusal.

### Checks

Run now, on a Linux sandbox:

- The whole desktop app test suite, on the final code of all four PRs: 5258 passed, 4 skipped. The skipped ones are the
  picture comparisons and an icon writer, which run only on request (`cargo nextest run -p farhelm-gui`, run
  9fa68477-eb2c-41c9-ae0e-32d5971586bb).
- The uninstall and setup-plan tests of the server side and all wire-format tests, on the same code: 495 passed
  (`cargo nextest run` over a selection of `farhelm-helm` and all of `farhelm-proto`, run
  2f5ed909-438a-4f07-b947-09590b72ff9e).
- The lint check of the three changed packages with warnings as errors, on the same code: clean
  (`cargo clippy -p farhelm-gui -p farhelm-helm -p farhelm-proto --all-targets -- -D warnings`).
- The stack compiles at each of the three lower PRs, tests included (`cargo check -p farhelm-gui --tests`).

Run now, on the development machine:

- The source checks for formatting, changelog fragments, test delays, instruction files and the spec tree: clean
  (`cargo fmt`, `releasing/check-changelog.py format`, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`,
  `scripts/spec-for check`).

Three earlier runs failed while I was building this: one on a missing import that stopped the compile, one on a test
helper that also picked up the question's title, and one on the new import test, which looked for the banner under a
name it didn't have (runs b445a34c-dd28-46e5-b77e-479658650443, 216884b0-1d2f-43c8-8205-0f49d7d63a80 and
3cdd27aa-7e69-47b6-8a06-f688ac83be36). All were mistakes in the unfinished change and are fixed.

Reused:

- Picture comparisons: a full capture in both themes, made before the last edits, which don't change what is drawn. Only
  the pictures of the sandbox Delete and of two forms of the import question changed. I looked at all six and published
  them (`scripts/check-gui-goldens.py --update`). No picture shows the uninstall with its new warning; a test checks
  that the warning is drawn above the steps.

Skipped:

- The rest of the server-side tests, and the other packages': the only server-side code that changed is the uninstall
  plan and its texts.
- An uninstall on a real host cut short halfway, and any Mac: none was available to this run. Tests with a simulated
  host cover the offline uninstall on Linux. For a Mac, a test covers the plan and its warning.
- A real screen reader: tests check what the app hands to one.

### Reviews

- Code review: one fresh reviewer per PR. The first found that the sandbox warning had gone silent for screen readers,
  which led to the fix above. The others found small things in tests, comments and wording. All were addressed.
- Spec-compliance review: each of the three PRs that change rules, then the whole stack. Those three reviews were clean.
  The whole-stack pass found two small places where the change didn't follow existing internal coding rules: how the new
  screen-reader labels are identified, and two new layout tests that didn't use the app's real fonts. I fixed both and
  checked them locally, without another review pass. Nothing needed your approval beyond what you had decided.
- User-facing text review: 2 wording fixes applied, the same one for sandboxes and containers: "(not moved to Trash)" in
  parentheses, because the commas could be read as saying that a shared checkout goes to Trash.

### Landing

#### What else landed

This plan landed right after `approvals-show-hidden-text` (#6150 to #6153), which makes approval cards show or announce
everything you allow. The two don't affect each other.

Main had gained other work since this plan was built: held keys and double-clicks no longer answer Farhelm's own
questions (#6120 to #6129), changes to how the chat view lays out its rows, pasted text that loses hidden control
characters (#6141), a settings flag that is refused among Claude's custom permission flags (#6142), and proxy passwords
that stay hidden in container errors (#6143). The first of these changes the same questions as this plan. A reviewer
read the two together and found that both still work: the warnings stay in view, and a stray click still doesn't answer.
The rebase met conflicts only in the triage and history documents, where I kept both sides.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found nothing that breaks a rule and nothing that needs a decision from you. They
found three small things, and I fixed all three:

- **One test no longer passed after the rebase.** Main had gained a check of the sandbox Delete question that looked for
  the warning where this plan no longer draws it. The app was right and the test was out of date. It now reads the
  question's lines the way the plan's own tests do (#6144).
- **One warning in the bulk Delete question was still silent for screen readers:** the line saying what happens to a
  session's checkout. That was so before the plan. The report says that Farhelm's questions now give screen readers
  their warnings, so I made it true for this line too (#6144).
- **A screen reader could read some warnings in the import question twice:** the red banners (what an import replaces,
  and that the file comes from another version of Farhelm), and the line that names your unsaved Settings changes. That
  was so before the plan, but the plan made the banner longer. Each is now read once (#6146).

Two more reviewers then checked these fixes by reading and found nothing wrong with them. Tests cover the first two
fixes and, for the third, the red banner that says what an import replaces. No test checks that the line about unsaved
changes is read only once.

#### What changed in the report

- The report's test results are from before the rebase and the landing's fixes. The results below replace them.
- The report says that screen readers now get the warnings in Farhelm's questions. That wasn't true of the bulk Delete
  line until the second fix above. The report also says that nothing still silent tells the user what an answer
  destroys. That is too broad: see the first leftover.

#### Leftovers

- **Screen readers still don't get the steps of a host's setup or uninstall,** which say what is installed or removed.
  In the bulk questions, they also don't get a running session's status or the words "Unknown host". A reviewer found
  this. It was so before the plan, and the new uninstall warning itself is read out. I left it alone because this plan
  is about the warnings, and added these places to the finding in the review queue
  (`question-consequences-silent-to-screen-readers.md`).
- **An uninstall without a connection can fail where its warning says that sessions "will end".** It takes someone
  deleting Farhelm's program folder on the host by hand while its sessions still run. The uninstall then stops, says
  that they may still be running and how to end them, and keeps the host in the list. The uninstall failed in this case
  before the plan too, but the promise that sessions will end is new. Farhelm's own uninstall can't cause it, and the
  user gets a clear message, so I left it alone.

The executor's leftovers still stand, with the reasons in the report: the import warning can start below the visible
part in a small window; the line under a dialog's title, and some reasons for a failed answer, are still silent for
screen readers and stay in the review queue; and the queued plan `deletes-spare-what-you-use` will add to the same
sandbox warning and has to keep both sentences.

Nobody has tried any of this with a real screen reader, on a Mac, or with a real uninstall cut short halfway.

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
