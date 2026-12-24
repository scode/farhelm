# Tests for a busy or changed installation never check that the automatic retry happens

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a change made Farhelm wait a whole day after its own installer lost a race with another install or uninstall, instead
of a minute as promised, no test would notice, although two tests say they cover it. What Farhelm does today is correct;
only the tests are too weak.

## Details

Bucket: `other`. Test coverage only; the shipped arms are correct today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-3/f3`. Source and contract analysis only, unless the text says otherwise.

Location: `crates/farhelm-desktop/src/updater.rs:2769`

`SHARED/updater-installer.md` R-ZM85R (installer exit 74) and R-S32AJ (exit 75, 'treats like a busy lock') promise the
automatic retry at the next one-minute tick. Named tests in `crates/farhelm-desktop/src/updater.rs`:

- `a_busy_or_changed_installation_is_retried_quietly`: the docstring says an installer that finds the installation
  changed 'is treated the same', the retry included. The StateChanged half does one automatic wake, asserts Idle, then
  calls `check_now()` before the second wake, so the second run is the user's and no automatic retry is shown. Only the
  busy SNAPSHOT half proves the tick retry.
- `no_install_without_a_readable_complete_snapshot`: the docstring says 'an installer that finds the lock busy is
  retried quietly like a busy snapshot'; the InstallerBusy part does one wake and asserts Idle.

Both would still pass if those two arms of `check_and_install` returned any quiet result that leaves `last_check` set
(for example `CheckResult::Withdrawn`, or Success(Idle)). Neither test covers an automatic tick after a user's busy
check, a case the shipped code gets wrong (the user's check cancels the pending retry).

Also, in `every_early_stop_still_reads_advisories_and_an_unreadable_record_is_shown` the rig has Installed 1.1.0 and
latest 1.1.0, so its 'nothing installed' assertion holds even without the early stop; for the unreadable record case no
other test in this file checks it with a newer release available.

Verify: read the three tests.

Fix: after the quiet StateChanged and InstallerBusy runs, swap in a working installer, wake again without advancing the
clock and without `check_now`, and assert that it installed; give the early-stop cases a newer latest release.

Confidence: confirmed from source.
