### What this was about

In an Antigravity (ACP) session, typing `/` opens a menu of commands with one highlighted, and Enter runs it. The agent
can change its command list at any moment. If it swaps the highlighted command just before the user presses Enter,
Farhelm refuses the key and says "That command is no longer shown. Choose again."

That refusal could be undone too early. If the agent put the first command back at once, Farhelm compared it with a
picture of the menu from before the refusal, decided the user had seen it, and removed the note. A quick second Enter
then sent the command, with any attached files, while the screen could still show the other command and "Choose again".
Tab, which writes the highlighted command into the editor, had the same problem.

At triage you decided to fix the code and the written rule: only a menu drawn after the refusal, and actually shown,
should count. It is a rare race, found in code review; nobody is known to have hit it.

### Things you should know

- **What the user sees now.** After such a refusal, Enter and Tab do nothing until the screen has caught up, which is
  normally the next frame. Then the note goes by itself and the keys work as usual. At worst the user presses the key
  once more.
- **A second case is fixed too.** Review found that if the agent withdrew every matching command right after the
  refusal, a quick second Enter sent the unfinished text in the editor (such as `/a`) to the agent, with the attached
  files. It now waits in the same way. Once the empty menu has been on screen, Enter sends the text as typed, as it
  always has.
- **The code departs slightly from the plan's wording.** Suppose the user had seen an empty menu just before the
  refusal, and the menu is empty again after it. Followed to the letter, the plan would have left "Choose again"
  standing beside "No matching command" until the user did something. The note now goes by itself there as well.
- **The rule on the menu's keys gained two short clauses** the plan did not list, for these empty-menu cases (R-51AQN):
  one makes Enter wait until the emptied menu has been shown, the other lets the note go once it has. They follow from
  your triage decision and only make the guard stricter, so neither needed your approval.
- **The PR extends an existing changelog entry**, although the plan called for no release note. The entry describes the
  refusal itself, which is not released yet.
- **Overlap with unlanded work.** The plan that makes clicks on this menu wait for a shown menu (#5971) edits the same
  file and the same rule. The two changes do not conflict in behavior; whichever lands second has text to merge.

### Open questions and possible follow-ups

- **The first Enter can still send unfinished text.** Suppose the user sees a command highlighted, the agent withdraws
  every matching command, and Enter arrives before the screen updates. No refusal has happened yet, so Enter reads the
  editor as typed and sends, say, `/a` with the attached files. This was so before this plan. It was left because the
  current rule says Enter reads the text as typed when no command is highlighted, and changing that is your decision,
  outside what you triaged. I recommend a small follow-up that refuses this Enter with the same "Choose again" note. The
  cost is an occasional extra key press; the alternative is to leave it as it is.

### The PRs

- #5998: after "Choose again", Enter and Tab wait for a menu drawn since then and shown. The only PR.

### Checks

Run on the final code (only comments, the rule history and the changelog changed afterwards):

- All 691 tests of the view that shows ACP sessions such as Antigravity's, through the test recorder: all pass (run
  `bf0602b5-f9d9-4c2f-8b74-e6ccf0610e32`). Three of them are new: the first command put back, every command withdrawn,
  and the note over an empty menu.
- Lint, formatting, the GUI lints, the test-delay check, the changelog format check and the spec tree check: all pass.

Run to show that the new tests catch the problems, each with part of the fix taken out. In each run only the new test
for that part failed, as it should:

- without the wait on the keys (run `12a0a27d-4065-48bf-819a-09872dba9465`) and with the old check on the note (run
  `d2208aa4-0703-4ab5-96b1-77d8d19c4ad3`), both on an earlier version of the fix;
- with the plan's literal wording (run `4bcc79a0-e389-4265-b370-942ee6fb88cb`);
- without the wait over an emptied menu (run `86acfb40-c162-4f4d-9d41-4f27ebf790cf`).

Two other runs failed because of a mistake in one new test while it was being written, not in the product (runs
`edd008e8-cfc9-46bc-b8a7-c8690c14feca` and `9666cc7f-70b1-43c2-80be-0d447a427f80`).

Skipped: other test suites, since only this view changed, and a real Antigravity session, where the race cannot be
timed.

### Review outcomes

- **Code review:** two passes, the second after the empty-menu fix. Nothing serious; two small findings and some comment
  and wording fixes, all applied.
- **Check against the product rules:** the first review found the second case above and a wrong date in the rule
  history. After both were fixed, a second, narrower review was clean. Comments, the rule history and the changelog were
  then corrected without another review.
- **Wording review:** skipped, because no text in the app changed.

### Landing

#### What else landed

This plan was one of five that landed together, in this order: link previews that count only once seen whole
(`tunnel-hint-covered-presentation-wait`, #5996), slash menu clicks after a dropped connection comes back
(`slash-click-reconnect-presentation`, #5999), the slash menu's "Choose again" note
(`slash-moved-default-pre-refusal-frame`, #5998), Enter after dictating to a terminal (`terminal-dictation-and-links`,
#5997), and plain text that screen readers can read (`screen-reader-labels`, #6000).

Two fixes for clicks in this menu came in after this plan was built: #5971, already on main, and the previous plan in
this landing (#5999). They edit the same code and the same rule as this one. I merged the texts by hand and kept what
each side says. Clicks have their own checks, and this plan's wait applies to Enter and Tab, so none of them undoes
another. A click on another command also still works while the note is up. This settles the overlap that the executor's
report warns about.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and found one thing to fix. The rule history
said that you had decided all of this change at triage. You decided the case where the agent puts the first command
back. The executor added the cases with an empty menu. Its report says they follow from your decision and only make the
check stricter, but you didn't decide them yourself. I corrected the history entry. Nothing in how Farhelm behaves
changed.

Four more reviewers checked how the five plans and the recent changes on main work together. The first of them didn't
read everything it was meant to, so three others covered the rest. They found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
the passing ones. The runs that show the new tests failing without the fix were not repeated.

#### Leftover

**The first Enter can still send unfinished text.** This happens when the agent withdraws every matching command just
before the key. It is the open point in the executor's report, and it was so before. I left it for the executor's
reason: the current rule says that Enter sends the text as typed when no command is highlighted, and changing that is
your decision. I recommend refusing that Enter too, in one small plan with the open point of the previous plan (#5999).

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
