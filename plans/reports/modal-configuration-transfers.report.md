### What this was about

You could leave Export & import while a file was being saved. A failure could land out of sight, and closing Settings
had to account for both the transfer and any unsaved edits. You asked to keep the whole operation modal and remove the
machinery that managed that overlap.

Settings now stays on Export & import from the button press through file selection, the work itself and the result. A
close during that time does nothing and won't run later. Success returns you to the page with the result. A failure
stays on screen until OK and remains under its button afterward. Cancelling the file picker leaves the previous result
alone.

### Things you should know

If Settings is saving or doing other work that would delay closing, either button explains why you need to wait. Export
leaves unsaved drafts alone. Import still checks the file, lists what replacement would lose and starts with Cancel
selected. Even Escape during inspection prevents a late question. A refusal before replacement keeps the question open
for a fresh choice. If the helm may already have replaced the configuration, Settings reloads it and warns you to check
the result before trying again. There's no retry in that warning.

I removed the red export mark, tooltip, tracking of whether the error was visible, returns from other pages and the
logic that made Close, Save or Discard wait for a transfer. I removed tests that required using Settings behind a file
picker. Independent writes can still start during a close question, and a reload can reveal a failed checkout save after
its draft became clean. Those cases still have tests, including what Discard does to other editors.

Clicks can reach the previous frame before the dialog appears, so the page and Close buttons block them immediately.
Approval cards stay usable. If a dialog opened from an approval card covers the transfer when you choose a file, Farhelm
imports nothing and posts a notice. A native file picker can also outlive a connection reset. Choosing a path in that
old picker starts no import or export, leaves any newly opened Settings alone and posts a notice.

### Open questions and possible follow-ups

None.

### The PRs

- [#7147](https://github.com/scode/farhelm/pull/7147/changes) keeps Settings on Export & import until the transfer ends.

### Checks run, reused and skipped

The Linux GUI runs used locked nextest with four slots and no retries. The baseline passed 726 tests. The recorded
command was
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Settings transfers, Settings edits, dialogs and focus' --concurrency '4 nextest slots, 0 retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(settings::|layers_tests::|prompt_tests::|focus::)/)'`.
Four new tests initially assumed buttons and navigation rows were visible. The first failure was recorded as
`e07ce24e-bf22-4708-84ce-9ea8679be3ee`, and the four-test rerun still failed on a missing navigation row and clipped
button (`8bba81de-4892-414d-a589-aecadf585308`). After two fixture corrections all four passed, then all 707 selected
Settings, layer, prompt and focus tests passed. After review, five focused tests passed and the full selection passed
again on `9ed9a92c`, the tree at `443ccd19` (run `a73fa389-439a-4424-add8-188e7e9cd7cb`).

After the wording review all 707 passed again on `8fa6bd7b`, the final tree at `2cb7b194` (run
`003786ae-144d-4647-8834-5053d8db3442`). I reused the 828 pictures rendered on `0bdd60ab` because the later summary,
screen reader label and refusal wording do not change any pictured state. We checked the two import questions, failure
dialog and notice in both themes. Two interrupted worker launches produced no results and were rerun separately.
Formatting, whitespace, instruction, spec, TODO, changelog and test-delay checks passed. The spec checker reported 369
warnings. None called for a change here. No unrelated suites or live file transfers were needed. The GUI tests control
picker and helm replies to exercise delays and resets.

### Review gate

Independent review found redundant input checks, leftover result measurements, stale notice and test wording, and a
missing failure screenshot. The reviewer verified all four corrections. Whole-plan spec review found one missing
sentence in the summary. I corrected it locally to match the reviewed rule, code and passing test. The wording review
led to two local corrections. The error region now names import or export for screen readers, and the refusal explains
that another Settings action is running. Neither correction changed behavior.
