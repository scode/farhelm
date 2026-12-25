# Approval cards that move, and screen readers

## What this was about

This concerns the desktop app's approval cards (the cards that ask you to allow something an agent wants to do) and
presses made with a screen reader. Three problems from the review queue could make a press reach a button you had not
chosen:

- On Linux, answering an approval card with the mouse while a question was open underneath moved the keyboard to a
  button in that question. It could land on Delete, so the next Enter deleted a machine.
- An approval card could jump just as you clicked, because a line appeared above the terminal or the window was resized.
  A click meant for Deny could then land on Allow.
- A screen reader can list controls that are behind a dialog or scrolled out of view. Pressing one pressed whatever was
  drawn at that spot, which could be a dialog's Delete.

On 2026-12-24 you decided all three with one answer: "Ignore stray input everywhere". For these you chose that clicking
a card button leaves the keyboard where it was, that a card's existing short pause restarts when the card moves, and
that a screen reader's press counts only if the chosen control is really on top, with the fix in Farhelm's copy of its
UI library.

The plan did what that asks. A press on an approval card, on its buttons or on its scrolling text, no longer moves the
keyboard, on any platform. When a card's answer buttons move or change size, they pause for 0.7 seconds, dimmed as in
today's pause. One exception, in a very short window, is under the open questions. A screen reader's press on a covered
or scrolled-away control does nothing.

## Things you should know

- **The Add host dialog pauses too.** When you open it from a card and that card moves behind it, the dialog's buttons
  dim for 0.7 seconds. The plan chose this because the two share one pause.
- **In a window too short to show a whole card, a pause can start although no button moved.** There the whole approval
  area scrolls, and Farhelm restarts the pause whenever the distance it can scroll changes, for example because the
  window got taller. The spec-compliance review found that, before this was added, such a resize could move the buttons
  with no pause, which the plan had not foreseen. The cost is at most a short wait. Your own scrolling still starts no
  pause.
- **A move of less than half a pixel does not count as a move.** Nobody can see one, and without this, rounding could
  start a pause while you scroll.
- **Two existing tests changed; the plan expected the first not to.** The first shrinks the window and clicks Deny at
  once, which the new rule pauses. It now waits out the pause first. The second had relied on a click moving the
  keyboard to a card, and now checks that the keyboard stays in the field you were typing in.
- **No real screen reader was used.** The tests send the app the same request a screen reader sends. They fail when the
  new check is switched off.
- **The screen reader fix is in Farhelm's copy of its UI library**, as you decided, as one more separate patch of about
  90 lines there plus its test. It has to be carried along when that library is updated.
- The plan asked for no special release note. Each PR has the usual draft changelog entry, to keep or drop at release
  time. Nothing is needed from you now.

## Open questions and possible follow-ups

- **In a very short window, Farhelm itself can scroll the approval area without a pause**, when the keyboard returns to
  a card's button that is out of view. The buttons then move under the mouse, so a click meant for Deny could still land
  on Allow. Left over because it comes from reading the code only, needs a window shorter than one card, and the plan
  settled that scrolling this area starts no pause.
- **A screen reader may still be able to move the keyboard to a control behind an open dialog.** It can ask for that
  without pressing anything, and the UI library does it without looking at the dialog, although the page behind a dialog
  should not get the keyboard (R-1Q5TH). Whether Farhelm then moves the keyboard back into the dialog is not checked.
  Left over because it was so before this plan, the decision was about presses, and it comes from reading the code only.
- **A review queue item about the voice shortcut in Settings needs a second look**
  (`trailing-settings-voice-rebind-arms-without-focus.md`). It says that on a Mac, when an approval card over Settings
  has the keyboard, Change shortcut starts listening for keys but misses some of them. The way it gives to get the
  keyboard onto the card is a click on the card's text, which no longer does that. Left over because the item belongs to
  triage and not to this plan.

## The PRs

- [#6184](https://github.com/scode/farhelm/pull/6184/changes): a press on an approval card leaves the keyboard where it
  was.
- [#6192](https://github.com/scode/farhelm/pull/6192/changes): a card's answers pause when they move or change size.
- [#6219](https://github.com/scode/farhelm/pull/6219/changes): a screen reader's press on a covered or scrolled-away
  control does nothing.

## Checks run, reused and skipped

Run on the finished stack, and passed:

- Every unit test of the desktop app: `cargo nextest run -p farhelm-gui --lib`, 5346 passed (recorder run
  `f55e4485-8157-49ae-9e6d-ffccbf2bf911`). 19 are left out by default, such as benchmarks and the screenshot scenes.
- The tests of Farhelm's patches to its UI library, in the form `.agents/validation.md` gives (recorder run
  `039bafa2-e530-4fc9-bbc5-dcb628cc3533`). The new patch file reproduces the changed library exactly.
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings` and `cargo fmt`.
- `scripts/check-test-sleeps.py`, `scripts/spec-for check`, `scripts/check-agents-md.py` and
  `releasing/check-changelog.py format`.

The protections in the first and third PR were also switched off once, to see their tests fail. On the second PR, the
two tests added for review findings were seen to fail before the fixes.

Skipped:

- Trying it by hand in the app, on Linux or a Mac, and with a real screen reader. The tests draw the real cards and
  dialogs and send real clicks and keys, but in a simulated window.
- The screenshot comparison. A card that is not paused looks as before, and the paused look already existed.
- Everything outside the desktop app. Nothing there changed.

## Review gate's outcome

- The code reviews (a fresh Opus reviewer at high effort for each PR) had four findings on the first PR, two on the
  second and two on the third. All are fixed. The most serious one was in the second PR: on some screen scales,
  scrolling a card area could have started a pause. The fixes were tested, but not sent through another code review,
  because each was small and did what the reviewer had asked for.
- The spec-compliance review found wrong or missing rule text and comments on the first PR, corrected without repeating
  the review. On the second it found the resize in a very short window described above, and one rule summary that said
  too much. Both are fixed, and a review of only that fix was clean. The third PR was clean. The review of the whole
  stack found one test missing from a rule's list of tests, also corrected without repeating it. No finding needed a
  decision from you.
- The review of on-screen wording was skipped, because no on-screen text changed.
