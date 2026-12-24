## What this was about

When you point at some web links in a terminal or in an Antigravity (Farhelm) conversation, Farhelm shows a preview of
where the link goes. A click counts only once the whole preview has been on screen, and a refused click says why. Until
now, a click that came too early, or with no preview open, said to enlarge the window. That doesn't help when the
preview fits.

You asked for wording without that advice, and chose this sentence at planning: "Can't open link: the link preview
wasn't fully shown when you clicked. Move the pointer away and hover again." The app now says that when the preview fits
the window but you hadn't seen it whole, or when no preview was open. This includes a second click on a refused link
without moving the pointer.

## Things you should know

- The advice to enlarge the window is still there for a preview the window is too small to show, on the first click and
  on a repeat click. The message for a preview covered by another panel is unchanged.
- Which clicks are accepted has not changed. The messages for file paths have not changed either, so one of them can
  still give the wrong advice (see the follow-ups).
- The code review found one more case with the wrong advice. On a Mac, in a conversation, a remote `localhost` address
  can wrap over several lines, and its preview opens only once Farhelm knows which tunnels the session has. If you moved
  down the address meanwhile, the preview opened on top of the pointer, and Farhelm treated it as too large for the
  window. It now says to hover again.
- To cover that case, Farhelm calls a preview too large only if it ran past the window's edge or had no room above or
  below the point where the pointer first reached the link, not merely because it covers the pointer now. The plan had
  suggested checking only whether the preview was still open.
- In a terminal, a program can rewrite a link while your pointer rests on it. If only the text changes, a click still
  says to enlarge the window. In a rare case that is wrong: the old text had added a warning to the preview, and without
  it the preview would fit. Moving the pointer clears it. If the link now goes somewhere else, the click says to hover
  again.

## Open questions and possible follow-ups

- Farhelm keeps a link's preview closed after a refused click, or when the preview is too large, until you move the
  pointer. In two cases it does this by mistake, for a preview that fits and with no click refused. The preview doesn't
  come back by itself, and a click is refused until you move off the link and hover again. Nothing opens unseen.
  - In a conversation, you put a preview away with Escape, move along the same link to where the preview was, and an
    approval dialog then opens over the pointer. After the dialog goes, the preview stays closed. This is already in the
    review feedback queue, which notes the same gap in terminals, where it is harder to reach.
  - On a Mac, in a conversation, the late-opening preview described above. This is not recorded anywhere else.

  I left both because this plan was not to change which clicks are accepted. I recommend fixing them together, and
  adding the second to the queue entry for the first.
- File paths can still tell you to enlarge the window when that doesn't help: for example, when you put a file's preview
  away with Escape and click the path without moving the pointer. That is from reading the code; no test covers it. I
  left it because the plan was to keep the file messages as they are. It is not recorded anywhere else. The fix would be
  the same kind of wording change.
- On Linux with fractional display scaling, a preview in plain view at the window's edge can still be judged not to fit,
  by less than a pixel, and the click then says to enlarge the window. This was there before, is already in the review
  feedback queue, and is outside this plan, which changed only the choice of message.

## The PRs

- [#6071](https://github.com/scode/farhelm/pull/6071/changes): the new message in terminals and conversations, its
  tests, and the matching product and terminal spec text.

## Checks

Run now, and passed:

- `cargo nextest run -p farhelm-gui --lib`: 5108 passed, 4 skipped because they are marked to run only on request
  (recorder run `8c40c3a9-7fd6-4e36-a031-55cdcd44530b`). One explanatory code comment changed after this run.
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings` and `cargo fmt --all -- --check`.
- `scripts/check-test-sleeps.py`, `scripts/spec-for check`, `scripts/check-agents-md.py`,
  `releasing/check-changelog.py format`, `scripts/todo-picker.py check`, and `dprint check` on the edited Markdown.
- The new tests do catch the mistakes they are for. I broke the code on purpose in two ways, and the expected tests
  failed each time: 4 of 11 when a refused click forgot that size was the cause
  (`c19968de-3ee5-4e54-9119-311b12c62a30`), and 3 of 11 when Farhelm judged size too loosely, so that previews that fit
  counted as too large (`887a364e-8822-4c73-922e-f1c11351532f`).

Earlier runs while writing the tests failed three times. Each was a mistake in a new test, not in the app
(`f54f20ee-16eb-4356-af65-1246f3683c7e`, `409ac119-c429-41ef-8e02-3ee03bd4f780`,
`f863ec5a-758b-4bac-9ec2-c7e3c38a4f04`).

Reused: nothing.

Skipped:

- The screenshot comparison, because no reference picture shows the changed message and nothing else drawn changed.
- A run on a real Mac, because this ran on Linux and only the choice of message changed. The remote `localhost` cases
  were tested with the app told it is on a Mac.
- Server, installer and end-to-end tests, because only the desktop app changed.

## Review gate

- The code review (a fresh Opus reviewer at high effort) had three findings, all fixed: the late-opening preview above,
  the advice being lost when a program changed only a link's text, and tests that could not tell a repeated refusal from
  the first one. The fixes were tested but not sent through a second code review.
- The spec-compliance review: reviewed, then corrected locally. It found one sentence in a rule that was slightly
  broader than what the app does, and a matching code comment. Both are fixed, with no change in behavior.
- The user-facing text review: clean.
