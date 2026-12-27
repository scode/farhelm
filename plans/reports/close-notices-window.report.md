### What this was about

Open-Source Notices had no keyboard shortcut to close its window. As requested, Escape now closes it on Mac and Linux,
and Cmd+W also closes it on Mac. Both leave the app, sessions and shell tabs open.

### Things you should know

The active window decides what the key does. When the main window is in front, Cmd+W on Mac still acts on the session or
the selected shell tab. The Window menu is unchanged. You can reopen Notices and scroll immediately.

### Open questions and possible follow-ups

At the next website docs refresh, qualify the Keyboard shortcuts page's Cmd+W guidance as applying to the main window
and list the Notices shortcuts. Website docs are maintained separately and this plan excludes page edits.

### PRs

- [#7038](https://github.com/scode/farhelm/pull/7038/changes) closes the active Notices window from the keyboard.

### Checks run, reused and skipped

- Ran the desktop selection on Linux through the test recorder with four slots and no retries. The baseline passed 83
  tests (run `096f898f-4e21-46d4-85c2-bb40ffd8d042`). All 85 passed at `1edd433219d5` (run
  `d1d4fdf9-bc14-4329-9a85-7bd024114895`), including two-window routing and holding Escape after closing from a Linux
  title button. A fresh Escape still reached the terminal.
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(notices) | test(the_mac_menu_is_the_old_apps) | test(closing_the_main_window)'`
- Checked formatting, whitespace, the changelog fragment, spec references and test delays because the change touches
  Rust tests, documentation and the contract. All passed. No checks were reused.
- The available worker runs Linux. Mac Cmd+W was reviewed in source and has a Mac test branch, but wasn't run on Mac.
  Skipped screenshots and broader suites because only keyboard dispatch changed.

### Review gate

Opus high found two test gaps and two wording issues. The PR now checks Linux title buttons and terminal input, updates
stale shortcut comments and describes the shortcut as an addition. No in-app wording changed, so the user-facing text
review did not apply. The whole-plan spec review was clean at `1edd433219d5` and flagged the docs follow-up above.

### Landing

Escape closes the active Open-Source Notices window on Mac and Linux. Cmd+W also closes it on Mac. In the main window,
the same keys keep their existing behavior.

This was the only plan in the round. Main gained the fix for an old Always update error after import and a change to the
Linux release runner. The import fix and this shortcut change removed neighboring TODO entries. I kept both removals and
both decision history entries. Neither change affected keyboard handling.

The independent interaction and full spec reviews found no issues. The executor left the shortcut guide update for the
next website refresh because this plan excludes website edits.

I reused the 85 passing Linux tests at `1edd433219d5` (run `d1d4fdf9-bc14-4329-9a85-7bd024114895`, command above). The
rebase preserved the window code, key bindings and tests. I checked the Mac Cmd+W route in source. The available worker
runs Linux, so the native Mac shortcut remains untested. I skipped screenshots and the full suite because the change
affects only keyboard handling.

Formatting, instructions, whitespace, changelog and test delay checks passed. The spec check reported 374 warnings and
no errors.

```sh
python3 -B scripts/spec-for check
python3 scripts/check-agents-md.py
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
git diff --check <base> <tip>
dprint check <changed-Markdown>
rustfmt --edition 2024 --config skip_children=true --check <changed-Rust>
```
