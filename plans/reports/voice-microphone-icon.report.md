### What this was about

Voice settings used the gauge for metered hosts as a placeholder. The chosen studio microphone now appears in the
Settings sidebar and Voice heading, next to Mic in the session details bar and beside the device name while recording.
Metered hosts keep the gauge. The drawing is original to Farhelm.

### Things you should know

The icon and gap add 17 pixels. When a microphone disconnects, the Unavailable picker can now wrap below the warning and
cover an extra row of terminal output until the warning clears. I kept the icon there because the warning stays
readable, the terminal keeps its size and shortening the cap on long device names wouldn't affect this short label. The
recording controls still fit with a permission request at 720×560. Labels, keyboard navigation and hover help are
unchanged.

### Open questions and possible follow-ups

None.

### PRs

- [#5869](https://github.com/scode/farhelm/pull/5869/changes) uses the microphone icon throughout Voice.

### Checks run, reused and skipped

- The recorded Linux GUI run (`cargo nextest run -p farhelm-gui --lib`, filtered to assets, settings, voice, session
  panes and direct agents) passed all 1,268 selected tests, including recording during a permission request
  (`8fd477eb-6fe0-48fa-94b1-8402a5bf4dd3`).
- I ran `check-gui-goldens.py --update` (`562cbff8-4fd5-41ec-ae09-ab32d34b34f1`), inspected light and dark changes and
  published 104 screenshots. The full comparison passed (`c6d37236-c77b-4fc8-be0c-72a4b02f2e74`).
- Clippy with warnings denied, Rust formatting, dprint, changelog format, TODO assignments and spec structure passed.
  The runtime checks and Clippy still apply to the code in `8ef4edc0`. Only two documentation comments changed
  afterwards. I rechecked formatting on that file and spec structure.
- I skipped live macOS capture and unrelated suites because this changes rendering only. The Linux screenshots exercise
  both picker variants directly.

### Review gate

Opus 5.5 high found no correctness issues. I kept the wrap described above and clarified the icon documentation. The
combined PR and whole-stack spec review was clean at `946ede6b`. No in-app wording changed, so the wording review did
not apply.

### Landing

#### What else landed

This plan landed first in a round shared with voice-recording-suspend-cap, which landed after it and adds a ten-minute
limit on waiting for a microphone. Since this plan branched, main gained only the plan queue's own records. The landing
monitor and a separate reviewer each read the two changes against each other and found no interaction. The other plan
does not touch the picker or the Settings section list. None of its tests look at the picker's contents. The new voice
error notice it draws appears in no screenshot. The rebase left this plan's change exactly as the executor delivered it.

#### The landing's spec review

It ran, because a second plan landed in the same round, and came back clean with nothing to fix.

#### Fixes the landing made

None.

#### Left for later

Nothing.

#### Checks

Checks run now, on the round's combined tip (this plan and voice-recording-suspend-cap stacked on the latest main,
810ace6d):

- On an arm64 Linux test machine, `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- On the same machine, the whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, passed
  4676 tests (run fac5c6d6-fe70-4a90-a501-db91665e3db2). Each executor had run only a filtered part of it. The four
  skipped tests are the screenshot comparisons, which need the reference pictures and ran separately below, and the
  agent-mark image writer, which runs only on request.
- On the landing machine, the full Linux screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed all four
  jobs against the manifest the microphone icon plan updated (run a77fd81e-53b2-44c9-bace-8feb6daf4aac).
- `cargo fmt --all --check`, `python3 scripts/check-test-sleeps.py` (319 delays, none without a reason),
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/spec-for check` (no errors),
  `python3 -B scripts/todo-picker.py check` and `dprint check` on every changed Markdown file passed. A repository-wide
  `dprint check` fails only on the frozen triage archive, which neither plan touches and which was already in that state
  on main.

Reused: none of the executors' runs; the landing reran everything above on the combined tip.

Skipped: the helm, supervisor, protocol and end-to-end suites, because neither plan changes code outside the desktop
app, and the second plan stops keeping the sandbox awake through a message the helm already handles. A native macOS
build and capture were skipped too: the details bar's Mic button is drawn only on macOS and has no screenshot, but it is
the same button the recording pill uses, which the Linux screenshots cover. On-demand CI was not run; landing does not
require it.
