# Use the session list from the keyboard

## What this was about

When you're typing in a terminal, Tab goes to the program. You needed a mouse to reach the list from there and to mark
sessions for a group action. On Mac, Settings was missing from the application menu.

Press Command+B on Mac or Ctrl+Shift+B on Linux to focus the part of the current row that opens the session. M marks it.
Tab to another session's name and press M again to mark both. On Mac with Keyboard navigation off, use Option+Tab. The
same B shortcut takes you back to the original session with both marks intact. Command+comma and Farhelm → Settings… on
Mac open the same dialog as the gear.

## Things you should know

- Release M and press it again on the same button to unmark the session. M won't act on the row's menu button. If you've
  scrolled the focused button out of sight, the first M reveals it. Enter or Space opens the session and clears marks.
  Escape in the list clears marks too. Screen readers now get the marked state in the button description.
- The shortcut returns from Hosts to Sessions. If a filter or collapsed group hides the current session, focus lands on
  All without activating it. The filter and group stay as you left them.
- As agreed, Linux programs lose Ctrl+Shift+B. Plain Ctrl+B and ordinary Tab still reach the terminal. Farhelm reserves
  all three new shortcuts for itself. If you used one for Mac dictation, the trigger falls back to Right Option. An
  older settings export using one for dictation is refused on import. You can choose another trigger and export again
  before upgrading.

## Open questions and possible follow-ups

This addresses keyboard marking, getting out of a terminal and the Settings part of the Mac menu report. The existing
controls and Tab order worked once the keyboard could reach them. I found no reason for a new navigation mode. I
recommend finishing the separate folder and tunnel plans, then reassessing those results before scheduling more. The
other Mac menu suggestions (About, Check for Updates and Help) were outside this request.

The next website docs refresh should cover the shortcuts and marking. Code plans leave those pages alone. Review also
found that an offscreen row can stay available while it has focus, an existing exception to the internal description of
which rows are drawn. I left that separate wording issue for review because the plan preserves that behavior and
changing what assistive technology can reach would need a separate decision.

## PRs

- [#7160](https://github.com/scode/farhelm/pull/7160/changes) Use the session list from the keyboard and open Settings
  from the Mac menu.

## Checks run, reused and skipped

The recorder ran nextest on x86_64 Ubuntu with four slots and no retries. No runtime skips.

- At `ecaba8d70632`,
  `cargo nextest run --locked -p farhelm-gui --lib -E '<keyboard, menus, sidebar, marking, approvals, dictation and agent forms>'`
  passed all 238 selected tests (`2c3ac824-8126-492f-808c-c326b7d331c0`). The two composition and resize regressions
  also passed alone (`ac63fd4e-6dc0-4c7b-92eb-55565758bd8a`).
- Earlier GUI runs caught focus staying in the agent prompt (`1f75c476-c18b-4125-9f28-edfb7246d7e4`), a dropped gear
  click and a narrow-window test setup error (`4146b77b-5613-44a4-b74c-bc7742ae201c`), then the composition and resize
  failures (`1ebc5b65-7a5f-4c30-bdee-399caeda2dc7`). I kept the failed runs. The prompt rerun and expanded selection
  passed (`233f36ef-3b34-4e1e-9e4c-44ea2a71e71f`, `d643d2b1-d480-4411-a27a-3af5769d6247`), as did the gear and scrolling
  checks and their broader rerun (`6e9b9109-556b-49b6-a579-7ee682ba847a`, `15533fd6-983c-4b1f-86ff-4a5ac8fcf9ad`).
- Reused 11 passing tests from `467559444950` for unchanged voice validation, fallback, export and import.
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm --lib -E 'test(voice) | test(shortcuts_preserve_typing)'`
  (`3db674c7-8769-4e43-b1f7-b13a8a28661b`).
- `python3 scripts/check-gui-goldens.py --update` rendered 826 pictures at `31da81f3a3bc`
  (`6890de62-274b-4c40-8df8-98b13c195e7a`). Only the light and dark Keyboard shortcuts pictures changed. I inspected
  both and updated the references. Reused the passing full comparison without `--update` at `721ea3c1592e`
  (`3f178e8a-4e6f-4dd2-a1cf-e1d9438a273f`). Later fixes affect input and scrolling on a shortcut, leaving those scenes
  unchanged.
- `rustfmt --check`, `dprint check`, `git diff --check`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python -B scripts/check-test-sleeps.py` and
  `python3 -B scripts/spec-for check` passed. Review found no new problem in the spec warnings.
- Skipped the full workspace suite because the selected tests cover the changed paths. The worker runs Linux. The Mac
  menu and focus rules were exercised in the GUI harness. Native Mac input methods and VoiceOver were not tested on a
  Mac.

## Review outcome

Opus flagged a quick gear click while dismissing a menu, sideways scrolling in a very narrow window and gaps in the
tests. I fixed the click and scrolling and expanded coverage. The whole-stack spec review found that a screen reader
click could be ignored during text composition and that resizing while Hosts was open could leave the focused session
out of view. Both fixes passed independent delta review at `ecaba8d70632`.

Neon suggested shortening the M hint to “the focused session in the list”. I kept “when its open button has focus”
because the row's menu can also have focus and M does nothing there.
