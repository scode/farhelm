## What this was about

Much of the plain text Farhelm draws was silent to a screen reader: billing notes in Settings, why a tunnel could not be
allowed, what a directly integrated agent is doing, key hints. Farhelm named each of these texts, but screen readers
read plain text from a second field, and most of it left that field empty. Earlier fixes filled it in one text at a
time, and the tests didn't notice the silent ones because they read the name.

Now any plain text that has a name is readable without the author doing anything, and the tests read what a screen
reader would. On approval cards, a screen reader now gets which host and session are asking, and the labelled rows that
Farhelm words itself, such as "What this does", which says that a new Tensorlake sandbox bills while it runs. Other
parts of the card are still silent, among them the notes after those rows; they are listed under the follow-ups. As you
decided, session titles are in quotation marks there, so a session named "title unknown" can't pass for Farhelm's own
words.

## Things you should know

- Nobody has listened to this with VoiceOver or any other screen reader. It rests on reading the source of the
  accessibility library Farhelm uses and its macOS and Linux adapters, and on tests of what Farhelm hands to it.
- Making text readable would also have made many rows read twice, once as the row and once as the text inside it. I
  logged every such case that came up while the whole desktop test suite ran, and made the inner text part of its row. A
  row that no test draws could still be read twice. There were more than the plan expected, nearly all in the launcher:
  search results, recent setups, templates, hosts, repositories, custom agents and More options. Outside it were the
  quick switcher, Trash, custom agents in the Settings navigation, and the hosts listed in the recipe editor. The fix is
  the same small one each time, so I didn't treat it as going beyond the plan.
- The warnings in the question before a configuration import may be read twice. I left that because hearing a warning
  twice before replacing everything is better than losing it.
- One visible text changed. An old Bash or Zsh setup that was saved with a container now says "container" in its hover
  help and in narrow search results, as old agent setups already did. Its row name is now the only part a screen reader
  gets, so it had to be complete.
- The plan that adds the sandbox size and billed preparation to the approval card had not landed when this was built. If
  it adds them as rows in Farhelm's own words, as its plan says, they are readable without more work. A test covers
  every such row and stops compiling if someone adds a new kind of row without deciding.
- The product rule that consent, warning and status text reaches screen readers (R-R6TZG) now says in its short form
  that some approval text is a known gap. The plan had meant to leave that line alone, but the spec-compliance review
  pointed out that it promised more than the app does. The list of silent approval text is also longer than the one in
  the plan: it adds the "Agent request" badge, the count of waiting requests, and choices such as the agent, the model
  and a template's permission mode. These were silent before this work too.
- The approval card used to give a screen reader only the words "From host", without the host. I looked for other text
  that gives its heading and leaves out its value, and found none.

## Open questions and possible follow-ups

- Some approval text is still silent, so someone using a screen reader can't yet check everything they are allowing. You
  decided at planning to leave it for a follow-up. This plan makes text readable where Farhelm had already named it for
  screen readers, and these parts have no such name, so each needs its own change. They are recorded as a known gap in
  the product rules (R-R42A3), but nothing in `TODO.md` tracks them. I recommend a follow-up plan for them. Still
  silent:
  - On an approval card: the "Agent request" badge, the "1 of 3 waiting" count, values that wrap or are drawn as a chip
    (names, titles, a link's address, permission flags, and choices such as the agent, the model or a template's
    permission mode), the text inside the command, resume command, wrapper and prompt boxes, the fixed notes, and why an
    answer was refused.
  - In an agent's Add host request: who is asking, and the details you would approve.
  - Whoever makes a session's title readable there has to put it in quotation marks. An unknown title would read
    "Session: Title unknown", and a session can really have that title (R-V4DS0, R-XERM0).
- Text that appears or changes on its own is readable, but a screen reader isn't told about it. The plan left this out
  because it means deciding what may interrupt you. The review queue has four cases: a direct agent's connecting
  message, why a tunnel could not be allowed, whether the microphone is ready, and the notice that voice input failed.
  The spec-compliance review found two more that aren't in the queue or in `TODO.md`: update progress and outcomes, and
  the launch status at the bottom of the window. The product rules already promise that those are announced (R-CN3TN,
  R-E733N), and from reading the code they aren't. That was so before this plan. I recommend a follow-up for those two
  first, since what they should announce is already decided.
- Text that Farhelm never named for screen readers is still silent, and nobody has checked every screen for it. The plan
  left that check out because it is large and wasn't needed for this defect. Besides the approval text above, two cases
  are known: the launcher headings "Custom approval flags" and "Wrapper prefix" are silent, although the values under
  them are read. They are in the review queue.

## The PRs

