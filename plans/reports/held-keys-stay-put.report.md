### What this was about

Four review findings described the same kind of accident: a key held a little too long, or tapped twice, did something
the user hadn't aimed at.

- Enter pressed on a session in the sidebar and held went on into that session's agent. It could submit a half-written
  draft or accept a prompt.
- A key held on a button that then disappeared did the same once focus went back to the session.
- Enter, Escape or a second press of the prefix ends a quick-launch key sequence (the prefix is the shortcut that starts
  one). Held, that key went on into the agent or into the New session window, where a held Escape discarded what the
  user had typed.
- With a permission request waiting in a chat view (a directly integrated agent's session), sending a message and
  tapping Enter a second time approved the request, because the message box was empty by then.

You decided on 2026-12-24 to ignore stray input everywhere: a held key counts only where it was first pressed, a new
press still counts at once, and answers pause briefly whenever the message box empties.

All four are fixed, except with some Linux input methods (see the follow-ups). Farhelm now remembers where each key went
down and ignores its repeats once focus is somewhere else. Keys that move focus, such as Tab and the arrows, are the
exception described below. Farhelm already refused answers to a permission request for the first 400 ms after it
appeared or changed. It now does the same each time the message box empties: no answer counts, by key or by click, and
the request is dimmed. The user can keep typing.

### Things you should know

- **Keys that move through the window keep moving.** Tab, the arrows, Page Up, Page Down, Home and End still repeat
  while held after they have moved focus, because that is what they are pressed for. They stop when focus reaches a
  terminal or a text field in a chat view. A held tab-switching shortcut still walks from tab to tab.
- **A new press still goes wherever focus is.** If a button disappears and the user presses the key again, that press
  reaches the session. This follows your decision that a new press counts at once.
- **The same change also fixes three other queued findings about held keys, and parts of two more.** The queue's rules
  ask a change that fixes a queued item to remove or shorten it, so I did, with a test for each behavior.
  - Fixed and removed: a key held while a terminal reconnected typed into the new one; Enter held on Edit in a host's
    settings submitted the field it had just opened; Enter held at the end of a quick-launch sequence accepted the
    generated session name and closed the naming dialog.
  - Fixed in part, and shortened to what is left: Enter held on Save as template no longer tries to save before a name
    is typed, but Enter held in the name field still sends a refused save again on every repeat. A prefix held to cancel
    a quick-launch sequence no longer starts a new one, but on a Mac a held Cmd+X in a New session field still cuts the
    text and then starts a sequence. In both leftovers focus stays where it was, so this change can't catch them.
- **One queued bookkeeping item is gone too.** The rule for where focus goes when a delete question in Checkout trash is
  cancelled depends on code this change touches, and the specs didn't say so. They do now (R-SD38R). No behavior
  changed.
- **A held up or down arrow does nothing while a request's answers are paused.** Without that, a held arrow would have
  brought back an old message during the pause. A new press of the up arrow during the pause does bring one back, as it
  does with no request waiting.
- **Three rule additions go beyond the plan's text.** The first records the Linux input-method limit described under the
  next heading, which was there before (R-TJPYT). The second says a click is refused from the moment the message box
  empties, even if the screen hasn't updated yet. The third says a held arrow is ignored during the pause (both
  R-K1HWE). None needed your approval: the first only writes down an existing limit, and the others only make the pause
  you decided on stricter. The other rule changes are the ones the plan listed.

### Open questions and possible follow-ups

Nothing here needs a decision before landing.

- **Held letters through some input methods on Linux can still slip through.** When an input method on Wayland types
  plain letters itself, the system doesn't tell Farhelm that the key is held, so each repeat looks like a new press and
  can still type after focus has moved. Farhelm has no way to tell the two apart. Left as a known gap in the rules.
- **Starting a quick-launch sequence can misfire on Linux.** Hold the prefix that starts a sequence and let go of Shift
  first, and the repeats turn into a different shortcut, which cancels the sequence and reaches the terminal. This was
  so before the plan, and the plan covers only the keys that end a sequence, so I left it alone. I found it by reading
  the code. It is not in the review queue, so it needs a follow-up if you want it fixed.
- **Two related findings stay in the queue unchanged:** a held Escape that closes a list in New session and then the
  whole window, losing the draft, and a held Escape that cancels a drag and then clears the marked sessions. In both,
  focus stays where it was, so this change doesn't see them. They need their own fix.

### The PRs

