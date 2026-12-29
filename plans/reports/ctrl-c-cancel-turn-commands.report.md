### What this was about

In an empty chat box, pressing Ctrl+C while a minimized blocking question was still visible could stop the agent's turn
and end running commands. This happened when the agent withdrew the question just before the keypress. The existing rule
already required Ctrl+C to leave that turn alone.

### Things you should know

Ctrl+C waits until the screen shows the question gone. A fresh press can then stop the turn. Ctrl+C still clears typed
text first. Escape can still stop a turn under a minimized question, and offline feedback respects that difference. The
change fits the requested limit at 93 lines including tests.

### Open questions and possible follow-ups

No decision needed. The existing “Work in a session” and keyboard shortcuts guides describe Ctrl+C as suppressed for any
waiting form. Only blocking questions have that effect. Optional questions still allow the shortcut. This distinction is
explicit in the product contract. The next docs refresh can align those pages because this code plan excludes guide
edits.

### PRs

- [#7270](https://github.com/scode/farhelm/pull/7270/changes) protects the running turn until a blocking question
  visibly disappears.

### Checks run, reused and skipped

Ran `cargo nextest run -p farhelm-gui --lib -E 'test(direct_agent::tests::questions::) | test(direct_agent::view::)'`
through the test recorder. The first run (`4e0416ac-7f79-45db-84f1-e0efa8e42fe3`) passed 109 of 110. The new test used a
helper without a native key mapping for C. After correcting how it reaches the handler, the focused retry passed
(`75064b51-eb1d-473d-b664-b697479593ed`) and all 110 passed (`d3d08de1-6f38-44f1-a97d-ba1f4ceace5f`).

Formatting, spec, agent instruction, test-delay and changelog checks passed with existing warnings. Strict Clippy
stopped on the existing size difference between protocol enum variants. A supplemental GUI check passed without
dependencies, allowing the existing large enum and cloned reference lints. These checks cover `f1d0f67a`. Only the
archived PR link changed afterward, checked separately for formatting. Broader tests were skipped because this change is
confined to chat stop controls.

### Review gate

Opus found that key dispatch could redraw the test window too soon. The test now exercises both sides of redraw before
presentation and verifies that a fresh press works afterward. The whole-plan spec review was clean at `1f1d878a`. No
in-app wording changed, so the text review was skipped.

### Landing

Ctrl+C no longer stops an agent's turn while a blocking question is still on screen, even if the agent has just
withdrawn it. Once the question has visibly gone, a fresh press can stop the turn.

This landed in the same round as launcher-yolo-visible-before-enter, stop-card-pinned-tab-summary,
held-click-consent-changes and resize-scrollback-surplus. None of them changes how the chat handles keys. Since the work
began, main had gained clarified documentation, safer uninstall advice, and a fix to the template editor. None of that
affects this plan.

An independent reviewer checked the whole change again, and another compared it with the other plans and everything main
had gained. Neither found anything to fix, and the code landed as delivered.

The reviewer noted one side effect. Escape is also ignored for the instant between a minimized blocking question
arriving or going and the screen showing it, and a click on Stop turn held across that change does nothing. Pressing
again works. This follows the existing rule that stop controls act on what is on screen, so I left it.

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

**Skipped.** I ran nothing on a Mac. This change is in the shared chat view and has no Mac-specific part.
