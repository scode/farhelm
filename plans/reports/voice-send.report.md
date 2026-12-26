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

### Landing

#### What else landed

Nineteen plans landed together in this round, this one twelfth. The others are `late-action-bell-notifications`,
`ready-checkout-and-cache-follow-ups`, `delete-jobs`, `confirm-trash-row`, `confirm-old-template`,
`confirm-tensorlake-key`, `import-losses`, `confirm-adopt`, `confirm-takeover`, `forget-host`, `uninstall-local-loss`,
`claude-endpoint`, `expired-signin`, `new-tab-focus`, `sandbox-origin`, `linux-survivors`, `checkout-lifetime` and
`close-restart-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- The round before this one: `session-activity-and-status-follow-ups` (#6865, #6871, #6879 and #6890),
  `close-and-delete-frozen-shell-tabs` (#6851 and #6867), `guarded-advice` (#6880), `preserve-isolation` (#6881),
  `edit-hidden-command` (#6883), `mac-uninstall-list` (#6882), `fresh-template-base` (#6884), `grant-reach` (#6893),
  `settings-consent` (#6888), `interrupt-jobs` (#6895), `suspend-limits` (#6885), `restart-jobs` (#6886),
  `tab-job-lifetime` (#6891) and `replace-history` (#6894).
- Changes to the instructions for agents and to their tools (#6917, #6918 and #6931).
- Corrections to the written rules (#6914), records of the product council's opinions (#6912), and TODO entries and
  follow-up plans (#6915, #6920, #6921 and #6928).

None of them changes when a recording stops or is sent. `dictation-kept-recording-follow-ups` landed before this plan
was started, and this plan builds on it.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
nineteen plans of the round against each other and against what main gained. They found nothing to fix and nothing that
needs a decision from you. The landing changed nothing after the review.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The recording bar gives no warning before the ten minutes are over. Your decision covered only what happens at the
  limit. The user experience effort tracks it (`dictation-limit-gives-no-warning`). Its text still describes the old
  behavior, in which Farhelm then sent the recording.
- The website also describes the old behavior. Only a docs refresh may edit it, so the plan left a note for that
  (`voice-recordings-are-kept`).
- Nobody tried this on a Mac with a real microphone. The executor had only Linux, and the part that records sound didn't
  change. The tests use stand-ins.

From the landing's review:

- No test checks the note "10-minute limit reached" any more when you had already pressed Send. The sending itself is
  tested. It is a small gap, so the landing left it. Nothing tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the nineteen plans of this round together. The first reviewers read commit 3bf864ec, the second group
57d3fd54 and the third a3634a00. After a3634a00 the landing changed only two code comments, the names of two tests in a
written rule, and the list of reference pictures. It also moved the round onto what main had gained meanwhile (#6921,
#6928 and #6931), which changes only planning tools, agent instructions, TODO entries and queued plans. That made commit
ffa689b2. The landing checked those changes itself. Merging gives the commits new ids.

On the test worker (Linux on arm64), at a3634a00:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; all 6835 passed, 19 more are
  ignored by design (run 2787c40f-d37e-4f02-bfb0-2ce81699cca7).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 520fe1cd-d019-4bf0-9509-8fdae503ef65). Every
  step of the second passed (run c57e979e-e000-4909-9708-7564955f754e).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at cb3630d8; all 8103
  passed, 180 more are ignored by design (run a3bbd1eb-6b16-4007-a6b0-61782a3eccec). One of them,
  `the_protocol_survives_a_login_zsh`, passes without checking anything where zsh is not installed, as here.
- After cb3630d8 the landing changed the daily cleanup of cached repositories and the text about Uninstall outside the
  app. The tests of those two and of the helm's channel to the window,
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm --lib` with a filter for them, ran on the final
  version of that code; all 136 passed (run b56d47b4-e7a8-415e-9823-ed106e6fca3b).
- The app's reference pictures, `python3 scripts/check-gui-goldens.py --update`, on the final version of the app's code
  (run 43084733-ac51-4b0e-92f4-35ee89b7abe7). Compared with the pictures that the plans had recorded, only the Uninstall
  question differed, in the light and the dark theme, because the landing made its text longer (#6904). The landing
  looked at both and published them.

On the development machine, at a3634a00, these passed: `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with
which agents drive the app, run 5a333f39-47da-43c7-858e-406d05df7452), `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, and `python3 -B scripts/spec-for check` at each of the round's 24 commits.
These passed at ffa689b2: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
`python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown formatting) on the changed files, and
`python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Earlier runs that failed, and why:

- The first build didn't compile, because plans of this round and main meet in the same code (run
  05c0a143-14c5-43b6-a2a0-a7551bf449d5). The landing fixed it.
- One app test then failed, because two plans of this round treat a tab that opens late differently (run
  2f3d504d-9102-4c66-b713-4151175d616a). The landing joined them (#6913).
- After the first fixes, three app tests failed (run 75131f3b-f1d7-46bc-8122-c07745099d23), and after the second fixes
  two (run 6c5ee3b1-f956-4198-b392-14b5475ba5eb). They expected the earlier words or steps. The landing updated them.
- The first version of the landing's new test for the daily cleanup failed, because the test itself was wrong (run
  ed4f4826-dc79-4b65-8ec0-e5ffb8d5df7e).

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent, a real screen reader and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
