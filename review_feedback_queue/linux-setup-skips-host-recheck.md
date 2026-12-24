# A confirmed setup or Update of a Linux host never rechecks the home folder or processor it was planned for

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm inspects a host, shows what it will install and where, and waits for the user. If the address leads to a
different machine by the time the user confirms, a Mac is checked again and refused, but a Linux host gets the old plan.
Farhelm can then create folders under the wrong home path or install a program for the wrong processor, and the run
fails only after 30 seconds of waiting to connect.

## Details

Bucket: `other`. The change must fall between planning and confirming, no supervisor may answer, and a new plan repairs
it. The run can write to a machine the user did not inspect and replace a stopped installation there, but no loss of
data was established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-3/f4`, `helm-provisioning-1/f2`, `helm-provisioning-2/l4`.
Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: `R-4G4QQ` and `R-CAMDZ` describe the recheck for Macs only. `R-1NQV8` and `R-FPR86` name
no platform, so either the code or the wording is wrong; no text accepts the Linux gap.

Location: `crates/farhelm-helm/src/provisioning/service.rs:3398`

No executor step notices the change. In revalidate, the Absent arms of Add and Update call backend.inspect and
`matches_mac_reach` only when the plan's architecture is macOS; on Linux they return Execute after a probe that found no
supervisor. The steps then use the frozen plan: `ensure_directories` runs install -d on the frozen absolute paths
(`crates/farhelm-helm/src/provisioning/backend.rs:3235-3290`); `upload_source` and `install_uploaded_source` verify only
the payload's own SHA-256 and mode (`backend.rs:1622-1765`); `WriteUnit` writes the frozen content to the frozen path;
`enable_now` and restart are systemctl calls on a `Type=simple` unit (`backend.rs:3380-3454`,
`crates/farhelm-helm/src/units.rs:624`), whose start succeeds without waiting for the program to run.
`attach_supervisor` is the first step that depends on the program working, and reports only 'timed out'. A changed home
fails earlier only if the old path cannot be created there. When a supervisor answers an Update's recheck, native facts
are not compared on either OS, but the recorded identity is.

Why wrong: R-FPR86 says consuming the id 'revalidates the host and registry facts the plan relied on before the run
executes its planned actions', and R-1NQV8 says 'A changed native target, home or launchd user fails revalidation; a new
plan with those facts is needed', with no limit to Macs. R-1NQV8's only named test covers a Mac, so the rule reads wider
than what enforces it.

Verify: by source, or extend `confirmed_mac_provisioning_refuses_a_new_app_or_changed_target` with a Linux reach whose
architecture or home changes after planning.

Fix: inspect again in both Absent arms on every OS and compare architecture, home and service folder; otherwise narrow
R-1NQV8 to Macs.

Confidence: confirmed by source for the missing check; the systemctl behaviour is general systemd knowledge, not
verified here.

Possible cover: R-4G4QQ states the recheck for Macs only.

Further points from two other reviewers:

- `crates/farhelm-helm/src/provisioning/plan.rs`'s field comment ("Mac Setup and Update revalidate it") shows the code
  meant Mac only. The frozen facts are `ProvisioningPlan.host_arch` and `host_home`. Whether the rules were meant to
  cover Linux is the open spec question.
- `crates/farhelm-helm/src/provisioning/installation.rs:51-121` dispatches the actions with no comparison.
- A possible route is an SSH alias or DNS name repointed while the setup dialog is open. The likely result is a failed
  step, because another user's home cannot be written or a program for the wrong architecture will not start. On a
  machine with the same user name and architecture it is an install the user did not inspect. SSH's own host key check
  may stop the connection first.
