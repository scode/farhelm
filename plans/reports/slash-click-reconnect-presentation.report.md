## What this was about

In an Antigravity (ACP) session, typing `/` opens a menu of commands, among them Farhelm's own `/clear`, which starts a
new conversation and discards prompts still waiting in the queue. After a dropped connection comes back, the app gets a
fresh copy of the conversation. If you pressed a key at that moment, the app could prepare the new picture before the
screen showed it, and a click on `/clear` then counted against the reconnected session. Its queued prompts were
discarded before you had seen them. The window is a fraction of a second, but the loss can't be undone.

An earlier fix refused clicks on a menu prepared before the reconnect, and had put this remaining case down as accepted
early input. In triage you chose to close it, together with four other gaps in the same menu.

A click in the menu now counts only once the screen shows the menu over the reconnected conversation. Until then the
click does nothing, and the draft and the open menu stay as they were. Clicking again once the screen has caught up
works as usual.

## Things you should know

- **A click right after a reconnect can be ignored without a message.** That is how the menu already treats a click on a
  row that has just moved. It lasts about one screen refresh.
- **A small side effect on Enter and Tab.** If a reconnect, a change to the agent's command list and a key press all
  land within about two screen refreshes, Enter or Tab may act on a preselected row that moved before you saw it. The
  plan's own check on which pictures count as shown causes this. The menu's rules already accept that kind of gap
  (R-51AQN, R-5NHH8), and the code now says so.
- **No separate release note.** The unreleased changelog entry for the earlier reconnect fix now covers this case too.
- **One small spec edit beyond the plan.** The rule on what counts as shown on screen uses this menu as an example, and
  the example now mentions the reconnect (R-TS3VJ). What the rule requires is unchanged.

## Open questions and possible follow-ups

- **Enter on `/clear` can still act on a reconnected conversation the screen doesn't show yet.** With `/clear`
  highlighted, pressing Enter in that same moment runs it and discards the queued prompts. This was so before this plan.
  I left it because the triage decision covers clicks only, and extending it changes what the keyboard does. My
  recommendation is to hold Enter on `/clear` to the same check, since the loss is the same.

## The PRs

- [#5999](https://github.com/scode/farhelm/pull/5999/changes): clicks in the slash-command menu wait until a reconnected
  conversation is on screen.

## Checks run, reused and skipped

- **Run:** all 671 tests of the direct agent view passed (run `b98ffb41-d265-465a-958d-fe7fb9d154bd`). Two are new: one
  clicks `/clear` over a reconnected conversation not yet on screen, and one covers a picture the reconnect replaced
  before it was ever shown.
- **Run:** each new test failed, as it should, with the check it covers removed (runs
  `cfd79d73-5962-4b05-8fa2-2fe7ec1578a6` and `e192fb13-4fca-44a2-be72-096209c43371`).
- **Run:** after the code review's corrections, which changed only comments, test descriptions and spec text, the 17
  menu click tests passed again (run `0813d5c2-f69f-4f48-b234-2268f7ce16f7`).
- **Run:** formatting, the changelog format and the spec consistency check, all without errors.
- **Reused:** the full 671-test run, the lint of the desktop app crate and the test delay check come from before those
  corrections. They still apply because no code behavior changed since.
- **Skipped:** the other test suites, because the change stays inside the desktop app's slash-command menu. It was not
  tried in a running app: the timing can't be reproduced by hand, and the tests set it up exactly.

## The review gate's outcome

- **Code review (Opus, high effort):** nothing of high or medium severity. Its four low findings were corrections to
  comments, test descriptions and one rule's example. All are fixed.
- **Spec-compliance review:** reviewed clean, covering both the PR and the whole plan. Only the PR's own number was
  filled in afterwards. It also noted the Enter case above, and two optional wording suggestions I left because they
  change no meaning.
- **User-facing text review:** skipped, because no text in the app changed.

### Landing

#### What else landed

This plan was one of five that landed together, in this order: link previews that count only once seen whole
(`tunnel-hint-covered-presentation-wait`, #5996), slash menu clicks after a dropped connection comes back
(`slash-click-reconnect-presentation`, #5999), the slash menu's "Choose again" note
(`slash-moved-default-pre-refusal-frame`, #5998), Enter after dictating to a terminal (`terminal-dictation-and-links`,
#5997), and plain text that screen readers can read (`screen-reader-labels`, #6000).

Another fix for clicks in this menu (#5971) reached main after this plan was built. With it, a click also counts only if
the command stands where the screen shows it. The next plan in this landing (#5998) changes how the menu treats Enter
and Tab. The three work together: a click needs the command in its place and the reconnected conversation on screen, and
neither check can keep refusing clicks once the screen has caught up. The rebase had conflicts in the triage records and
in one rule's text, where I kept both sides.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs. Four more reviewers checked how the five plans
and the recent changes on main work together. The first of them didn't read everything it was meant to, so three others
covered the rest. They found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
the passing ones. The runs that show the new tests failing without the fix were not repeated.

#### Leftover

**Enter on `/clear` can still discard the queued prompts of a reconnected conversation that isn't on screen yet.** This
is the open point in the executor's report, and it was so before. I left it for the executor's reason: your triage
decision covers clicks only, and this changes what the keyboard does. I recommend one small plan for it, together with
the open point of the "Choose again" plan (#5998), because both are about Enter in this menu.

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
