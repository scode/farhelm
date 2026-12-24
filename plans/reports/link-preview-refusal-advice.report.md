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

### Landing

#### What else landed

This plan landed in the same round as the one that says why a permission request can't be answered yet (#6073) and the
one that stops a Guarded `/clear` when output is lost (#6072). This plan and the first change different parts of the
same conversation view. Neither affects the other. The only conflict was in `TODO.md`, where each plan removed its own
finished entry.

After the version this plan was built on, main gained the Antigravity question forms (#6059, #6060, #6061, #6065), the
fix for permission requests that could show an outdated command (#6068), the new wording for agent names (#6069) and the
refusals of work overtaken by a configuration import (#6070). None of them touches link previews, and a form's text has
no links.

#### The landing's review

One reviewer checked the rebased plan against the specs, read its code and tests for bugs, and looked for clashes with
what else had landed. It found nothing to fix. It confirmed by reading the code that every click refused before is still
refused. It ran no tests. The landing changed no code and no wording.

It did find four more narrow cases where the advice isn't quite right. Every click in them is still refused. Two are new
with this plan:

- If you click a link before its preview was first drawn, and the preview is too big for the window, the message says to
  hover again, also on a repeat click. Once you do hover again, a click says to enlarge the window. The plan accepts
  this.
- In a terminal, a program can swap a link that is too big to preview for a short one and back while your pointer stays
  still. If you clicked the short one meanwhile, the next click on the big one says to hover again, once.

In both, following the advice leads to the right message, so I left them.

The other two were there before this plan, and still say to enlarge the window when hovering again would be enough. I
left them because they are narrow and the message also says to hover again:

- You enlarge the window from the keyboard while the pointer rests on a link whose preview was too big, and click again.
- In a conversation on a Mac, you put away the preview of a remote `localhost` address with Escape, move along the
  address to where the preview was, and an approval dialog opens there and goes. This happens only if the preview had no
  room above or below the link, and it needs the first of the executor's open points below.

#### Leftovers

The executor's three open points still stand: a preview that stays closed by mistake until you move off the link, file
paths that can still say to enlarge the window when that doesn't help, and, on Linux with fractional display scaling,
previews in plain view at the window's edge that are still judged not to fit. The executor left the first because fixing
it would change when a click is accepted, and the other two because they are outside this plan. None needs a decision
before you approve.

#### Checks

Checks run now, on Linux, on commit 52cd1431, which holds all three of this round's plans, rebased. The code that landed
is the same, though its commits on main have other ids.

- The supervisor's whole library suite, `cargo nextest run -p farhelm-supervisor --lib`; 2269 passed, and the 12 others
  are ignored by design (run 8c015574-b1a7-408e-b534-59fa6f502321).
- The end-to-end tests of Farhelm's own sessions,
  `cargo nextest run -p farhelm --test e2e -E 'test(/^(direct_agents|direct_viewer)::/)'`; 34 reported as passed (run
  7a62a117-d05f-4140-a9a4-4e473b9cc541). One of them, about zsh as the login shell, did nothing, because this machine
  has no zsh.
- The desktop app's whole library suite, `cargo nextest run -p farhelm-gui --lib`; 5170 passed, and the 4 others are
  ignored by design (run 64153694-cf42-4a3c-a501-1abd8f2cb95d).
- The reference pictures, `python3 scripts/check-gui-goldens.py`; all matched (run
  707ca675-62c7-4547-b25d-d2142afeeda2).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- These passed too: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py` and `dprint check` (Markdown formatting)
  on the documents that the plans change.

Reused: the executors' runs with the code broken on purpose, and the reviews of the on-screen wording for the permission
request and link preview plans. The `/clear` plan changes no wording in the app, so it had none. The rebase left the
code and the words of all three plans unchanged. The `/clear` plan's broken-code runs were made without #6068.

Skipped:

- The helm's tests. No plan in this round changes the helm or the messages it exchanges.
- The real Antigravity. A real turn costs vendor usage, and it can't be made to lose output on demand.
- A Mac. The remote `localhost` links that only a Mac previews were tested with the app told it is on one.
- On-demand CI. Landing does not require it.
