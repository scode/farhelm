## What this was about

When you dictate a prompt to an agent in a terminal, Farhelm pastes the prompt and presses Enter for you, but only if
nothing happened in between that makes Enter unsafe. An earlier change (#5948) made it start watching when you press
Send. That left one gap. After Send, the microphone can take a moment to deliver its last audio. If you started
composing text with an input method in that moment and gave it up before the upload finished, Farhelm saw nothing and
pressed Enter. Before #5948 it noticed.

On the second planning page you kept this fix and left the rest of the TODO entry, about held link presses, to two other
plans.

Farhelm now looks for composed text once more, when it hands the recorded audio over for upload. If you are composing at
that moment, it pastes the prompt and file path and leaves Enter to you, even if you then give the text up. The rule for
dictated terminal prompts (R-D30DP) says so, in the wording the plan listed.

## Things you should know

- Dictation hasn't been in a stable release, so I extended its existing changelog draft instead of adding an entry. The
  draft now says that Farhelm leaves Enter to you if you were composing text when you sent the recording, when the
  upload started or when it finished.
- I removed the whole TODO entry. Both link plans are on main: switching tabs (#5954), and another press or another
  button's release (#5966), each cancel a held link press in a terminal.
- The intro to TODO.md's Immediate section counted its entries, and the count goes stale whenever one is removed. I
  dropped the number.
- I couldn't check real microphone capture on a Mac here. The tests use a stand-in microphone.

## Open questions and possible follow-ups

- Farhelm looks for composed text at three moments: when you press Send, when the audio is handed over, and when the
  upload finishes. Text that you start and give up between two of them, including during the upload, still doesn't hold
  Enter back. Nothing is left to submit by then. I left this because the plan and its rule wording cover only those
  moments, and catching the rest would mean tracking composition the whole time.
- The user docs page on working in a session says Farhelm presses Enter if you did not type or open a dialog "while
  uploading". That leaves out composed text and the time between Send and the upload. I left it because code PRs may not
  edit user docs pages. The next docs refresh should pick it up.

## The PRs

- [#5997](https://github.com/scode/farhelm/pull/5997/changes): look for composed text again when the audio is handed
  over for upload, with a test, the rule text and its history, the changelog draft and the TODO entry.

## Checks

Run:

- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(voice) | test(/^terminal::/)'`: 562 of 562 passed (recorder
  run e5abcf74-df74-425d-8965-8086aa7b0fcc). It includes the new test and the failed-microphone test.
- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(voice_composition)'` with the fix removed: the new test
  failed as it should, because Enter followed the prompt, and the existing test for composing at Send passed (recorder
  run 602f1c2e-e50d-47d8-8396-76429fb70367).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --check`,
  `python3 -B scripts/check-gui-lints.py`, `python -B scripts/check-test-sleeps.py`,
  `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check` and `dprint check` on the changed Markdown files it covers: all passed.

Reused: the test runs predate the review fixes, which changed only a code comment, the changelog draft and TODO.md. The
other checks ran again after the fixes to the files they cover.

Skipped: the screenshot comparisons, because nothing is drawn differently, and the helm, supervisor, installer and
provisioning suites, because none of their code changed.

## Review gate

- Code review by an Opus agent at high effort: no defects. It made two minor wording points, one on the changelog draft
  and one on a code comment. I fixed both.
- Spec-compliance review of the whole change: reviewed clean. The TODO.md count was its only later change, corrected
  locally.
- User-facing text review: skipped, because no in-app wording changed.

### Landing

#### What else landed

This plan was one of five that landed together, in this order: link previews that count only once seen whole
(`tunnel-hint-covered-presentation-wait`, #5996), slash menu clicks after a dropped connection comes back
(`slash-click-reconnect-presentation`, #5999), the slash menu's "Choose again" note
(`slash-moved-default-pre-refusal-frame`, #5998), Enter after dictating to a terminal (`terminal-dictation-and-links`,
#5997), and plain text that screen readers can read (`screen-reader-labels`, #6000).

Nothing that reached main after this plan was built touches dictation, and none of the round's other plans does either.
The rebase had no conflicts.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs. Four more reviewers checked how the five plans
and the recent changes on main work together. The first of them didn't read everything it was meant to, so three others
covered the rest. They found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
the passing ones. The runs that show the new tests failing without the fix were not repeated. One small thing differs:
the count of entries in the intro to TODO.md's Immediate section was already gone from main, so this PR no longer
removes it.

#### Leftover

Both are open points in the executor's report.

- **Text that you start composing and give up between Farhelm's three checks, for example during the upload, doesn't
  hold Enter back.** I left it for the executor's reason: the plan covers only the three checks, and once you have given
  the text up, nothing is left for Enter to submit.
- **The user docs page on working in a session doesn't mention composed text, or the time between Send and the upload.**
  I left it because code changes may not edit those pages. The next docs refresh should pick it up.

#### Checks

Checks run now, on Linux, on the round's five plans together. The code that landed is the same as in commit f70b15ad.
The commits on main have other IDs. The library suites ran just before the landing's two fixes, on commit 45d0da19. The
app's code there is identical: the fixes changed one entry in the rule history and the setup check of one reference
picture. The lint and the reference pictures ran on the landed version.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 5006 passed in all (runs 2aaf8c43-ec3c-43d5-bc93-a3a4a37fae40 and a9cde7e1-a636-404f-b8d6-26ece3b525dd).
  The 4 other tests in the suite are ignored by design.
- The tests of Farhelm's changes to the GUI library,
  `cargo test --locked --manifest-path vendor/gpui-pre/Cargo.toml --features test-support --test native_key_metadata --test driver_record --test hitbox_occlusion --test reduce_motion`,
  on a boat sandbox: 9 passed (run b7f1d5e8-b765-4528-99a0-a0449670ae4e). The patch file for this round's change to that
  library matches the checked-in code.
- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2567 passed (run f6a9b4ff-a873-474e-ae39-4ffcbed81301). The 13 others are ignored by design.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py`, which compares every scene of the app with its reference picture: all match
  (run 1eb699cc-dd57-4a5c-8f55-ff5a2f34ba35). An earlier run of some of the scenes (run
  edbd34fd-908b-4342-bd95-e713d2338258) failed only on the setup check described in the notes for
  `screen-reader-labels`, before the landing corrected it.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py` and
  `python3 -B scripts/test-gui-agent.py` passed on the landed version.

Not a clean pass: `dprint check` on the changed Markdown files reports only an older entry in the archive of triage
decisions. That file's older records are not edited, so it was left alone.

Skipped:

- The helm library suite, the end-to-end tests, the smoke test that drives the real app, and the installer and
  provisioning tests, because this round changes only the desktop app and its copy of the GUI library.
- A Mac and a real screen reader. The landing has neither.
- On-demand CI. Landing does not require it.
