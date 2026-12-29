## What this was about

Switch sessions while the window is busy and the recording you come back to could lack your last words, or be missing
altogether. If you were looking at a second recording when an earlier upload failed, Discard could delete the one that
just came back. Farhelm could also hide a failed save or suggest that Esc would close a menu when it would throw away
dictation.

## Things you should know

Switching away keeps audio already received, including the first buffer if the window hasn't processed it. After Send,
switching away while the microphone closes still uploads the audio received so far. If the microphone fails, even
silently, Farhelm keeps that audio instead. Cancel still discards new speech. Cancelling a continuation restores the
earlier recording.

The recording on the bar keeps its place. An upload that comes back or an older recording found at startup waits behind
it. Continue keeps the place until Send. After a restart, Farhelm offers recovered recordings oldest first.

A saved recording can now share its bar with a warning that quitting will lose another recording in that session. This
includes unsaved uploads. In another session, the first failed save brings back a notice you hid while it said the
recording was saved. You can hide the warning again. Send the recording before quitting. A failed write of the
description alone can also trigger the warning even if the audio reached disk.

During chat dictation, the prompt hides a hint to press Esc to close the slash menu or cancel the turn. Esc still
cancels dictation first. The hint returns after Send or Cancel where the chat normally shows it.

## Open questions and possible follow-ups

- As agreed, Quit still saves nothing extra. Quitting or a crash can lose more than the last second if the app is
  behind. While older recordings load, a new recording can still appear saved before it reaches disk. The maintainer
  deferred that fix.
- A timeout can still say the microphone didn't close if the window processes the deadline before a queued reply. The
  recording stays. The small audio fix preserves those samples and leaves timeout wording alone.
- A press on Hide notice that spans the save failure may dismiss the updated warning on release. The change covers
  notices already hidden. Giving the updated button a new identity could also move keyboard focus. I left that tradeoff
  for review.
- Two existing docs pages describe local storage as WAV. Farhelm keeps raw samples locally and makes a WAV for upload.
  The storage format didn't change and the plan leaves those pages to a docs refresh.

## PRs

