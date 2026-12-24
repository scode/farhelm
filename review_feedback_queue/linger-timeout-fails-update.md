# When the optional start-at-boot command hangs, setup or Update fails instead of continuing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Letting the supervisor start at boot is optional. If the host refuses, Farhelm says so and carries on. If the command
that asks for it hangs instead, the whole setup or Update stops there: the new version is on the disk, but the old
supervisor keeps running.

## Details

Bucket: `other`. Rare, and nothing is lost. The host stays on its old version until the command answers.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-1/f5`, `helm-provisioning-6/l2`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: Triage may weigh FILTER.md 'Harm whose route is not established in shipped code': nobody
has shown `loginctl` staying silent for more than 30 seconds. `R-23V6X` covers a step that needs privileges, not one
that never answers.

Location: `crates/farhelm-helm/src/provisioning/backend.rs:3408`

A timeout never becomes an exit status. `capture_child_with_status` returns Err on its deadline
(`backend.rs:2433-2437`), `run_shell` passes it on with ?, and `enable_linger` applies ? again (about `backend.rs:3408`)
before `linger_failure_outcome` is asked. So only an exit status can degrade the step. In an Update the step runs before
the restart. `linger_failure_outcome`'s own doc gives the reason any failure of the command itself should degrade:
otherwise it 'would fail every Update of that host, leaving it on the old version with the new files already installed'.
Its test covers exit statuses only.

Route: Update or setup of a Linux host whose login manager does not answer within the 30 second step bound. loginctl may
give up by itself sooner (its D-Bus call has its own limit, not checked here), which leaves only slower hangs.

How to verify: run `enable_linger` with a launcher whose remote command sleeps past the bound; the result is Err, not
Degraded.

Fix: bound loginctl on the host with a shorter limit that yields an exit status, or degrade on a timeout and let the
next step find out whether the host is reachable.

Confidence: confirmed that a timeout is an error; how often loginctl really hangs that long is unknown.

Possible cover: R-23V6X covers steps that need privileges, not hangs.

Further points from a second reviewer:

- A nonzero exit other than 255 degrades the step; a timeout is fatal. In Update the step comes before the restart
  (`crates/farhelm-helm/src/provisioning/plan.rs:829-843`).
  `any_remote_linger_failure_degrades_instead_of_failing_the_run` covers exit statuses only.
- Missing premise: a real way for `loginctl` to stay silent past 30 seconds. From general knowledge, not source, its
  D-Bus calls normally give up after about 25 seconds and exit nonzero, which degrades correctly.
- On a timeout the helm cannot tell a hung command from a lost host, so failing may be deliberate. Whether a timed-out
  optional step should degrade is the maintainer's call.
