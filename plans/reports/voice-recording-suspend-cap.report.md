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
