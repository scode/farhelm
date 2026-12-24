# The test that a reboot never hides a launch failure cannot catch the ordering bug it names

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If an agent never started and the machine then reboots, the session must show the launch error, not "interrupted", and
it does. The end-to-end test says it catches the reboot step running before the launch error is checked. With that
mistake the session would still end up showing the error, so the test would pass.

## Details

Bucket: `other`. A test whose stated reason is outdated; no product defect.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-3/f9`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/launch_sentinel_error_status.rs:182`.

The docstring of `a_reboot_never_interrupts_a_row_a_sentinel_already_claims_as_error`
(`launch_sentinel_error_status.rs`, above line 182) says that converting to Interrupted first and checking sentinels
after leaves the row 'already terminal and immune to reclassification', and that this is 'exactly the bug this test
exists to catch'. That is no longer how the code behaves. If the reboot branch of `reload_sessions` passed no overrides
to `record_boot` (`crates/farhelm-supervisor/src/service/core.rs:7161-7207`), the row would become Interrupted, but the
row loop later in the same reload reads the sentinel for every outcome `sentinel_could_still_apply` accepts, which
includes Interrupted (`service/launch_artifacts.rs:276-302`), and proposes SentinelError. The store accepts that from
Interrupted, as its unit test `a_sentinel_reclassifies_a_row_already_recorded_as_inferred_exited_or_interrupted`
(`store.rs`, around line 12566) asserts. The test ends every terminal host first, so the unreadable-host exit from that
loop does not apply. It reads the status only after the reload, and asserts only that it is Error. The test also relies
on the stored row still being Running at the reboot and does not check it.

Effect: small. The end state the test asserts is the right one, and it would still fail if both steps lost the error.
The store half of the ordering is unit-tested (`record_boot_prefers_a_sentinel_override_over_interrupting_that_row` and
`record_boot_override_wins_from_every_non_terminal_state`). What nothing found here checks is that the reload hands the
overrides to that transaction. No user-visible harm from losing that was established: a crash between the two steps
would leave the row Interrupted until the next startup reads the sentinel, which is still on disk. The docs on
`record_boot` (`store.rs`, '`sentinel_overrides`') and the comment in `reload_sessions` (`core.rs`, before `load_all`)
make the same outdated claim that Interrupted can never be reclassified.

Verify: follow a Running row with a sentinel through `reload_sessions` with an empty override map.

Fix: state in the docstring what the test does establish (the final status after a reboot) and correct the two comments;
if the atomic ordering is still wanted, check it at the reload with the existing fault point between overrides and
conversion. All from source; nothing was run.

Reviewer's suggested bucket: other, low end: a test whose stated reason is outdated, no product defect.

Confidence: confirmed.

Possible cover: none known.