- [#7218](https://github.com/scode/farhelm/pull/7218/changes) keeps queued audio on interruption.
- [#7219](https://github.com/scode/farhelm/pull/7219/changes) keeps Discard on the recording shown.
- [#7220](https://github.com/scode/farhelm/pull/7220/changes) warns about other unsaved recordings.
- [#7221](https://github.com/scode/farhelm/pull/7221/changes) restores a hidden notice when saving fails.
- [#7222](https://github.com/scode/farhelm/pull/7222/changes) hides misleading chat key hints during dictation.

## Checks

I ran
`python3 scripts/record-test-run.py --kind development --runner nextest --selection 'GUI dictation, kept recordings and prompt hints' --concurrency 'four slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/voice|dictat|recording|prompt_strip|kept_bar/)'`.
All 259 selected tests passed at `9caa1f36` in `8c05cce8-8192-4b31-aa80-739a109f7b44` and again at `e8b67b94` in
`85bdb436-dd5d-4163-8cd6-5d3d2d4c134a`. After the recorder failure fix I ran the same selection again at `cc2b32e1`. All
259 passed in `45b39b81-5b39-4839-a23e-896bb33e4bb2`. The tests use a simulated microphone and cover switching before
the first buffer is processed, final audio after Send, cancellation, late loading, failed uploads, save failures and
both hint states. Existing tests exercise timeouts separately. I kept the combined queued-audio and timeout case out
because forcing that ordering needed a new test hook beyond the size limit.

Rust and Markdown formatting on changed code and docs, whitespace, TODO, agent instructions, changelog and test delay
checks passed. The spec checker found 366 warnings and no errors. I skipped real microphone checks because the
regression requires controlling the exact order of events in the GUI. I skipped unrelated suites and screenshots because
the reference scenes don't exercise multiple recordings or a real capture with the chat hint.

`cargo clippy --locked -p farhelm-gui --lib --tests -- -D warnings` failed on enum size in the protocol crate. With
`--no-deps`, it flagged another enum in chat links and clones in the text input and action notes tests. Those four files
are unchanged and outside these fixes.

## Review gate

Opus reviewed each PR. I clarified the limits of saving at Quit and added coverage for Cancel after Send, unsaved
uploads, the visible warning and the key hint after Send. The full spec review found that switching after Send could
upload incomplete speech if the recorder stopped without a reply. I fixed that and corrected a comment on what the
worker can lose at Quit. A fresh review verified the changes against the spec. Gemini reviewed the wording and found no
issues.

### Landing

Switching away in the middle of dictation keeps your last words. Discard stays on the recording you are looking at.
Farhelm warns you again when a save fails after you hid the notice.

This landed second of four plans in the round, after ignore-stray-clicks. An independent reviewer read the whole change
again, checked it against the most relevant half of the rules and found nothing to fix. The executor's review covers the
other half. Another compared everything landing together and found no conflict.

I changed nothing. These leftovers from the executor's report still stand:

- A press on Hide notice that begins before a save fails can still dismiss the new warning when you let go.
  ignore-stray-clicks doesn't change this, because the button stays clickable throughout. Fixing it could move keyboard
  focus, so the executor left the choice to you.
- After Send, Farhelm can say the microphone didn't close in time although it did. The recording is kept and nothing is
  lost. The executor left the wording alone because the plan was about the audio.
- No test covers audio that is still waiting when the time limit for closing the microphone after Send passes. The
  executor left that test out to keep the change small. The landing review found that the same is true when the app
  resets its own window. The code handles both the same way as the tested switch, so I left both without a test.

The report's limits on Quit and on recordings made while older ones load, and its note about two docs pages, also still
stand.

One small thing I noticed is that the reference pictures of dictation in a chat still show the key hint that Farhelm now
hides. The pictures don't start a real recording, so they can't show the difference. The tests check the hint directly.

**Run at landing, for all four plans together.** The unit tests of the parts these plans touch passed on Linux cloud
machines, because the test worker couldn't be reached. Another 43 aren't part of a normal run, such as benchmarks and
tests that need a real Mac, so these runs left them out. The passing tests were 7,631 for the desktop app
(`53ff14a8-d35e-4a3e-aea8-9b9e2cbdd99d`), 3,524 for the helm and protocol (`96edc649-fa79-4060-a823-bc025ad7268a`) and
3,055 for the supervisor (`f5f38249-b658-4f1b-a387-6910787e4c7d`). The desktop app's tests and the screenshot comparison
below ran before the repair described in the chat-sessions-after-failures notes was final. I didn't repeat them, because
the repair only changes the supervisor. The helm, protocol and supervisor tests ran on the final version. The full Linux
screenshot comparison matched (`51b04930-0710-4587-981c-c7e82c1d2ff3`). The tests for our changes to the GPUI library
passed too, 22 for the library itself (`a1aa4eb1-764e-4beb-8103-6f0cf7ca7ae0`) and 14 for its Linux part
(`5cb85e95-0655-45ef-875d-e7ef344ed751`). A lint of the whole project passed. I turned off three style rules that
earlier landings found main already breaks. The formatting, specification, changelog, instruction, TODO and test delay
checks passed. The Markdown check only complained about old entries in the triage archive, which were like that before.

**Skipped.** End-to-end tests with real hosts, sandboxes and containers. The unit tests cover the changed paths with
stand-ins. I ran nothing on a Mac.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-helm -p farhelm-helm-client -p farhelm-proto --lib
cargo nextest run --locked -p farhelm-supervisor --lib
python3 scripts/check-gui-goldens.py
cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support \
  --test native_key_metadata --test driver_record --test hitbox_occlusion --test accessibility_press \
  --test interrupted_press --test reduce_motion --test activation_token --test mixed_font_ellipsis \
  --test right_to_left_wrap
cargo test --locked -p gpui_platform_linux --lib -- \
  attachment_clipboard native_key_metadata motion_during_uri_read wayland_click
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
```
