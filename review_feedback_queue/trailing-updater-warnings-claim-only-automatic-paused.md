# Updater warnings say only automatic updates are paused or disabled when all self-updates are blocked

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

When an earlier install/uninstall was interrupted, the installation record cannot be read, or update verification fails,
the version readout and error message say "automatic updates are paused" or "automatic updates are disabled", even
though manual "Check for updates" installs are also blocked and the user's automatic-updates setting was not turned off.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Updater warnings claim only automatic updates are paused/disabled when all self-updates are blocked

Reviewer record `copy-settings-and-chrome/f1` (finding, log line 1); location:
`crates/farhelm-desktop/src/updater.rs:563`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

In `crates/farhelm-desktop/src/updater.rs` at commit `6add9ae0fa3031f713300ec3e064f2615a818e5d`, four strings were
rewritten from "Farhelm does not update itself" / "it cannot update itself" to mention only automatic updates:

- `crates/farhelm-desktop/src/updater.rs:563` (`Interrupted::Install`):
  `"A previous Farhelm install didn't finish, so automatic updates are paused. ..."`
- `crates/farhelm-desktop/src/updater.rs:569` (`Interrupted::Uninstall`):
  `"A previous Farhelm uninstall didn't finish, so automatic updates are paused. ..."`
- `crates/farhelm-desktop/src/updater.rs:586` (`ReinstallReason::Verification`):
  `"Farhelm can no longer verify updates, so automatic updates are disabled. ..."`
- `crates/farhelm-desktop/src/updater.rs:1084` (`snapshot.record_problem`):
  `"couldn't read the Farhelm installation, so automatic updates are paused: {problem}"`

In all four states, `Engine::run_check` blocks all installs (automatic and on-demand alike), and none of them toggles
`install_updates_automatically`. This also conflicts with `CONTRACT/app-updates.md` `R-D93D2` ("Nothing is installed,
automatically or on demand. The hover says that Farhelm does not update itself until the install is finished...") and
`R-VJ0SC` ("Since the app then cannot update itself, its version readout carries a warning saying that this Farhelm can
no longer verify its updates and must be reinstalled with the installer.").

How to verify: Inspect `readout()` (lines 560-590) and `Engine::run_check()` (lines 1080-1120) in
`crates/farhelm-desktop/src/updater.rs` against `CONTRACT/app-updates.md` `R-D93D2` and `R-VJ0SC`.

Fix: Say "updates are paused" / "Farhelm can't update itself" (not "automatic updates are paused/disabled") in those
four messages and update their corresponding unit test assertions.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-settings-and-chrome/f1` (finding), group `copy-settings-and-chrome`, findings log line 1
