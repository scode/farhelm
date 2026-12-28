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

### Landing

Settings now stays on Export & import from the moment you press a button until you have seen the result.

This landed together with nine other plans. Since this work was built, main had gained the five plans of the previous
round (#7122, #7125, #7128, #7129, #7130 and #7131), the five plans of the round before that (#7114, #7119, #7120, #7123
and #7127) and planning text. #7131 changes where the keyboard goes after a dialog opened from an approval card closes,
and my fix below follows it. An independent reviewer compared the ten plans with each other and with what main had when
this round started. Its one finding was that the warning about unfinished messages could disappear (fixed in #7147). I
checked my own later fixes against the other plans myself. The conflicts were in the TODO list, where I removed only
this plan's entry, and in the list of reference screenshots, where #7146 had changed neighbouring entries. I kept both
sides. No screenshot was changed by both. My own fixes to #7147 and #7157 also met in one list of tests, and I kept both
entries.

I fixed one problem. If you tried to quit during an export or import, Farhelm asked whether to discard your unfinished
messages. When the transfer then ended by itself, that question vanished without an answer. Nothing was lost and Farhelm
stayed open, but you had to quit again. This couldn't happen with an export before, because it had no progress dialog.
The question now stays until you answer it. When you cancel, the keyboard goes back to where it would have gone when the
progress dialog closed. The same fix covers the question when it opens over any other dialog or menu. #7157 relies on
it.

I added this to the rule about which dialogs close together, as an exception for this one question, and added two tests.

The executor had already had the whole change reviewed against the rules. Two independent reviewers together read all of
it again here against every rule that applies. One of them found the vanishing question. The reviewer who compared the
plans found it too. Two fresh reviewers then checked my fix. They found that the rule should cover menus too, and that
after you cancelled, the keyboard could land on a nearby button, possibly Delete. I fixed both. Two more fresh reviewers
checked the result and found nothing to fix.

This landing leaves no follow-ups.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the terminal grid, the helm, the
supervisor, the protocol and the command line program with all ten plans in place. All 14,119 that ran passed
(`3311c114-e0d6-4beb-a8d8-f6adf8b388a3`). It skipped 34 tests that are marked to be run separately, mostly benchmarks
and helpers that other tests start.

After that I made the fixes in #7147 and #7157 and corrected text in #7146 and #7149. The desktop interface and terminal
grid tests then ran again on the worker with the final code, and all 7,510 passed
(`68be0682-6617-43a2-a952-a50c43028811`). My fixes changed no code outside the desktop interface.

On an x86_64 Linux test machine I ran the desktop interface tests around my fixes. All but one of 2,511 passed
(`e03f916e-c5eb-42b8-a3b8-1f632916deb3`). The one was a new test of mine that started from a wrong assumption. I
corrected the test and it passed with its neighbours, 224 in all (`93a0ff78-510d-4716-b546-d5c9a3b153b4`). I then took
out the whole fix in #7147, and the tests in #7147 and #7157 that cover it failed, as they should. The tests in #7147
also failed when I took out only the main parts of how it hands the keyboard back, one at a time
(`a38d5578-f4b4-49a2-8eba-621be43c5450`).

Two earlier runs of these tests also failed because of mistakes in how my new tests were set up, not because of the fix
(`e9fc0845-053f-48b4-85da-c8ae64e10bfe`, `593a5973-279b-4ca2-86c7-918913fa932b`).

All 283 command line and end-to-end tests that I selected passed (`7a19f5f0-5567-405b-97f0-c54d2e76f777`). They ran
before my fixes. Both benchmarks of long chats passed (`a0cf2d3c-aa5f-4c2a-94bc-b26923f78127`), also before my fixes.

The reference screenshots all match on the final code (`28bd4eb5-775f-4392-922b-df7b4e7d61c9`).

The Rust linter passed for the whole project on the final code. I allowed three style warnings that were already on
main: a type with one much larger case (`large_enum_variant`), a roundabout error check in a test (`err_expect`) and a
needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are unrelated to this work. They have no
TODO entry, so they need one if you want them fixed. The linter also printed a few older warnings about unused
dependencies and package details, which don't make it fail.

I skipped the remaining end-to-end tests and the installer tests because the unit tests cover the changed parts with
stand-ins for the hosts. I used no live hosts and ran nothing on a Mac because this round's test machines run Linux.

The website built, including the check of its internal links, and its release notes tests passed. The spec check
reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO, instruction and test delay
checks passed. While I was testing, main gained only #7146 and #7152, which are part of this round, and planning text.
After the last test runs I changed two code comments in #7147.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm \
  -p farhelm-supervisor -p farhelm-proto -p farhelm --lib --bins
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(desktop::) | test(layers) | test(prompt) | test(focus) | test(launcher::) | test(settings::)'
cargo nextest run --locked -p farhelm-gui --lib -E 'test(outlives) | test(layers) | test(exit)'
cargo nextest run --locked -p farhelm --bins --test spawn_cli --test e2e \
  -E 'not binary(e2e) | test(direct_agents::) | test(host_creates::) | test(host_tabs::)'
cargo nextest run --locked -p farhelm-gui --lib --release --run-ignored only \
  -E 'test(/rendering::benchmark_plain/)' --no-capture
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
