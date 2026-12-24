# The test that one update waits at a time passes even if the automatic check installs over it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises not to install another version in the background while one is waiting for a restart. The test named for
that promise would stay green if the app broke it.

## Details

Bucket: `other`. Test only; the shipped decision is correct today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-3/f4`. Source and contract analysis only, unless the text says otherwise.

Location: `crates/farhelm-desktop/src/updater.rs:3775`

`one_update_waits_at_a_time_unless_the_user_asks` (`crates/farhelm-desktop/src/updater.rs`, line 3775) is named by
R-03PZA and R-A2W40. Its docstring says 'the automatic check refreshes metadata but installs nothing, while a check the
user asks for still installs'. After the automatic wake it asserts only probes == 1. It then runs a user check and
asserts the whole install list equals ["1.2.0"]. If the automatic run had wrongly installed 1.2.0, the fake installer
would have set Installed to 1.2.0, the user's check would find nothing newer and install nothing, and the list would
still be exactly ["1.2.0"]. So neither half of the claim is established: the assertion cannot tell which run installed.

Partial cover: `waiting_updates_keep_the_daily_metadata_schedule` (same file, line 4175) ends with installs empty for
automatic runs over a waiting 1.1.0 with 1.2.0 offered, so the hold-back itself would be caught there. The user's
exception has no other test that isolates it from an automatic install.

Verify: trace the rig's fake installer (`updater.rs:2494-2507`) through a `run_check` with `automatic_should_wait`
removed.

Fix: assert installs is empty between the two wakes.

Confidence: confirmed from source.
