# Type while a terminal tab opens

## What this was about

Click **+** beside an agent and type `pwd` and Enter straight away. Farhelm used to discard the keystrokes. It now holds
them in memory for that shell alone and sends them in order when the terminal first accepts input. The opening tab says
you can type. You see the characters when the shell echoes them.

## Things you should know

Switching tabs in the same session leaves the command waiting. It can run in the background without moving focus. You
can come back and keep typing. Opening another session discards it. Closing the new tab or pressing **Dismiss** also
discards it, even if the host refuses the close. Dismiss leaves the shell alone.

The maintainer chose no time limit after the host confirms the open. A slow shell can run a command much later. If the
shell exits before the tab appears, input can wait silently behind another tab until you leave the session or otherwise
cancel it. Without confirmation within 20 seconds Farhelm discards the input. Delivery counts as attention and can clear
a blocked mark or suppress an alert that started after you typed, even in another app.

A single-line paste keeps its place. Multiline pastes, files, images, Paste via file upload, more than about 1,000 bytes
or an unfinished paste at delivery discard everything waiting. That keeps Enter from running a partial command. If the
connection breaks during delivery the shell may get only the beginning. Farhelm never resends it. Existing tabs and
reconnects still drop typing while connecting.

Farhelm discards the input if one of its own questions is open at delivery, even about another session. Starting Stop,
Delete or Replace here also discards it, including queued work. With confirmations skipped, Stop and suspend counts
before it checks for activity. Replace with… counts an accepted Launch even while waiting for a setting. Cancelling
later doesn't restore the typing. Restart and plain Suspend leave it alone. An agent's approval card and actions
requested by agents don't trigger these safeguards. The window can't always tell when those actions start.

If the open or first connection fails, or Farhelm can't safely identify the destination, it sends nothing. After a
discard the opening tab stops taking keys. **Input discarded** can appear even if the shell opened. Choose the actual
shell tab and type again. There is no saved draft. Out of sight, a banner per affected tab names the session without
showing the input and stays until dismissed. Closing or dismissing the tab, a window reset, another window taking over
and Quit discard silently.

## Open questions and possible follow-ups

The session list guide should mention that early typing clears a blocked mark on delivery. I left that for the docs
refresh because code plans leave those pages to the docs writer.

## PRs

- [#7629](https://github.com/scode/farhelm/pull/7629/changes) Share terminal key and text handling.
- [#7632](https://github.com/scode/farhelm/pull/7632/changes) Hold typing until the new shell can receive it.

## Checks run, reused and skipped

Runtime checks used the test recorder on Ubuntu 24.04 x86_64.

- `cargo nextest run --locked -p farhelm-gui --lib -E …` passed all 812 selected tests on `9745d219` (empty child
  `b1583416`, run `2e3d6e6a-136b-465f-a6af-dd990951cd38`). This covered terminal handover, focus, clipboard ordering,
  questions, session actions, launcher and notice regressions. Earlier runs caught an incorrect accessibility role after
  discard and fixture problems with message timing, reply order and teardown. Narrow reruns passed after fixes.
- Rustfmt, dprint and `git diff --check` passed on the changed files. Test sleep, TODO and changelog checks passed.
  `scripts/spec-for check` found no errors and 380 existing warnings.
- Reused the disposable `scripts/gui-agent.py` Bash check on `8aca45b1` (`57d74fa5-5888-465e-aab4-83bfa9ead162`).
  Immediate Enter ran the command once, including after switching tabs. I saw one echo and Tab completion worked. The
  agent screen stayed unchanged. With those binaries, `scripts/gui-e2e-smoke.py --no-build` passed 48 steps
  (`2b5066ac-216d-4bf7-9402-db59e2cdcc4b`). Headless Linux lacked clipboard ownership so it skipped the system paste
  step. Later fixes concerned cancellation, focus return, disappearing tabs and wording. They left the successful Bash
  handover intact.
- Reused `scripts/check-gui-goldens.py` on `a7d59fff` (empty child `ded3e4be`, `eaa0123d-9db7-4ba4-a0a5-f9a580dbc780`).
  All matched and the later edits affect states outside those scenes. Reused
  `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` on `7e34ae89` since only wording, its choice by
  the existing discard condition and expected strings changed.
- Skipped unrelated workspace suites and CI because the change is confined to desktop input and UI state. The helm edit
  is a comment. Native macOS input wasn't exercised on the Linux worker.

## Review gate

Both PRs passed fresh Opus High review after fixes. The whole stack had four independent spec reviewers, then fresh
delta reviews through `7e34ae89`. Fixes covered tab selection when a shell disappears, Replace while saving settings,
when to report a close and where Enter goes after an approval card closes. Gemini 4 Neon High reviewed the wording
across both PRs. I took five suggestions, including distinguishing discarded input from a failed open and warning when
Dismiss throws away typing. I kept the invitation to type and separate sentences about what was lost and what still
works. I verified the wording changes locally.
