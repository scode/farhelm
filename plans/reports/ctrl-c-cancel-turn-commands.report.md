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
