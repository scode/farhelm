# Keep the typing line in view

### What this was about

A long answer to an agent's question could wrap without gaining a newline. The line you were typing could disappear
below the form, especially when a copy spelling out hidden characters wrapped above the answer. Scrolling to the top of
a tall answer could still leave the cursor out of sight.

### Things you should know

As requested, editing scrolls the surrounding panel just far enough to show the typing line. The same behavior applies
in New session, Templates, Settings and Feedback. For a single-line field the whole field comes into view. Once a
growing box reaches its height limit it can still scroll internally. The main conversation prompt stays as it was.

You can scroll away to read earlier lines. Clicking, moving the cursor with the arrows, idle redraws and background
refreshes leave the panel alone until the next edit. An input method can add or remove the escaped copy even before you
commit text. Cancelling that composition now keeps the typing line visible too.

### Open questions and possible follow-ups

None.

### PRs

- [#6765](https://github.com/scode/farhelm/pull/6765/changes) keeps the typing line in view across scrolling forms.

### Checks run, reused and skipped

- Ran recorded `cargo nextest run --locked -p farhelm-gui --lib` selections on Linux with four slots and no retries. The
  first focus, components and questions run (533a4a75-88ca-47d4-9b39-4ff02a22227e) passed 321 of 323. Both new dialog
  tests tried to locate the field by an element ID unavailable to the test. After switching to the field's registered
  position, both and the composition cancellation test passed (ffc375b7-6c32-4074-abab-6696233e105b). All 324 selected
  tests passed twice (22085d64-fc7b-4f1b-8f36-06284e7cb529 and 5b3d53c2-f21b-40cb-99ed-82c7836fa437).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` passed after removing two unnecessary test
  allocations. Reused this and the last test run from ee7a2940 because only rustfmt's layout of one test expression
  changed afterwards.
- The full recorded `scripts/check-gui-goldens.py` comparison passed (71999794-13d9-43ae-957d-481ef091ff8b), checking
  for unintended visual changes across the shared controls.
- Cargo fmt, dprint, diff whitespace, the changelog format check, test delay check and spec structure check passed.
  These cover the changed Rust, Markdown, fragment and contract references. No new spec warnings.
- Skipped the full workspace and desktop end-to-end suites. The change is local to scrolling and the real-text GUI tests
  exercise the layout, focus and input events directly.

### Review gate

Opus High identified the cancellation case. The fix includes tests for cancellation and a paste whose hidden characters
the dialog spells out. The component documentation and changelog now explain the wider scope. The combined PR and
whole-plan spec review found no behavior violations. I corrected and verified the summaries locally to spell out which
edits count and which frame supplies the coordinates. No in-app wording changed, so the user-facing text review did not
apply.

### Landing

#### What else landed

Three plans landed together in this round, this one second. The others are `claude-settings-flag-clash` (a user's own
Claude settings in a custom command, #6761 and #6764); `bulk-delete-fixed-warnings` (the fixed warnings above a bulk
Delete or Stop, #6758 and #6762).

Since this plan was started, main had gained the rest of round 605 (#6721 to #6723, #6729 to #6733 and #6742), all of
round 606 (#6745 to #6750), the product council's opinions (#6755) and a change to its principles (#6760), and changes
to TODOs, plans, rules' texts and the planning tools (#6751, #6756, #6757 and #6759). Two plans of round 606 change the
same question form: one dims its buttons while they can't be used (#6748), the other allows line breaks in suggested
answers (#6745). Neither gets in the way. While an approval is waiting you can still type in the form, and the panel
follows. A suggested answer with line breaks isn't mistaken for something you typed. #6722 changed what Escape does in
the same text box code, and that still works too. The only conflict was in TODO.md, where each plan removes its own
entry.

#### The landing's review

One reviewer checked this plan against the written rules and read its code and tests for bugs. One more read all three
plans against each other and against what main gained. They found nothing wrong and nothing that needs a decision from
you. I changed nothing.

#### What changed in the report

- The test results in the report are from before the landing's rebase. The results below are from after it.
- The report leaves out one limit, described under "Leftovers".
- The commit it names is from before the rebase. The PR's commit has a new id.
- The PR is no longer a draft.

#### Leftovers

One limit, which the plan accepted: while you compose text with an input method, a line that wraps can push the typing
line below the edge until you commit the text. The input component Farhelm uses reports no change before that. If the
answer holds hidden characters, the panel follows at once. Nothing tracks this.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit a4fae664. Merging gives
the commits new ids. The slow runs are from 9a298550, which differs from it in two texts only: a comment in a test and a
note for the docs refresh. So I did not repeat them. While they ran, main also gained a change to how the script for the
CentOS install tests builds its binary (#6768). None of these plans touches that script or its description, so I ran
nothing again.

On the test worker (Linux on arm64), on 9a298550:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6344 passed, 19 are ignored by
  design (run 08e8de48-8c23-493e-9f8f-5a797db51742).
- The workspace's lints, `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings`; passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 steps in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 198e6f4c-ae89-43f8-bd19-e57e23b8101d). Every
  step of the second passed (run d31ee01c-3d74-4df3-99e3-9fdc1a318aef).

On two rented cloud machines (Linux on x86_64), on 9a298550:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7692 passed, 180 are
  ignored by design (run 14d933b2-dcdc-413a-9e3d-4ab2fa3a4b7a). One of those that passed checked nothing, because it
  needs zsh and the machine had none.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  1792a81b-015b-429b-9717-35eff33bcd85). None of them shows the bulk question or the new hint about Claude's settings.
  The unit tests check those.

On the development machine:

- On 9a298550: `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98
  passed (run 3c214b86-ab33-4899-95d4-8a4dc0c06331). `python3 -B scripts/check-gui-lints.py` and
  `python3 scripts/check-crate-layering.py` passed.
- On a4fae664, these passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's five commits),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter, and
  `dprint check` (Markdown formatting) on the changed files.

Reused: the check with a real Claude, from the planning of `claude-settings-flag-clash`, that it uses only the last
`--settings` in either order. Nothing here changes what Claude does.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
