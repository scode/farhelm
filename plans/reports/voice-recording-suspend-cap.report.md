### What this was about

A forgotten microphone permission prompt or failed input switch could keep a billed sandbox awake indefinitely. As you
chose during planning, dictation still keeps the sandbox awake. Farhelm now cancels a recording if the microphone takes
ten minutes to open or the user spends ten minutes waiting to replace a failed input.

### Things you should know

- **A timeout discards the whole recording**, including audio from before a switch. Nothing uploads. A window notice
  explains how to try again and stays available to screen readers. A late permission grant cannot restart the recording.
- The sandbox's full idle interval starts again when the recording ends. Billing can continue during that interval. The
  ten minutes apply separately to each opening attempt and each pause. Waiting uses none of the ten minutes of audio.
- Send hides the controls immediately, but the microphone may still owe the app its last buffer. The outline suggested
  clearing the timer on Send. A stalled microphone start might never answer, so I kept the original deadline during that
  wait. A timely answer still goes through normally.

### Open questions and possible follow-ups

Once Listening begins, a device that stops delivering buffers without reporting an error can still keep the sandbox
awake until cancellation or disconnection. You accepted that gap during planning. I left it alone because detecting a
stall after recording has begun is a separate policy decision.

### Pull requests

- [#5870](https://github.com/scode/farhelm/pull/5870/changes) limits how long a recording can wait for a microphone.

### Checks run, reused and skipped

- Linux, through the test recorder with four slots and zero retries.
  `cargo nextest run -p farhelm-gui --lib -E 'test(/voice|session_pane::/)'` exercised the controller, window, and fake
  helm connection. The first run passed 309 tests (`9c31245d-b0a6-4aea-8550-97e71772c555`). I reran it because I had
  edited the tests during the build and added a check of the rendered notice. All 309 passed on `3e1c50289253`
  (`b60a1e6b-ff7b-4cf6-a845-bec6ac987867`), including the screen-reader check. Both run records were complete with no
  runtime skips.
- The six new tests use a simulated clock and microphone. They cover an inactive window, late readiness, Send before
  readiness, a live switch, a failed switch, a fresh retry and continued listening.
- `cargo clippy --all-targets -- -D warnings`, Rust and Markdown formatting, changelog validation, agent instruction
  checks, the test-delay check and spec validation passed. The instruction and spec checks still report unrelated
  warnings.
- No earlier runtime result was reused. I skipped unrelated suites and a new native Mac build because the timeout lives
  in the shared desktop controller and the microphone backend did not change. These tests simulate a stalled device.
  They cannot demonstrate how a physical device behaves when it hangs.

### Review outcome

Opus 5.5 at high effort caught the Send case. The independent scope review confirmed the fix. I also strengthened the
retry and notice checks and shortened the time the tests spend drawing unrelated frames. The spec review found that
screen readers could reach Dismiss without reading the warning. Voice notices now expose their text. I corrected missing
dependency and startup rule entries for the window that shows them. Independent reviewers verified the changes via delta
review. Gemini 4 Neon found no wording issues.

### Landing

#### What else landed

This plan landed second in a round shared with voice-microphone-icon, which landed just before it and gives the voice
controls a microphone icon. Since this plan branched, main gained only the plan queue's own records. The landing monitor
and a separate reviewer each read the two changes against each other and found no interaction. The icon plan changes how
the microphone picker looks but not what it does, and none of this plan's tests look at the picker's contents. No
screenshot draws the voice notice this plan changed, and the full screenshot comparison passed with both plans together.
The rebase left this plan's change exactly as the executor delivered it.

#### The landing's spec review

It ran, because a second plan landed in the same round. Both reviewers (the rules were split between two) came back
clean.

#### Fixes the landing made

Three small changes that a reviewer marked optional. None changes what the app does. All were made after the checks
below. Afterwards, `cargo fmt --all --check`, `dprint check` on the three changed files and
`python3 -B scripts/spec-for check` on them were rerun and passed, and no new rules came into scope:

- The idle-suspension rule for sandboxes now lists three of the plan's six new tests, the ones where a recording times
  out, among the tests that enforce it. Before, only the voice dictation rules listed them, though the new ten-minute
  limit is written into both.
- A code comment on the voice notice said it was only for timeouts. Every voice notice is drawn that way, so the comment
  now says so.
- The code comment on the ten-minute limit now cites the idle-suspension rule it refers to.

#### Left for later

Nothing new from the landing. The executor's open item stands, and the executor left it because you accepted the gap
during planning: once a recording is listening, a microphone that stops delivering sound without reporting an error can
still keep the sandbox awake until the recording is cancelled or the window disconnects.

#### Checks

Checks run now, on the round's combined tip (voice-microphone-icon and voice-recording-suspend-cap stacked on the latest
main, 810ace6d):

- On an arm64 Linux test machine, `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- On the same machine, the whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, passed
  4676 tests (run fac5c6d6-fe70-4a90-a501-db91665e3db2). Each executor had run only a filtered part of it. The four
  skipped tests are the three screenshot comparisons, which need the reference pictures and ran separately below, and
  the agent-mark image writer, which runs only on request.
- On the landing machine, the full Linux screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed all four
  jobs against the manifest the microphone icon plan updated (run a77fd81e-53b2-44c9-bace-8feb6daf4aac).
- `cargo fmt --all --check`, `python3 scripts/check-test-sleeps.py` (319 delays, none without a reason),
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/spec-for check` (no errors),
  `python3 -B scripts/todo-picker.py check` and `dprint check` on every changed Markdown file passed. A repository-wide
  `dprint check` fails only on the frozen triage archive, which neither plan touches and which was already in that state
  on main.

Reused: none of the executors' runs; the landing reran everything above on the combined tip.

Skipped: the helm, supervisor, protocol and end-to-end suites, because neither plan changes code outside the desktop
app, and voice-recording-suspend-cap stops keeping the sandbox awake through a message the helm already handles. A
native macOS build and capture were skipped too: the details bar's Mic button is drawn only on macOS and has no
screenshot, but it is the same button the recording pill uses, which the Linux screenshots cover. On-demand CI was not
run; landing does not require it.

The landing's three fixes came after these runs and change only comments and a spec's test list, so the runs still
apply. After the merge, main matched the checked tree except for those three files and the plan queue's own records.
