### What this was about

When the Mac installer or uninstaller couldn't lock files, its manual removal steps told people to delete both the app
and `~/.local/bin/farhelm`. That path can hold a wrapper or a link to another installation.

### Things you should know

All three messages now separate deleting the app from removing the command. They say to remove the command only if it
belongs to the installation being removed and to keep other links and wrappers. The warning about the background service
and the steps to reboot without reopening windows still come first.

### Open questions and possible follow-ups

One existing risk remains. If someone runs uninstall from a moved app and the home Applications folder doesn't support
locking, the message still names `~/Applications/Farhelm.app`. That might be another copy. Uninstall removes nothing in
this case, but following the manual instructions could delete the wrong app. A separate fix should name the selected app
instead. This plan explicitly preserved app paths and changed only the command advice.

### PRs

- [#7055](https://github.com/scode/farhelm/pull/7055/changes) corrects the three Mac lock messages and manual removal
  guide.

### Checks run, reused and skipped

- All four targeted tests passed on Linux with four slots and no retries both before and after the wording review (runs
  `abbe4ab4-ac8c-42a7-b149-cd80e4737977` and `e391a47f-3cf5-4655-bff2-6f5ee1f7760a`). They check the three messages,
  including a moved app's escaped path and the underlying error, and the separate older-version fallback.
  `cargo nextest run --locked -p farhelm -p farhelm-supervisor --lib --bin farhelm -E 'test(an_unsupported_volume_refusal) | test(an_unsupported_installation_lock) | test(a_refusal_keeps_its_causes) | test(an_update_below_the_floor)'`
- Formatting, whitespace, changelog, spec and test-delay checks passed. All were rerun for the final wording.
- Skipped native Mac installation and removal. These tests exercise the messages directly and no file operations
  changed.

### Review gate

Opus high found one changelog wording issue, corrected before submission. The whole-plan spec review passed at
`b6d5b38f374a` and flagged the moved-app risk above. The user-facing text review suggested naming the command by path
without mentioning a specific terminal app. That wording correction and the corresponding guide and test updates were
verified locally at `65e8c4aa11a9`.
