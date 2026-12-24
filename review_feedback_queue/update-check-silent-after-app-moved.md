# After Farhelm.app is moved while running, Check for updates ends without a result or a reason

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the user drags Farhelm to another folder (say /Applications) while it is open, updates stop without a word. Asking
for a check by hand shows 'Checking…' and then goes back to normal with no result, so the user cannot tell that nothing
was checked.

## Details

Bucket: `other`. No data or process is at risk; the harm is a missing explanation.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-2/f2`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-MF6M5 says that a missing installation installs nothing. It does not cover staying
silent towards a check the user asked for.

Location: `crates/farhelm-desktop/src/updater.rs:1090`

The updater decides whether it may run only once, in `updater::start` (`updater.rs:379`) through `active_bundle` (204),
and keeps the paths it found then. After the move, the locked read finds no Farhelm.app at \~/Applications and returns
`Snapshot::default()`, which has neither a record nor a problem
(`crates/farhelm-supervisor/src/installation/mod.rs:650-652`). `check_and_install` then logs 'no installation at the
app's place' and returns Success(Idle) before any /latest request (`updater.rs:1078-1095`). `run_check` turns a joined
Success(Idle) into no outcome at all (`updater.rs:1009-1012`), relying on the update marker to speak, which holds only
after an install. Success also clears a retained automatic failure (`updater.rs:995-998`) although nothing was checked,
and the daily check repeats this silently.

Route: open Farhelm from \~/Applications, move the app in Finder, then use the version readout, Settings -> App, the ?
menu or the local host's Update. The same branch is reached when Farhelm.app is there but holds no ownership record.

Why it is wrong: the spec of the test `an_on_demand_check_ends_visibly` (`updater.rs:3805-3809`) is that a check the
user asked for ends up to date, failed with a reason, or in a finished install; this ends in none. R-M0TFZ describes Up
to date and Check failed as the results of a check. R-MF6M5 says only that a missing installation installs nothing, and
its own reasoning rejects stopping every update 'without a word' (for an unreadable record).

Tests: `every_early_stop_still_reads_advisories_and_an_unreadable_record_is_shown` (`updater.rs:2695-2737`) runs a
user's check over a 'no installation' case but asserts the resulting activity only for 'unreadable record' (2728), so
the silent ending passes unnoticed. `no_install_without_a_readable_complete_snapshot` (2824) checks this branch only for
an automatic wake. `an_on_demand_check_ends_visibly` (3809) does not reach it.

Fix: return a distinct result here. Keep it quiet for an unjoined automatic check, and give a user's check a reason such
as 'Farhelm is no longer in \~/Applications, so it can't update itself'. Do not let it clear a retained failure. Assert
the activity for every case in the loop at 2713.

Confidence: confirmed by source, not reproduced.

Possible cover: R-MF6M5 covers installing nothing, not the silence towards a user's check.
