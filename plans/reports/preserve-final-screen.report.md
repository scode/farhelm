## What this was about

If an agent crashed with its full-screen interface still showing, making the terminal smaller could permanently cut off
the error message. Widening the window didn't help. The agent was gone and couldn't redraw.

The triage decision was to keep the whole screen at its original size. You can now shrink the window, increase the text
size or reopen the session in a smaller pane and scroll to the parts that don't fit. Widening it again reveals the
original columns.

## Things you should know

Use the wheel or Shift+PageUp/PageDown to scroll vertically, including into earlier terminal history. Scroll sideways
with a horizontal gesture, Shift+wheel or the Left and Right arrows. Selection and links follow the view.

This applies while the host is up, subject to the usual recovery limits if the supervisor restarts. Running programs and
programs that returned to the ordinary screen before exiting still resize as usual.

Restart still discards the final screen. If you resized the pane after the crash, Restart or a new tab can initially
wrap output at the old width until you attach. Both use the terminal's dimensions at launch, and those now stay put.

The PR bumps the helm–supervisor protocol to 125. An older supervisor could lose the frame and an older viewer couldn't
scroll across it. The wire fields, terminal host protocol and saved formats are unchanged.

## Open questions and possible follow-ups

No outstanding decisions. I left a note about scrolling and initial sizing for the next docs refresh because code PRs
leave the user guide to that flow.

## PRs

- [#6953](https://github.com/scode/farhelm/pull/6953/changes) keeps the last full-screen terminal display after exit.

## Checks run, reused and skipped

I ran both runtime checks through `python3 scripts/record-test-run.py` on Linux x86-64. Neither reported runtime skips.

- `cargo nextest run --locked` with four slots and no retries covered the attached terminal, host resize and recovery,
  grid streaming, grid model and protocol version. All 494 passed at `59e5511c` (3a186b9f-8c8a-440d-820b-262a646a57ff).
  After the review fixes all 496 passed at `650ae0ef` (db4a89dd-0063-4d36-8192-5d261c9505aa).
- `python3 scripts/check-gui-goldens.py --scene 'terminal-*'` passed at `ed71c88c`
  (71d4bd27-0c6d-4323-9e56-70e5d92dfd4d) to check for unintended rendering changes.

I reused the 496-test run and screenshot comparisons through `e61c598a`. Only comments, documentation and bookkeeping
changed afterward. The focused tests exercise resizing, reattaching and recovery directly, so I skipped the full
workspace suite and a manual crash on macOS.

Rust formatting, test sleep checks, changelog formatting, agent instructions and `git diff --check` passed.
`python3 -B scripts/spec-for check` reported 0 errors and 383 warnings. After formatting two specs, dprint passed on the
checked Markdown outside the archive. I left pre-existing formatting differences in frozen archive entries alone.

## Review gate

Opus High found that a surviving child process could restore the ordinary screen after exit and leave it at the wrong
size. The supervisor now applies the deferred resize in that case. I added tests for deferred resizing and recovery. The
reviewer verified the fixes and withdrew the concern about initial sizing on Restart. I corrected two comments and
clarified the redraw rule afterward. No in-app wording changed, so I skipped the wording review.

Spec review deferred to landing (#6855).
