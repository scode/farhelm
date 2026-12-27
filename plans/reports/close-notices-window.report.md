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
