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

### Landing

#### What else landed

Four plans landed together in this round, this one first. The others are:

- `approval-card-focus-and-shortcut` (#6815, #6824 and #6833)
- `sidebar-width-drag-and-read-state` (#6822, #6828, #6832 and #6841)
- `bulk-action-prompts-and-marks` (#6827, #6831 and #6839)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `slash-menu-keeps-the-pick` (#6812 and #6821), `returned-prompt-missing-file-row` (#6823), `recent-agent-views`
  (#6818) and `launcher-and-template-form-polish` (#6811, #6814, #6817 and #6826).
- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808), `config-transfer-follow-ups` (#6780, #6793
  and #6804), `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806), `template-validation-and-stacking`
  (#6801, #6807 and #6810) and `atomic-template-rename` (#6805 and #6809).
- `ignore-remote-shell-startup-banners` (#6776, #6784, #6797 and #6800) and `tensorlake-snapshot-and-setup-follow-ups`
  (#6777, #6783 and #6802).

One of the plans on main, about file transfers, had given notices a new neutral look (#6803). This plan adds a divider
before the last button of a notice about a kept recording. The landing joined the two (#6819), so the divider now takes
the color of the notice's own text. The pictures of these notices came out the same as before.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the four plans against each other and against what main gained. They read the version with the
joined notices. They found no bug beyond the case under Leftovers that the plan accepts, and nothing that needs a
decision from you.

Both named the same fix. Two rules said that a second click on **Continue** does nothing to a kept recording. That
promised too much, because the second click can press the live recording's own **Send** (see Leftovers). The rules and
their history now say so (#6819). This changed only the text of the rules. I checked it against the code and the plan
myself, and nobody else reviewed it.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report:

- If you double-click **Continue**, the second click can press the live recording's **Send**, which appears in the same
  place. The kept speech then goes to the agent before you add anything. The executor saw the two buttons overlap at
  some window widths: 740 to 840 pixels while the microphone opens, and 860 to 960 while it listens. The plan limits the
  protection to five buttons and leaves this one out, as you agreed at planning, so the executor and the landing left
  it. Protecting it too would be a change of one line. Nothing but the rules tracks it.
- When you quit, Farhelm waits at most 200 ms for a recording to be deleted or put back. If that fails or takes longer,
  there is no message, and the recording can come back at the next start, perhaps with the speech you cancelled. The
  toolkit the app is built with allows no more than 200 ms at that point. At planning you accepted that a failure is
  only written to the log, so the executor and the landing left it. Nothing but the rules tracks it.
- The page Work in a session still says that an interruption discards your speech. Only a docs refresh may edit that
  page, so the plan and the landing left it. A note for the next docs refresh covers it, cancelling after **Continue**
  included.
- Nobody tried this on a Mac or with a real microphone. The executor ran only on Linux, where the test of the microphone
  menu in the Mac's session bar can't run. The landing's machines run Linux too.

The landing leaves nothing else.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit 64bac07d. Merging gives
the commits new ids. Commit 2e8b20fb is the version the reviewers read. After it, the landing changed only the text of
rules and one draft release note, so the runs on it still count.

On the test worker (Linux on arm64), on 2e8b20fb:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6629 passed, 19 are ignored by
  design (run afd4f6ca-6be8-4491-b596-93a54ff9ed5f).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 5cd9b2fb-0913-4e91-b08e-48a5cf7a121d). Every
  step of the second passed (run 19adea8d-b5a2-47b6-867b-ccd652fe87e8).

On two rented cloud machines (Linux on x86_64), on 2e8b20fb:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  734cb22c-24f5-4eed-85cc-05e895c80abd).
- All unit tests of the helm and of the messages between Farhelm's parts,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm --lib`; 3244 passed, 3 are ignored by design (run
  391b0d56-31d6-4aff-99c2-860834ed7fb4).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` passed.

On the development machine, on 64bac07d, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the
round's 15 commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
54520e0f-2a56-49dc-ba8f-6a2f2677dbe4), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter. They had
also passed on 2e8b20fb and on a version in between (the 98 tests in runs e5356003-97e4-47e4-a25b-637617ecf3a3 and
46161f0a-1589-44ce-82e2-d71404b9212b).

Reused:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, from an earlier round, on
  commit 894dab9f (7928 passed, 180 are ignored by design, run 722e4c5f-7d41-4afa-a8fe-7f93f7578e60). One of those that
  passed checked nothing, because it needs zsh and the machine had none. The run still counts, because outside the app
  the only code that changed after that commit is the list of shortcuts that dictation can't use, and the new run of the
  helm's tests above covers that. The rest was comments.

While the round was landing, #6854 also merged. It only adds records of the product council's advice, which no plan
touches, so no check was repeated for it.

Skipped:

- A Mac, a real agent, a real microphone and a real screen reader. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
