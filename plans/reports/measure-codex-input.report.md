### What this was about

The earlier typing measurement included the work of displaying a reply. In the new comparison, typing one letter in an
8,000-entry Codex chat took a median 3.15 ms of thread CPU alone. Four small updates to the same reply plus the letter
took 34.18 ms when processed separately and 8.92 ms when delivered together. These are costs for the whole sequence in a
synthetic desktop replay. They don't tell us how long a real keystroke takes to reach the screen.

### Things you should know

Adding 16 bytes to the last reply made Farhelm parse earlier replies again and recalculate their ages. With four
separate updates that happened four times, even without typing or scrolling. Grouping reduced it to once. In a separate
replay, holding events for a group delayed a correction by two test frames and an approval request by one. The 400 ms
answer guard starts when the request appears. The edit and scroll movement appeared by the first test frame after input.
No change to how the app handles input or output ships here.

### Open questions and possible follow-ups

I recommend one experiment before choosing a fix. Measure reusing unchanged rows and their timing information while
preserving the reader's place. This targets repeated work without making corrections or approvals wait. Check input
alone in reversed test order too. It was somewhat slower with more history in both runs compared in the brief, but the
difference varied and the counts don't explain it. Real output timing, input waiting behind busy frames and physical
display delay remain open because the approved automated comparison starts after Codex events reach the desktop and uses
simulated frames.

### PRs

- [#7159 — Separate input and output costs in long chats](https://github.com/scode/farhelm/pull/7159/changes)

### Checks run, reused and skipped

Both optimized benchmarks passed in each of five runs on the same worker. The first checked the CPU comparisons, the
second added frame observations, the third put input inside a pending group and supplied the table, the fourth checked
every sample's render count and the wheel probe's delivery state, and the fifth added focus and overlay checks outside
the measured interval. The counts matched across the last four runs. Timings varied. The final 8,000-entry test took
about 66 seconds and passed.

`python3 scripts/record-test-run.py --kind development --selection 'transcript benchmarks' --concurrency 'one test at a time' -- cargo nextest run -p farhelm-gui --lib --release --run-ignored only -E 'test(/rendering::benchmark_plain_/)' --no-capture`

The run IDs in order were `45693b16-d557-443d-a295-6754e9aa68e3`, `f15f7bc6-53cc-4c12-8199-4b3a800d986c`,
`2610041c-c7f1-4f17-9ce4-dd2d0b520ba3`, `6fb77e81-9467-4ed4-aa73-817dbda297ee` and
`13da393d-17e8-4da9-8e00-1b190657357b`. The final run covered the submitted tree. No outside results were reused.

Formatting, whitespace, TODO links, spec structure, agent instructions, test delays and changelog format passed. The
spec checker reported 369 warnings and no errors. I skipped unrelated suites, screenshots and live agent testing because
only ignored benchmarks and planning records changed.

### Review outcome

Opus reviewed the comparisons and verified the timing table. I strengthened the delivery checks and clarified the
remaining uncertainty. The full spec review identified missing focus and overlay checks after each measured sample. A
separate review verified the correction. No in-app wording changed, so the in-app text review didn't apply.

### Landing

This adds measurements that separate the cost of typing from the cost of showing a reply in a long Codex chat. The app
itself doesn't change.

This landed together with nine other plans. Since this work was built, main had gained the five plans of the previous
round (#7122, #7125, #7128, #7129, #7130 and #7131) and planning text. #7122 and #7125 change the chat view that is
measured here. An independent reviewer compared the ten plans with each other and with what main had when this round
started. Its one finding was that the warning about unfinished messages could disappear (fixed in #7147). I checked my
own later fixes against the other plans myself. The only conflict was in the TODO list, where I removed only this plan's
entry and kept the others.

Because of those changes I ran both benchmarks again on this round's code. They passed, so the counts of repeated work
in the report still hold. I didn't compare the timings, which come from another machine.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. One independent
reviewer read all of it again here against every rule that applies and found nothing to fix.

Two things remain:

- The executor recommends one experiment before choosing a fix, to reuse rows that haven't changed. That is your
  decision, and the reasons are in the report above.
- The benchmark prints its new rows without a table header, and the list of checks for developers doesn't mention the
  comparison. I left both because they only affect someone who runs the benchmark by hand. They have no TODO entry.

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