- [#6126](https://github.com/scode/farhelm/pull/6126/changes): ignores a held key's repeats once focus has moved, plus
  the tests for session rows, reconnects, host settings and Save as template.
- [#6127](https://github.com/scode/farhelm/pull/6127/changes): proves the same for controls that disappear, whether
  pressed or taken away by an update, and narrows the rule to match: only a new press made after the control is gone can
  still reach the session. It has no product code, because the first PR already covered every case.
- [#6128](https://github.com/scode/farhelm/pull/6128/changes): ignores the held key that ends a quick-launch sequence,
  also when Cmd or Ctrl is let go first.
- [#6129](https://github.com/scode/farhelm/pull/6129/changes): starts a permission request's pause again whenever the
  message box empties.

### Checks

Run now, on a Linux sandbox:

- The whole desktop app test suite with all four PRs in place: 5275 passed, 4 skipped. The skipped ones are the picture
  comparisons and an icon writer, which run only on request (`cargo nextest run -p farhelm-gui`, run
  fd0adf42-913d-4df8-bbb6-bd45f2403b20).
- After that run I edited only comments and a few tests, no product code. The affected test modules passed again: 337
  passed (`cargo nextest run -p farhelm-gui -E <those modules>`, run 37c6f2bd-3976-4ed4-a8cb-e2e21fa674cb).
- The lint check of the desktop app with warnings as errors, on the final code: clean
  (`cargo clippy -p farhelm-gui --all-targets -- -D warnings`).
- The stack compiles at each of the three lower PRs, tests included (`cargo check -p farhelm-gui --tests`).
- The source checks for formatting, changelog fragments, test delays, instruction files and the spec tree: clean
  (`cargo fmt`, `releasing/check-changelog.py format`, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`,
  `scripts/spec-for check`).

Three earlier test runs failed: one on a compile error, two on assertions (runs 5750add3-8ca2-49d3-9084-9411cc8f1e2b,
4e1fdcf7-0a07-4358-ae5f-92b6bc4fdb05 and b568e8a4-d6f9-4221-9711-0b52b0c57253). The causes were mistakes in the new
tests, and one older test that answered a request during the new pause and now waits for it to end. None was a bug in
the product change.

Skipped:

- The other packages' tests: only the desktop app's code changed.
- Picture comparisons: nothing new is drawn. The dimmed request is the look the pause already had.
- A Mac run: none was available to this run. The Mac case, a prefix whose Cmd is let go first, is only simulated, by a
  test that plays the key events on Linux. It has not been tried on a real Mac.

### Reviews

- Code review: one fresh reviewer per PR, and one more for the tests added after those. They found no bug in the product
  code of the first two PRs. The third PR's review led to recognizing a held key by its physical key, so that letting go
  of Cmd or Ctrl first doesn't make it look like a new one, and the fourth's to ignoring held arrows during the pause.
  The other findings were about tests and comments. All were addressed.
- Spec-compliance review: each PR, then the whole stack, then the fixes to the stack. The whole-stack pass asked for two
  fixes, the missing dependency record and one queue item to shorten. Both are in, and the last pass was clean. Nothing
  needed your approval beyond what you had decided.
- User-facing text review: skipped, because no wording in the app changed.

### Landing

#### What else landed

This plan landed together with `questions-need-a-fresh-click` (#6120 to #6125), which makes clicks and keys answer a
question only when they were aimed at it. This plan went first. Until just before the landing, main had gained only
planning files since it was built. Then the triage of the rest of the review queue landed, along with a change to the
debug information in test builds. Neither touches the app's code, and the code of both plans came through unchanged.
That triage recorded a decision to fix two findings that this plan already fixes: a key held while the connection drops
and returns, and a rule missing from a list. I marked both as done in #6126, so that nobody plans them again.

The two plans change the same piece of code, the record of where a key or mouse button was last pressed. Neither was
built with the other. I combined the two versions, and a separate reviewer walked through mixed sequences of keys and
clicks in the combined code. They found no case where one plan breaks the other. All the reviewers worked by reading the
code. The two bugs below were found that way too, and only tests that imitate the Mac's events have shown them.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan and read its code and tests for bugs. They found
nothing in the rules that needs you, and two small bugs. I fixed both:

- **Backspace could stop deleting too early on a Mac, with an input method (such as Japanese or Chinese).** This one was
  new with the plan. After opening a session from the sidebar with Enter, a user types with the input method and holds
  Backspace. The input method takes the first presses, so Farhelm still went by the Enter in the sidebar and ignored the
  rest of the hold. Now a key that the input method takes also counts as pressed where it was typed (#6126).
- **A click begun before a message could still answer a permission request after the pause.** On a Mac, press the mouse
  on Allow, send a message with Enter, wait until the pause is over and let go: the request was approved. That was so
  before the plan too. I fixed it because you decided that a press counts only for what it began on. Such a click now
  does nothing, and the next one counts (#6129).

A third reviewer checked both fixes and found a gap in the first. After Enter had answered a question, a second Enter
held to finish a word in the input method could still lose its repeats. I fixed that the way the reviewer proposed and
didn't have that last change reviewed again. The three fixes have a test each, and all three tests fail when the fixes
are taken out.

The third reviewer also described two rarer cases on a Mac with an input method. I left both alone; they are under
"Leftovers".

#### What changed in the report

- The report's test results are from before the landing's fixes and without the other plan. The results below replace
  them.
- The report says that the change can only judge what the system marks as a held key, and names Linux input methods.
  That still holds, but it is no longer the only known gap: the two rare Mac cases under "Leftovers" come on top. The
  Backspace problem on a Mac was a different one, and is fixed.
- The report counts three additions to the written rules beyond the plan's text. The landing's fixes added two more: a
  key that an input method takes ends the guard against held keys (R-TJPYT), and the pause drops a click begun before it
  (R-K1HWE). Neither needs your approval, because both follow from what you decided on 2026-12-24.
- The report says that two findings about a held Escape stay in the queue. You have decided about them since (see
  "Leftovers").

#### Leftovers

The landing leaves two things behind, which the review found:

- **A slow double-click can still answer a permission request that appears under the pointer.** If a request appears
  just after the first click and the second click comes more than 0.4 seconds after that, the second click counts. That
  was so before. The other plan's double-click check covers Farhelm's own questions, not agents' permission requests.
  Extending it is a product decision, so I left it alone.
- **On a Mac with an input method, a held key could still act where focus went, in two rare cases.** One is when the
  place focus moves to still has unfinished text in the input method; the first fix above opens that case. The other,
  which that fix didn't cause, is when a terminal tab closes while the user holds a key in it, after clicking into it
  and typing only with the input method. The reviewer found both by reading the code. Nobody has seen either happen, and
  it isn't clear that the first one can. I left them because they are rare and there was no Mac to check them on.

The executor's leftovers still stand:

- On Linux with Wayland, letters held with some input methods can still type after focus moves. The system doesn't tell
  Farhelm that the key is held, so there is nothing to fix here.
- On Linux, holding the prefix that starts a quick-launch sequence and letting go of Shift first can cancel the sequence
  and reach the terminal. It was so before, and the plan covers only the keys that end a sequence. It isn't in the
  review queue, so it needs a follow-up if you want it fixed.
- Four findings about held keys remain, because focus doesn't move in them and this change can't see them. All four now
  have your decision to fix them, and wait to be planned. A held Escape in New session can close a list and then the
  window. A held Escape can cancel a drag and then clear the marked sessions. Enter held in the name field of Save as
  template sends a refused save again and again. On a Mac, Cmd+X held in a New session field can cut the text and then
  start a sequence.
- Nobody has tried this on a real Mac, because none was available.

#### Checks

Checks run now, on the two plans of this round together. They ran on commit f2c4deaa, except where a line names another
one. Commit 1e6bfa2a has both plans but not yet the landing's fixes and their three tests. Commit f62c3c49 is what
landed: f2c4deaa moved onto main as it was just before the landing, with three triage records closed. The results on
f2c4deaa still count for it, because the app's code is the same in both. Main's only change to the build in between
shortens the debug information in debug and test builds.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 5287 passed, and the 4 others
  are ignored by design (run 704a7e93-859f-4cc1-a798-c61961f0f119). Each plan's report gives a smaller total, because
  the executor ran them without the other plan's tests and without the landing's three.
- The landing's three new tests with the fixes taken out; all three failed, as they should (run
  0b0b62d1-b40c-4820-ab7f-0e6e27dd6718).
- The tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
  dc7da0ef-e64f-4f8b-910e-da4afa3e9fd7).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- The real app, driven from outside, on commit 1e6bfa2a. In the smoke run 48 of 49 steps passed, and the paste step was
  skipped, as it always is on Linux (run 560e12a5-e87b-4648-925c-6689e539ca56). In the lifecycle run, which quits and
  reopens the app, every step passed (run becaad20-4e33-4b59-acc2-a637d4f003be). I didn't repeat them after the fixes,
  because they don't use an input method or answer a permission request.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit 1e6bfa2a; all matched (run
  0ffcc88d-e413-4da8-87b4-b94b305af56e). They still count, because the fixes draw nothing new.
- These passed on commit f2c4deaa: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, and `dprint check` (Markdown formatting) on
  the documents that the fixes changed.
- These passed on commit f62c3c49: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/todo-picker.py check`.
- `dprint check` passed on commit 1e6bfa2a on the plans' other documents, except the archive of triage decisions, which
  fails on main too.

Skipped:

- The tests of the helm, the supervisor and the `farhelm` command, and the end-to-end tests that go with them. The plans
  change only the desktop app.
- The review of user-facing text. The landing changed no wording in the app.
- Anything on a Mac, because none was available. Tests stand in for the Mac's input method and its clicks.
- On-demand CI. Landing does not require it.
