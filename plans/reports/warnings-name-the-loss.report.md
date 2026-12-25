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
