### What this was about

A keypad digit, arrow or Shift+Backspace could dismiss the template shortcut bar and send the rest of a name and Enter
to the open terminal. That Enter could approve a request. The decision was to keep unexpected keys and the typing that
follows inside the bar through Enter or Escape.

### Things you should know

Farhelm ignores keypad digits and unsupported edits. Use the main number row for shortcuts. The bar also stays open for
characters typed with Option on a Mac, but it ignores those characters. Enter still runs the sequence you see. Escape or
a second prefix cancels it.

A deliberate shortcut such as Ctrl+C or the configured dictation key still cancels entry and goes to its usual target. I
kept Cmd+V and Ctrl+Shift+V in that group. With the terminal focused, those shortcuts still paste there, and the next
Enter can submit the paste.

### Open questions and possible follow-ups

On Linux with X11, pressing a dead key such as a circumflex can mark text in a focused launcher or chat field before the
shortcut bar sees the key. The mark may linger. I left this unverified because text composition in those fields bypasses
the keyboard handling covered here. The terminal already drops composed text during entry.

### PRs

- [#6954](https://github.com/scode/farhelm/pull/6954/changes) keeps unexpected keys in template entry.

### Checks run, reused and skipped

- On Linux,
  `cargo nextest run --locked -p farhelm-gui -E 'test(/templates::|actions_tests::|layers_tests::|sequence|quick_launch/)'`
  passed 666 tests on 27d50329 (2ff01530-b5f0-415d-8fb9-f49ef5641b47). A prior snapshot failed before testing because
  the feedback file moved during copying. Both test runs used four slots and no retries.
- After review,
  `cargo nextest run --locked -p farhelm-gui -E 'test(/templates::|actions_tests::|layers_tests::|sequence|quick_launch|voice|dictation/)'`
  passed all 847 selected tests (e67fad5b-629c-4c32-b160-f36b0702d16e). A focused terminal with a simulated live stream
  received no input from the keypad, unsupported edits, subsequent typing or either terminating key.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, formatting, changelog, instruction, test delay
  and spec checks passed with existing spec warnings. I reused the checks from 583ba73f after adding only the PR link to
  the archive and checked whitespace again. No rendering changed, so I skipped screenshots.

### Review gate

Opus High caught Mac Option typing, custom dictation shortcuts and physical shortcuts with unusual layout names. I
corrected those locally and linked the keypad test from the number shortcut rule. No in-app wording changed, so I
skipped text review. Spec review deferred to landing (#6855).
