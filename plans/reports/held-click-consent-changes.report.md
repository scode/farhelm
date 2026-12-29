### What this was about

You could press Restart while an agent was idle and release after it started work. That one click could stop the new
work even though you never pressed Stop and restart. In triage you chose to ignore a held click when the action or its
target changes in all four reported cases.

### Things you should know

Release now does nothing in that example. Read the new action and click again to proceed. If you press a refused Restart
or Replace to find out why it is unavailable, freeing the session during the click no longer launches it. Typing a model
name and clicking Restart still works in one click. Enter and Space still work on the current action.

With Skip session confirmations on, holding Stop in the header or row menu can no longer close a first terminal tab that
appeared during the click. The same protection covers recovery cards and other single-session actions. Clicking Delete
while a Replace question is open still switches to Delete. Pressing Escape while holding the question's own button
leaves the question closed after release.

In Settings, if someone recreates a custom agent under the same ID while you hold Save, Save again or Discard, your
edits stay in the form. A fresh save can write them to the new agent.

In Replace with…, a new option to restart, a different failed run, a session starting work or its first open tab
requires a fresh click. This matters because replacing the session deletes the original and closes its tabs.

### Open questions and possible follow-ups

A second tab can still open while you hold Replace and both tabs can close on release. The plan kept permission to close
all open tabs once the warning already covered tab loss. Requiring another click for every count change would widen that
decision. Answers to inline questions already require a fresh click when the warning text changes.

### PRs

