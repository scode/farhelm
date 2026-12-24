# Checking for updates by hand while an install is running postpones the automatic retry by a day

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

While another install or uninstall runs, Farhelm's automatic update check is meant to keep retrying every minute until
it gets through. If the user presses Check for updates while it is still busy, they are told to try again in a moment,
and the quiet retry is dropped: the next automatic check comes only 24 hours later.

## Details

Bucket: `other`. The update is delayed by at most a day, or until a restart, and the user was told to try again.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `desktop-3/f2`, `desktop-2/l5`. Source and contract analysis only, unless the
text says otherwise.

Coverage check when recorded: R-T6ZEB counts a day 'since its last check', which a user's check literally is. It does
not mention a busy check, and R-ZM85R promises that the retry goes on 'for as long as the lock stays busy'.

Location: `crates/farhelm-desktop/src/updater.rs:964`

`Engine::run_check` stamps `last_check` = now at the start of every run, the user's included
(`crates/farhelm-desktop/src/updater.rs:951`), and resets it to None only when
`automatic && matches!(outcome, CheckResult::Busy(_))` (`updater.rs:964-968`). `automatic` is false for a run the user
started. So: an automatic run ends Busy (`last_check` None, due at the next tick); the user checks while the lock is
still held; that run ends Busy too, and `last_check` stays at now. `automatic_due` (`updater.rs:923-934`) then answers
false for `CHECK_INTERVAL`, 24 h. `SHARED/updater-installer.md` R-ZM85R: 'Automatic checks keep retrying quietly for as
long as the lock stays busy'. A run stopped by a busy lock returns before /latest is asked, so nothing was learned that
could justify starting the daily interval again.

Verify: read those lines. `a_busy_or_changed_installation_is_retried_quietly` (`updater.rs:2769` on) never does an
automatic wake after a user's busy run, so no test covers this.

Fix: on Busy, leave the automatic schedule as it was before the run (restore the previous `last_check`, or None),
whoever started it.

R-ZM85R also says that a busy automatic check 'runs again at the next one-minute tick instead of the next day', and
R-SKPW1 says the same. A literal reading of R-T6ZEB, which counts a day since the last check, points the other way.

Confidence: confirmed from source.

Possible cover: R-ZM85R gives the automatic retry only for automatic checks and does not discuss a user's check in
between; no text accepts the loss.
