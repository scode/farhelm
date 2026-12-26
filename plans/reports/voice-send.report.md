## What this was about

A stray tap on Right Option could start hands-free dictation. Ten minutes later Farhelm could upload room audio and
submit it to the agent, even with another app in front. You chose to stop recording at the limit and wait for Send.

## Things you should know

At ten minutes of audio the recording stays on this computer. The session shows why it stopped and offers Send and
Discard. A full recording has no room for Continue. This includes time recorded before switching microphones or
continuing a kept recording. Releasing a held shortcut after the recording has stopped does nothing.

You can still send while recording by releasing a hold, using the shortcut again hands-free or clicking Send. If the
last audio fills the recording while the microphone closes, that Send still counts. Typing during the upload still
leaves Enter to you.

## Open questions and possible follow-ups

The bar still shows elapsed time without advance warning. Someone looking elsewhere can keep speaking after recording
stops. The existing effort about warning before the limit covers that separate decision. Its example of automatic
sending describes the old behavior. The website also describes the old behavior. I left a correction for the docs
refresh because code plans leave those pages alone.

## PRs

- [#6905](https://github.com/scode/farhelm/pull/6905/changes) keeps a recording local when it reaches ten minutes.

## Checks run, reused and skipped

- The Linux test recorder ran `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/voice|dictation|recording/)'`.
  All 224 selected tests passed in run `848410d4-fbdd-4edf-b002-50f7a0ce4ca9`, including a late release, Discard, a
  microphone switch, a continued recording in the background, Send and recovery after a short write.
- Reused that run, Rust formatting, test delay checks, instruction checks, changelog format and the spec check (386
  warnings, no errors) from `a9756afd` because only the archive link changed afterward. Checked that link and ran
  `git diff --check` on the final change. Markdown formatting passed for the updated contract and docs note.
- The tests simulate microphone events and transfers. I skipped live macOS capture on Linux and the full suite because
  the native recorder and upload service did not change.

## Review gate

Opus High found that a short copy recovered from disk could restart recording when you chose a microphone. Fixed and
tested that case and strengthened the hold and switch tests. Spec review deferred to landing (#6855). Gemini 4 Neon High
found no wording issues.