- [#7260](https://github.com/scode/farhelm/pull/7260/changes) protects Restart when an agent starts work.
- [#7261](https://github.com/scode/farhelm/pull/7261/changes) guards single-session buttons and menu actions.
- [#7262](https://github.com/scode/farhelm/pull/7262/changes) preserves edits when a custom agent is recreated.
- [#7263](https://github.com/scode/farhelm/pull/7263/changes) guards Replace when the original session changes.

### Checks run, reused and skipped

On Linux the recorder ran
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(launcher::restart_with_tests) | test(launcher::typed_model_tests) | test(session_pane::header_tests) | test(session_pane::card_tests) | test(session_list::menu_tests) | test(session_list::availability) | test(session_pane::unavailable) | test(session_list::environment_tests) | test(settings::tests) | test(launcher::replace_with_tests) | test(typed_model_tests) | test(launcher::view_tests)'`
with four slots and no retries. All 900 passed without runtime skips at 2922c5138ca9, identical to b8025f66f027
(49ca0817-7232-4d7d-b8c5-8a752c1b6b5c). The final run below supersedes this one. An earlier test expected the wrong
refusal (a5057f34-8588-4668-b186-d8066b09cd4b). The corrected test passed and a new test reproduced a missed Delete
click (aace891d-65bf-4853-9ae3-408edce89896). After the correction six focused tests passed
(f42465f2-3d14-40f4-b0e0-e644bb91cd39), then 414 passed (9e98b5ef-e5f5-4710-b6aa-e4ace3777d23). One snapshot failed
before testing and a test helper failed to compile (9b80bd06-9c64-44d9-bba3-21f2f28f860b). A focused test then
reproduced a restart after a refusal cleared (a63dff9e-9015-4c8b-8f0a-9be261558fed). After the fix I reran the selection
above with `| test(launcher::wake_tests)` to cover hosts changing state. All 949 passed without runtime skips at
2ceb4d398027, the same tree as 418875f57285 (1d782503-1f2f-472e-a8c7-108adcb57fe4).

GUI Clippy passed with warnings. Stricter runs treating warnings as errors failed on existing large enum variants and
unnecessary test clones outside these changes. I left them alone because they concern unrelated code. Diff, Rust
formatting, changed Markdown, changelog, instruction links, test delays and spec structure passed. I reran all these
checks on 418875f57285. I checked the appended archive entries separately to leave older formatting untouched. Two
unrelated plan warnings remain. The 366 spec warnings concern existing declarations such as missing dependency or
product part mappings outside the changed paths. Fixing those would require auditing unrelated modules. Skipped GUI
image comparisons and the workspace suite because these changes affect desktop input handling without changing the
layout or backend.

### Review gate

Independent Opus reviews covered each PR. Review caught the missed Delete click. Limiting the change to the open
question's own button fixed it without swallowing the click on Delete. The combined spec review found the restart after
a refusal cleared. A fresh delta review verified the correction at 418875f57285. Skipped wording review because no
in-app text changed.

### Landing

If what a button would do changes while you hold the mouse down on it, letting go now does nothing, and you have to
click again. This covers the buttons and menus for a single session, Restart with…, Replace with… and the custom agent
form in Settings.

One case still goes through, as the report explains. If Replace with… already warned that open tabs will close, another
tab opening while you hold the button doesn't stop the click, and that tab closes too.

This landed in the same round as launcher-yolo-visible-before-enter, stop-card-pinned-tab-summary,
resize-scrollback-surplus and ctrl-c-cancel-turn-commands. One of them, launcher-yolo-visible-before-enter, also makes
Launch wait, until a newly selected tab or a higher permission mode has appeared on screen. A click now has to pass both
checks, and neither weakens the other. Since the work began, main had gained clarified documentation, safer uninstall
advice, and a fix to the template editor. None of that affects this plan.

Two independent reviewers checked the whole change again because it is about confirming actions that stop or delete
work. A third compared it with the other plans and everything main had gained. None of them found anything to fix, and
the code landed as delivered.

The reviewers noted two limits:

- The session header and menus check everything about the session, not only the button you hold. If another launch
  finishes while you hold Delete, Farhelm ignores that click although Delete itself didn't change. I left this alone
  because it costs one extra click, and avoiding it would need a separate check for every button.
- Buttons that act on several marked sessions at once, and some buttons on the Hosts, Trash and settings transfer pages,
  still use the older check. If what they would do changes while you hold the mouse down, and the new state is on screen
  before you let go, the click goes through with the new state. For example, holding Remove on an SSH host while a
  "don't ask again" choice from an earlier removal is being saved can remove that host without asking. I left these
  alone because the plan covered only the four reported cases and single sessions. The Hosts cases are already in the
  review feedback queue. The marked-session buttons are not, so they would be a new follow-up if you want the same
  protection there.

**Run at landing.** I ran the tests and the lint on all five plans together, on Linux cloud machines because the test
worker couldn't be reached. After that I only corrected two code comments and removed a fixed item from the review
feedback queue, all in resize-scrollback-surplus, so the results still apply. The source checks ran on the final
version.

- All 7,734 unit tests of the desktop app passed (`24523221-254c-4429-92d2-688c354a6645`). Another 28 aren't part of a
  normal run and were left out.
- The full screenshot comparison matched (`09c7e56d-1618-4810-bea9-cf12e6e3e29f`).
- All 3,093 supervisor unit tests passed, with 12 left out of a normal run (`fcb6f243-c7ab-40ec-b47f-3196eb5b8869`).
- The terminal tests passed: 138 for Farhelm's terminal code, with 22 left out of a normal run
  (`253ab7ee-0483-4188-9bf0-a84306c29d24`), 168 for the bundled terminal library
  (`d4374c2a-3bc7-4681-ae84-00c193c7f88b`), and 3 that test that library together with its bundled parser
  (`48f8c757-2e11-459f-a804-e20f993e6865`).
- The 98 checks of the script that drives the app for testing passed (`0561e986-6c38-4017-a4ba-73dc3f7858b1`).
- The lint passed for the desktop app and the terminal code, and I allowed three kinds of warning that main already had,
  because fixing them means changing code these plans don't touch.
- The specification, changelog, instruction, test delay, formatting and whitespace checks passed. The Markdown formatter
  complains only about older entries in the archive of triage outcomes, which must stay as they are.

```sh
cargo nextest run --locked -p farhelm-gui --lib
python3 scripts/check-gui-goldens.py
cargo nextest run --locked -p farhelm-supervisor --lib
<terminal emulator, bundled terminal library and paired terminal tests>
python3 -B scripts/test-gui-agent.py
cargo clippy --locked -p farhelm-gui -p farhelm-terminal-emulator --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing. The executor's tests ran again as part of the desktop app's unit tests.

**Skipped.** I ran nothing on a Mac. This change is in shared mouse handling and has no Mac-specific part.
