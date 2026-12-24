# Uninstall can stop one background supervisor, refuse on another, and say only that nothing was removed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, the desktop app can leave two background supervisors running, one per data folder. Uninstall can stop the
first, give up on the second, and say only that nothing was removed. It does not say that the first one's sessions have
lost their supervisor until Farhelm is opened again.

## Details

Bucket: `other`. Only the message is incomplete, and opening Farhelm brings the stopped supervisor back.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-2/l3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. The filter "Rare, self-correcting glitches and imprecise diagnostics" is close,
since only a message lacks detail, but a second supervisor that fails to stop is not one of the rare triggers it lists.

Location: `crates/farhelm/src/uninstall.rs:430`

`lock_and_recheck` calls `stop_app_supervisors`(...)? (`crates/farhelm/src/uninstall.rs:430`) and wraps only the later
`lock_supervisors` error in `after_stop` (431-433). `stop_app_supervisors` (536) keeps `stopped` in a local, so when the
loop has already stopped one supervisor and the next iteration fails (record unreadable, stop not confirmed,
StillRunning, StillExiting) the error is returned bare. R-TN1R7: 'A refusal after the supervisor stop says the
supervisor was stopped and that opening Farhelm starts it again.' Route: two live app records, one per directory
uninstall checks. The desktop app uses `XDG_STATE_HOME` when it has one (`crates/farhelm-desktop/src/bundle.rs:6-11`,
`default_state_dir`), so an app opened once from a shell with `XDG_STATE_HOME` set and once from Finder leaves one in
each, and uninstall from that shell plans both stops (the shipped test
`the_apps_own_supervisor_is_stopped_and_the_uninstall_proceeds` covers exactly that pair succeeding). The second then
has to fail to stop. Verify: no test covers a second stop failing. Fix: apply `after_stop` inside the loop once
`stopped` is true.

Reviewer's suggested bucket: other (rare, and only the message is wrong). Confidence: confirmed from source.
