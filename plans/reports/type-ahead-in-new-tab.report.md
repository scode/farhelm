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

### Landing

This was the only plan in this landing. I fixed which tab Farhelm comes back to in three cases, described below. While
the plan was being built, main gained an operation that will later replace an agent in place
([#7610](https://github.com/scode/farhelm/pull/7610/changes),
[#7612](https://github.com/scode/farhelm/pull/7612/changes),
[#7613](https://github.com/scode/farhelm/pull/7613/changes),
[#7620](https://github.com/scode/farhelm/pull/7620/changes)), the fix that keeps Restart away from other terminals
([#7633](https://github.com/scode/farhelm/pull/7633/changes)) and queue updates. The code changes are all on the host
side. Nothing in the app or the command line tool uses the new Replace yet, so none of this changes how early typing
behaves today. The only text conflict was between two finished entries in the TODO. Both are gone.

I had the plan reviewed again in full, because Stop, Delete and Replace now also decide whether waiting typing is thrown
away. Four fresh reviewers split the specs between them and looked for bugs, and another looked for conflicts with main.
I also read the code, tests and spec changes myself. The reviewers found cases where Farhelm came back to the wrong tab
after you opened another session and returned. None of this sent waiting typing to the wrong place, but the next keys
you typed could have gone to a tab you didn't expect. All of it came in with this plan, and I fixed it before landing:

- You came back to a session whose shell tab couldn't connect, so Farhelm showed the agent instead. You clicked **+**,
  the open failed and you pressed **Dismiss**. Farhelm then forgot the shell. Now it tries that shell again the next
  time you come back.
- You clicked **+** and the shell tab you came from closed before the new one appeared. If you left the session then,
  Farhelm still remembered the closed tab and came back to the agent. It now comes back to the nearest tab on the left,
  as Dismiss would, or to the agent if there is none.
- A new tab appeared, but Farhelm discarded what you had typed for it. You clicked **+** again and this time the open
  failed. If you then left the session without pressing **Dismiss**, Farhelm came back to the first new tab, although
  Dismiss would have taken you to the tab you started from. It now comes back to the tab you started from.

Each fix has a test that fails without it. Two fresh reviewers checked the first two fixes and found the third case.
Another checked that fix and found nothing. I also added test references to five rules and made one rule's summary
clearer.

Two things to know for later:

- Once the app's Replace keeps your tabs open (milestone 6 of `efforts/replace-agent-in-place.md`), it should stop
  discarding what you typed in a tab that's still opening. Today's Replace ends the tabs, so discarding is right for
  now. The brief's list of rules to change doesn't mention this yet. I left it alone because changing the direction of
  an effort is yours to decide. If you agree, ask for it to be added to the brief when you review this plan.
- The executor left the session list guide for the next docs refresh. It should say that early typing clears a blocked
  mark when it's delivered. I left it too, because code plans don't edit those pages.

Checks for the landing:

- I ran the slow builds and tests on a rented Linux machine (x86-64), because they're slow here.
- On the version that landed I ran all unit tests of the desktop app (`cargo nextest run -p farhelm-gui --lib`). All
  8,583 passed (run `ae6b8540-5abc-4ab8-b3a0-d47dda5b42d4`).
- Before the fixes, the whole suite passed on the rebased plan, 8,580 tests (run
  `ed236985-f20e-4431-96ed-c5b5e770f21f`).
- The three new tests cover the fixes. All three fail without any of the fixes (run
  `d757c525-adb7-489e-a3f4-55142d880661`), and the third alone fails without the third fix (run
  `cb926f02-8737-4253-ba67-0b05a74a9f9c`).
- The end-to-end check of the real app (`scripts/gui-e2e-smoke.py`) passed 48 steps with the fixes in (run
  `4fabb10b-aa5f-4435-892e-e3c032ab4aeb`). It skipped the system paste step, because an app on a Linux machine without a
  screen can't own the clipboard.
- The screenshot comparison (`scripts/check-gui-goldens.py`) matched on the version with the first two fixes (run
  `5dd38971-05ed-46e5-bb47-e15b02ae9184`). I didn't repeat it for the third, which doesn't change how anything is drawn.
- Clippy passes for the desktop app and the helm on the version that landed. So do the formatting, whitespace,
  changelog, TODO, test delay, instruction and spec checks. The spec check gives 380 warnings and no errors. The report
  calls all 380 existing, but one comes from this plan, for a date in a rule. I left it because the date says when you
  accepted that typing can keep waiting silently behind another tab.
- I relied on the executor's run with a real Bash shell. The fixes don't touch how typing reaches the shell. I skipped
  macOS, which the executor also didn't try, and the supervisor's tests, since nothing there changed.
