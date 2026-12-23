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