- [#6000](https://github.com/scode/farhelm/pull/6000/changes): the default in Farhelm's copy of the GUI library, as a
  patch of its own; the approval card's From line and own-words rows; the rows that would have been read twice; the test
  helpers; the rule text; and the review queue, where five findings are removed and four are narrowed to what remains.

## Checks

Run now, on Linux, and passed:

- The whole desktop app library suite: `cargo nextest run --locked -p farhelm-gui --lib`, 4,940 tests passed and 4 were
  skipped: three belong to the screenshot comparisons, and one writes the agent logo files instead of testing anything
  (run `15d81d34-3330-460c-9b0f-7912d56287a8`). The two code review fixes came after that build, so the approval and
  launcher tests ran again on the final code: 261 passed (run `09578d0b-39b7-4702-b0dc-27fb168905c4`).
- The tests of Farhelm's changes to the GUI library:
  `cargo test --locked --manifest-path vendor/gpui-pre/Cargo.toml --features test-support --test native_key_metadata --test driver_record --test hitbox_occlusion --test reduce_motion`,
  9 passed (run `11495113-b222-438f-8454-257c5c0dc3ae`). To check that the new test catches the defect, I also ran its
  file (`driver_record`) with the new default taken out. The new test failed, as it should, and the other test there
  passed (run `7b41d10d-8b78-4f4c-a5cd-824d50e46b34`).
- The new patch reverses cleanly, and applying it again gives the checked-in code.
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `scripts/check-gui-lints.py`,
  `scripts/check-test-sleeps.py`, `scripts/spec-for check`, `scripts/check-agents-md.py`,
  `releasing/check-changelog.py format`, `scripts/todo-picker.py check`, and `dprint check` on the edited files.

Reused: nothing.

Skipped: the screenshot comparisons, because what is drawn changes only for an old shell setup saved with a container,
which none of the pictured scenes has. Also the supervisor, helm, installer and real-agent tests, because none of that
code changed.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found nothing blocking and three small points. Two were fixed:
  the session ID on the From line would have been read twice, and the container wording above. The third was left: an
  older finding in the review queue mentions, in passing, a helper this work removed. That finding describes the code at
  an older commit, and its point doesn't depend on the helper.
- The spec-compliance review: reviewed, then corrected locally. Its two findings were the rule wording described under
  "Things you should know", and no code changed for them. It also noted that update and launch status isn't announced
  although the rules promise it, which is under "Open questions and possible follow-ups".
- The user-facing text review: clean.

### Landing

#### What else landed

This plan was one of five that landed together, in this order: link previews that count only once seen whole
(`tunnel-hint-covered-presentation-wait`, #5996), slash menu clicks after a dropped connection comes back
(`slash-click-reconnect-presentation`, #5999), the slash menu's "Choose again" note
(`slash-moved-default-pre-refusal-frame`, #5998), Enter after dictating to a terminal (`terminal-dictation-and-links`,
#5997), and plain text that screen readers can read (`screen-reader-labels`, #6000).

Many changes to the desktop app reached main after this plan was built. None of them adds text that would now be read
twice or stay silent because of this plan. The plan that adds the sandbox size and billed preparation to the approval
card still hasn't landed. The rebase had no conflicts.

#### The landing's review

Two reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs. Four more
reviewers checked how the five plans and the recent changes on main work together. The first of them didn't read
everything it was meant to, so three others covered the rest. They found nothing to fix here.

The comparison with reference pictures did find something, which the executor couldn't see because it skipped those
pictures. One launcher picture sets up its scene by checking that a remembered wrapper command is named beside the
folded "More options" row. This plan made that text part of the row's own name, so the check failed. I changed the check
to look for the text there. The app itself was right, and looks the same.

The executor's report still stands, except that its test runs were made before the rebase, and the pictures it skipped
have now been compared. The runs under Checks replace the passing ones. The runs that show the new tests failing without
the fix were not repeated.

#### Leftover

The executor's report names all of these. The missing trial with a real screen reader is under its "Things you should
know", the rest under its open questions.

- **Some approval text is still silent, so someone using a screen reader can't check everything they are allowing.** I
  left it because you decided at planning to leave it for a follow-up. The product rules record it as a known gap, but
  TODO.md doesn't track it. I recommend a plan for it, as the executor does.
- **Text that appears or changes on its own is readable, but a screen reader isn't told about it.** I left it because
  the plan put it out of scope: someone has to decide what may interrupt the user. For two of the cases, update progress
  and the launch status at the bottom of the window, the rules already promise it. I recommend doing those two first.
- **Nobody has checked every screen for silent text, or listened to the app with a screen reader.** I left the first
  because the plan put it out of scope for its size. The second needs a person at a real machine, which the landing
  doesn't have.

#### Checks

Checks run now, on Linux, on the round's five plans together. The code that landed is the same as in commit f70b15ad.
The commits on main have other IDs. The library suites ran just before the landing's two fixes, on commit 45d0da19. The
app's code there is identical: the fixes changed one entry in the rule history and the setup check of one reference
picture. The lint and the reference pictures ran on the landed version.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 5006 passed in all (runs 2aaf8c43-ec3c-43d5-bc93-a3a4a37fae40 and a9cde7e1-a636-404f-b8d6-26ece3b525dd).
  The 4 other tests in the suite are ignored by design.
- The tests of Farhelm's changes to the GUI library,
  `cargo test --locked --manifest-path vendor/gpui-pre/Cargo.toml --features test-support --test native_key_metadata --test driver_record --test hitbox_occlusion --test reduce_motion`,
  on a boat sandbox: 9 passed (run b7f1d5e8-b765-4528-99a0-a0449670ae4e). The patch file for this round's change to that
  library matches the checked-in code.
- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2567 passed (run f6a9b4ff-a873-474e-ae39-4ffcbed81301). The 13 others are ignored by design.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py`, which compares every scene of the app with its reference picture: all match
  (run 1eb699cc-dd57-4a5c-8f55-ff5a2f34ba35). An earlier run of some of the scenes (run
  edbd34fd-908b-4342-bd95-e713d2338258) failed only on the setup check described in the notes for
  `screen-reader-labels`, before the landing corrected it.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py` and
  `python3 -B scripts/test-gui-agent.py` passed on the landed version.

Not a clean pass: `dprint check` on the changed Markdown files reports only an older entry in the archive of triage
decisions. That file's older records are not edited, so it was left alone.

Skipped:

- The helm library suite, the end-to-end tests, the smoke test that drives the real app, and the installer and
  provisioning tests, because this round changes only the desktop app and its copy of the GUI library.
- A Mac and a real screen reader. The landing has neither.
- On-demand CI. Landing does not require it.
