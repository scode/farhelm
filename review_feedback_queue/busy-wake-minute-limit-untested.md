# No test covers a launch on a busy sleeping host giving up after a minute or following another Resume

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Launching on a sleeping host that something else is using should keep trying for at most a minute, and should go ahead
if the host wakes up meanwhile. The code does this today, but no test would notice if it retried forever or ignored the
host waking.

## Details

Bucket: `other`. Test gap only; no product defect was found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-launch-2/f1`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/launcher/wake_tests.rs:801`

R-6J06Y (CONTRACT/tensorlake-hosts.md) promises both, and R-4EK5D (launcher/launch/INTERNALS.md) repeats the minute.
Both cite a_busy_wake_retries_then_fails_on_a_new_suspension (wake_tests.rs:801) as enforcement. That test sends one
busy refusal, sees one retry, accepts it, then suspends the host again. The only other test sending
HelmMarker::HostBusy, the_launchers_resume_carries_one_tag_per_wake (wake_tests.rs:1058), ends its wake with a plain
refusal after one retry. The busy timeout text (launcher/launch/wake_state.rs:251) appears in no test, and the one unit
test in wake_state.rs covers only the suspension comparison.
a_folder_wake_releases_the_draft_after_the_connection_deadline covers the minute only after an accepted Resume. So a
change that refunds the budget on a busy reply (wake_state.rs replied: budget.resume(now, !busy)) would retry endlessly
and pass. R-6J06Y's other cited test is a_wake_uses_the_fresh_connection_and_the_unsuffixed_host_name, which sends no
busy refusal.

Verify: search crates/gui for HostBusy and for 'stayed busy for'.

Fix: one test that answers every retry busy until 60 seconds pass and expects the busy words and no further Resume, and
one that pushes a connected host after a busy refusal and expects one create.

Confidence: confirmed from source; no test was run.

Possible cover: none known.
