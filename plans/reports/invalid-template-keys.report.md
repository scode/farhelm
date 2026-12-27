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

### Landing

#### What else landed

Five plans landed together in this round, this one fourth. The others are `recover-waiting`, `ended-drafts`,
`mac-activation` and `preserve-final-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- Two rounds ago: `ssh-signin-service-wait` (#6933), `hooks-quiet-after-uninstall` (#6929),
  `startup-duplicate-and-version-recovery` (#6939), `mac-moved-app-and-retry-schedule` (#6932 and #6938),
  `mac-release-test-evidence` (#6934, #6935 and #6941), `recipe-delete-keeps-snapshots` (#6940),
  `chat-restart-missing-folder-test` (#6942), `mac-dictation-activation-modifiers` (#6944) and
  `delete-empty-tensorlake-without-key` (#6943).
- The round before this one: `uninstall-retained-keys` (#6949), `attachment-lifetime` (#6950) and
  `slow-host-remove-and-forget` (#6945).

`busy-template-keys` was already on main when this plan was started. None of the changes above touches these keys.
`mac-dictation-activation-modifiers` changed when the dictation key counts after you switch windows. The two work
together.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). One reviewer did it, and
read the code and tests for bugs. One more read the five plans of the round against each other and against what main
gained. Nothing needs a decision from you. The landing fixed these:

- On Linux, a dead key (an accent you type before the letter) in the shortcut bar could leave the terminal behind it
  waiting for the rest of a character. After the bar closed, the terminal then ignored Enter, Escape, the arrows and
  Ctrl+C until you typed a letter. The terminal no longer keeps that accent while the bar is open. A new test covers it.
- The same happened in New. If you opened the bar from one of New's text fields on Linux, the accent stayed in that
  field and could become part of the folder or the search text. The field now drops it. One of the three reviewers of
  the landing's fixes found this one, and a new test covers it too.
- An open review finding about accented template names, a design brief and two code comments still described the old
  behavior. They now describe the new one. The finding stays open, because text from an input method still can't be
  typed in the bar.

Three more reviewers then checked the landing's fixes across the round, and two more checked the corrections that
followed. The last corrections changed only comments and an open review finding, so the landing compared them with the
code itself.

#### What changed in the report

- "The terminal already drops composed text during entry" was only partly true. The terminal dropped the text but kept
  waiting, which is the first bug described above.
- The open question about an accent left behind in a text field is settled. The report says it happens on Linux with
  X11, but Farhelm on Linux runs only on Wayland, and it happened there. It is fixed for New. In a chat field the
  shortcut that opens the bar does nothing, so it can't happen there.
- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the landing's review:

- On Linux, the bare accent can still end up in one of New's text fields. It happens when you opened the bar from that
  field, typed a dead key, and then didn't finish the accent, for example with Backspace, Escape or a click. Linux
  itself then types the accent there. Both reviewers who checked the corrections to the landing's fixes found it. Before
  this plan the accent landed there too, but the dead key also closed the bar, so you were typing in the field again.
  Now the bar stays open, so the accent is easier to miss. The written rules accept it (R-52JBW), so the landing left
  it. It added the case to the open review finding on accented template names.
- On a Mac, an accent key adds the bare accent to the bar and then the plain letter. A template named `análisis` comes
  out as `an´alisis`, so you can't start it by typing its name. Two of the three reviewers of the landing's fixes noted
  it. It was so before this plan, so the landing left it and added it to the same open finding.

The landing leaves nothing else.

#### Checks

Checks run now, on the five plans of this round together. Most of them ran on more than one version, because the landing
made fixes in between. The first reviewers read commit 927186bb. The first fixes gave 0a4db1fb, the next gave 45017c4f,
and the last ones, which only change comments and an open review finding, gave the final version fe84d96e. The landing's
fixes change only the desktop app, documents and written rules. So the results from outside the app still count at
927186bb, and all app results at 45017c4f still count. Merging gives the commits new ids.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`, at 45017c4f; all 6931 passed, 19
  more are ignored by design (run ee9d37da-ce64-453a-9f25-1f4c1601f51c). They also passed at 927186bb (run
  73685681-26d1-4d3e-a289-7f90c17e960e) and 0a4db1fb (run 89c5e78e-8a88-4262-8800-82afa69516c3).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed at 45017c4f too.
- The first of the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke`, at 45017c4f. Of
  49 tests, 48 passed, and the one that pastes is always skipped on Linux (run 389d3472-0efa-4471-87b8-9206efd95cb7).
  Earlier runs gave the same result at 927186bb (run bd5570ca-9f32-465f-9095-aa30993dbf55) and 0a4db1fb (run
  33d1c3b6-a667-47f8-926b-8d0b0c628ce2).
- The second, `scripts/test-worker/test-worker.sh gui lifecycle`, at 45017c4f; every step passed (run
  d389fb25-b6c6-4305-83e3-0609f16e2dc6). It also passed at 927186bb (run b0e3270f-7389-4205-8a5a-69e407b920fb) and
  0a4db1fb (run 61b39a4d-0ddd-4895-988b-120feb9dcaaa).
- The tests the landing added or changed, on their own. They passed (runs efc80058-a405-487a-b294-232b923351f2,
  5cec1614-0f0a-4e50-90b1-2ce74ae15a45 and 82d61881-69e7-4b44-aef4-fc39ea17110e). Two were also tried with their fix
  taken out, and failed as they should: the one for the Control-click (run 652f7fce-987e-4e13-be8f-87be6189b167) and the
  one for the accent in New's text fields (run 07e6f807-b73e-48fe-a428-312fdbfd6ccb).

On two rented cloud machines (Linux on x86_64):

- Everything else in the workspace, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at 927186bb; all
  8160 passed, 182 more are ignored by design (run f6bb4fea-0c4d-4bc6-9981-926fc19857d2). One of the 8160 skipped
  itself, because the machine has no zsh.
- The reference pictures of the app, `scripts/boat/boat-tests.ts goldens`; all match, so none had to change. They ran at
  927186bb (run 31ca3af4-2bc9-45d4-b5a1-40d5341fa711) and one line of a test before 0a4db1fb (run
  5480d911-f088-4f39-a7ea-0c85480c2084). The later fixes draw nothing differently.

On the development machine these passed at fe84d96e: `python3 -B scripts/spec-for check` at each of the round's five
commits (0 errors and 385 warnings at the last), `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 -B scripts/test-gui-agent.py`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
`python3 scripts/check-gui-lints.py`, `python3 scripts/check-crate-layering.py`, and `dprint check` (Markdown
formatting) on the changed files, except the triage archive, which main already had unformatted.

Earlier runs that failed, and why:

- A run of the changed tests after the first fixes didn't compile, because a new test used a private name (run
  5017d05f-e1d0-481e-993f-634f878de4a3). The landing corrected the test.
- The first run of the app's unit tests at 45017c4f failed only the new test for New's text fields (run
  d3747a51-4a40-4493-af5a-1a4612e24a82). The worker had reused the build with the fix taken out. After a rebuild all
  passed.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent and a real host reboot. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
