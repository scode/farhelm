## What this was about

Changing microphones could restart a stopped recording, and cancelling after Continue could throw away the speech you
had kept. A double-click could discard the next recording. Quitting right after Discard or delivery could leave a copy
that came back at startup. Farhelm also gave little warning when it couldn't save speech or recovered only part of it.

## Things you should know

- As agreed, Settings and the session bar switch a live microphone or save your choice for later. Only the kept
  recording's own Mic menu also continues it. Cancel or Escape after either way of continuing restores the earlier take
  and any uploaded copy's location. A hidden notice can return because the recording stopped again.
- Hide notice keeps the recording. Discard still acts on one click. Double-click protection covers Discard, Continue and
  Send on the kept bar and Discard and Send in notices.
- After a failed save you can still send all the speech in memory. Quitting can lose it. Near a permission request the
  short warning sits by the level meter so the full cancel hint stays visible. Scrolling the hint with a key would
  cancel dictation. The full warning is available on hover and announced separately.
- After restarting, the bar and both kinds of notice warn if audio may be missing. That warning survives Continue. Even
  if only the cancelled part failed to save, Farhelm may still warn about the intact earlier part. This deliberately
  errs on the side of caution.
- Quit gives pending deletions and undoing a continuation up to 200 ms within the app's existing deadline. It doesn't
  wait for uploads. If cleanup fails or times out, there is no closing alert. A recording still readable on disk can
  reappear, possibly with the cancelled speech.

## Open questions and possible follow-ups

- Consider guarding live Send too. The plan explicitly limited the guard to five buttons. A second click on Continue can
  hit live Send after the bar changes. In the Linux layout test the buttons overlapped at sampled widths of 740–840 px
  while opening and 860–960 px while listening. This measured positions, not a completed upload.
- The website still says interruptions discard speech. Code plans leave those pages for the docs refresh. The docs note
  now covers cancelling a continuation too.

## The PRs

- [#6813](https://github.com/scode/farhelm/pull/6813/changes) Keep microphone choice separate from continuing a
  recording.
- [#6819](https://github.com/scode/farhelm/pull/6819/changes) Protect the next recording and distinguish Hide notice
  from Discard.
- [#6829](https://github.com/scode/farhelm/pull/6829/changes) Warn about unsaved and possibly incomplete audio.
- [#6835](https://github.com/scode/farhelm/pull/6835/changes) Finish pending deletions during Quit.
- [#6840](https://github.com/scode/farhelm/pull/6840/changes) Keep the earlier take on Cancel or Escape.

## Checks run, reused and skipped

- On Linux x86-64, ran
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/voice|dictat|recording|microphone|many_attachment_messages_leave|terminal::attachments::tests|a_later_failure_keeps|quit_stops_recording/)'`
  through the recorder with four slots. All 252 passed at `f633e10e`, including disk recovery, immediate Quit,
  cancellation after switching microphones, screen-reader announcements and layout at minimum size (run
  `81ac5352-019f-4c37-9486-4eb9343eab0d`). The later edits only touched spec summaries, Cancel help and its test.
  Interrupted runs returned no recorder IDs and are excluded.
- Reran the same command with `test(voice_cancelling_a_continuation_restores_the_kept_recording)` for the revised Cancel
  help at `6e6ded04`. It passed (run `f373f2fb-80e7-4200-97ee-60ed7fe1f8ab`).
- Measured Continue and live Send with a temporary probe using
  `cargo nextest run --test-threads 4 --retries 0 --locked -p farhelm-gui --lib --success-output immediate -E 'test(voice_continue_adds_to_a_kept_recording)'`
  at `05e834d9` (run `fea52754-7034-45e6-b259-e2bd86e10e19`). Removed the probe. The ordinary saved layout for those two
  buttons hasn't changed.
- Ran `python3 scripts/check-gui-goldens.py --jobs 16 --update` through the recorder. Inspected and published the light
  and dark notices (run `3143359e-b7ee-4467-a0a7-911850ca5164`) and the new failed-save example (run
  `52328d7d-d3f1-4b8c-bec8-e6f83200f030`). Reused that second full update's comparison at `7b093851` (same command and
  run `52328d7d-d3f1-4b8c-bec8-e6f83200f030`) because the later changes to Quit and continuation help don't affect these
  scenes.
- `cargo clippy --locked -p farhelm-gui --lib --tests -- -D warnings` at `f633e10e` (only prose and a matching test
  string changed later), rustfmt, dprint, diff, changelog, instruction, spec and test-delay checks passed. The
  instruction and spec checks retained existing warnings.
- Skipped unrelated suites. Linux exercised the shared picker with simulated microphones. It couldn't exercise the macOS
  session-bar test or real microphone permissions.

## Review gate

Opus reviewed each PR at high effort. Follow-ups strengthened the tests and simplified the compact warning. The first PR
passed spec review directly. The second and fourth passed focused reviews after adding missing rule references. The
third and fifth had summary corrections verified locally. Both whole-stack reviewers found no remaining violations at
`75412344`. Gemini 4 Neon reviewed the in-app wording at high effort. It suggested one change to make Cancel help say
exactly what you keep. I applied it and verified the wording locally and reran its test on Linux.
