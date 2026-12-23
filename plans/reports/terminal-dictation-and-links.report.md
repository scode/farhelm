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
