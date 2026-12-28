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

### Landing

You can now reach the session list from a terminal and mark sessions without a mouse, and open Settings from the Mac
menu.

This landed together with the plan that narrows the warning about unfinished messages (#7151). Since this work was
built, main had gained the ten plans of the previous round (#7146 to #7150 and #7152 to #7159), the five plans before
those (#7122, #7125, #7128, #7129, #7130 and #7131) and planning text. An independent reviewer compared both plans with
each other and with all of that and found no conflict with this one. The only conflict in the text was in the TODO list,
where I removed only this plan's entry.

I fixed two problems with the shortcut (Command+B on Mac, Ctrl+Shift+B on Linux):

- It did nothing when the keyboard was on the sidebar's divider or on the version number at the top. After you resized
  the sidebar, for example, you couldn't get back to typing with it. It now works from everywhere in the sidebar.
- In a long list, it could stop scrolling before it reached the open session. The keyboard then stayed in the terminal,
  and the next M was typed into the program. This happened when you jumped back to a session past others that hadn't
  been drawn yet. When the open session was out of view, the list now jumps straight to it and also shows the session
  above it, so it usually ends up second from the top. Shift+Tab from there now goes to the session above it. Before, it
  could leave the list, because the list hadn't drawn that session yet.

I added a test for each, and the second one also covers Shift+Tab. The version number and the divider share the same
fix, but only the divider has a test. In a narrow Mac window the header with the version number is drawn in another
place, and nothing tested the shortcut there, because the test machines run Linux.

The executor had already had the whole change reviewed against the rules. Three independent reviewers together read all
of it again here and found these two problems. Four fresh reviewers then checked my fixes over three rounds. They found
the Shift+Tab problem, and that my first fix for it might not take effect in a window where nothing else was changing. I
fixed both, and the last one found nothing to fix.

The executor left these things, and none has a TODO entry:

- The website doesn't cover the new shortcuts and marking yet. Code plans leave those pages for the next docs refresh.
- The menu suggestions for About, Check for Updates and Help were outside this request.
- An internal description of which rows are drawn leaves out a focused row that has scrolled out of view. Changing that
  behavior would need a decision.

Two older problems of the same kind may remain. A reviewer found them by reading the code, and nobody has reproduced
them. Both need a window where nothing else is changing. On a host that asks before YOLO launches, Replace shows its
question in the session's row, and the lower part can stay out of view until something redraws the window. When you open
a host from the sidebar's attention list, moving to that host's row can wait for a redraw in the same way. I left both
because main already had them and this plan doesn't touch either place. Neither has a TODO entry, so they need one if
you want them fixed.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the terminal grid, the helm, the
supervisor, the protocol and the command line program with both plans in place. All 14,155 that ran passed
(`11faa427-9d6b-4ae9-97f4-d9b6ef2d1c96`). It skipped 34 tests that are marked to be run separately, mostly benchmarks
and helpers that other tests start.

After that I made the fixes in both PRs. They changed code only in the desktop interface. Its tests and the terminal
grid tests then ran again on the worker with the final code, and all 7,544 passed
(`f824e0eb-c95b-4dc3-a80c-faaa4b7fa41f`).

While I worked on the fixes to #7160, I ran the 1,868 tests for the session list, session panes, sidebar, main view and
menu actions three times on an x86-64 Linux machine, and all passed (`ed4c4b1e-06c7-4e1c-b349-53aed1721a57`,
`3d35631a-335f-487e-8519-3686d50e36d6` and `982ba955-7c44-4b80-ae9f-c26f1056e8c4`). I also took out four parts of those
fixes in turn, and a test failed each time (`2851acd4-77ca-4a95-8830-9ae3b786cd32`). The remaining part, for the header
of a narrow Mac window, has no test.

The command line and end-to-end tests that I selected passed (`3631e4c6-9ff0-4004-90de-ca879dc5b996`). They ran with my
first fixes in place. The later ones changed only the desktop interface, which these tests don't use, and rule text.

The first comparison of the reference screenshots failed on the four outdated Settings pictures (#7151), which I then
replaced. All 828 match on the final code (`383c652c-3e92-4f4a-aefd-b920197f5033`).

The Rust linter passed for the whole project on the final code. I allowed three style warnings that were already on
main: a type with one much larger case (`large_enum_variant`), a roundabout error check in a test (`err_expect`) and a
needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are unrelated to this work. They have no
TODO entry, so they need one if you want them fixed. The linter also printed a few older warnings about unused
dependencies and package details, which don't make it fail.

I skipped the remaining end-to-end tests and the installer tests because neither plan touches what they cover. I used no
live hosts and ran nothing on a Mac because this round's test machines run Linux.

The spec check reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO, instruction
and test delay checks passed. While I was testing, main gained only planning text and #7151, which is part of this
round.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm \
  -p farhelm-supervisor -p farhelm-proto -p farhelm --lib --bins
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib
cargo nextest run --locked -p farhelm-gui --lib -E 'test(session_pane::) | test(session_list::) |
  test(sidebar::) | test(desktop::) | test(main_view) | test(focus) | test(actions::)'
cargo nextest run --locked -p farhelm --bins --test spawn_cli --test e2e \
  -E 'not binary(e2e) | test(direct_agents::) | test(host_creates::) | test(host_tabs::)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
