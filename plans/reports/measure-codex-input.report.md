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
