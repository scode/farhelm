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
