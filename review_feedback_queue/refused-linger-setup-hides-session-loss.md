# Setup does not say that sessions on a host that refuses lingering can end when Farhelm disconnects

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Some machines do not let an account keep programs running after logout. When Farhelm sets up such a machine, it finishes
setup and says only that Farhelm there starts at login instead of at boot. It does not say that closing the app or
losing the connection can end the sessions on that machine, which is the thing Farhelm promises will not happen.

## Details

Bucket: `highest`. The setup text describes this exact refusal and omits that running agents end with the last login, so
the user can lose them without having agreed to it. Uncertain: the loss rests on systemd behavior that the project's own
script and old readme state but nobody observed here; without it this is high or lower.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-2/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-765KA in part ('General statements about product behavior describe ordinary operation'),
for the wording of the general promises only. R-QS055, R-CK9VV and R-23V6X cover the degraded step and when the units
start, not the session loss.

Location: `crates/farhelm-helm/src/provisioning/backend.rs:4115`.

`enable_linger` runs `loginctl --no-ask-password enable-linger` (`provisioning/backend.rs:3401-3430`). Any failure
except an SSH failure degrades the step (`linger_failure_outcome`, 4110-4126) with
`linger was refused; starts at login, not at boot` or `linger could not be enabled (...); starts at login, not at boot`.
The host's own words go only to the helm's log. The run still completes, with `starts at login, not at boot` as its
message (`provisioning/service.rs:3896-3918`; `provisioning/plan.rs:835`). The setup question says the same beforehand,
next to `The supervisor runs persistently under the systemd user manager` (`provisioning.rs:1280-1283`). The current
docs repeat it (website `add-a-remote-host.mdx:69`).

The supervisor is a user-level unit and, where the user manager is usable, each launch runs in its own user scope
(`crates/farhelm-supervisor/src/scope.rs`), so both depend on that user manager. The project has stated the consequence:
`docs/old_readme.md:80-83` says that without lingering `the unit then runs only while you are logged in`, and
`scripts/test-provision-centos.sh:365-368` says that systemd tears the user manager down when the last session ends.
That warning did not reach the current setup text, docs or spec.

R-CK9VV and R-QS055 describe only when the units start. R-X1JQC promises that sessions keep running, local and remote,
through closing the app, network loss and Mac sleep, with no exception for this case.

Tests: `conditional_linger_reports_both_outcomes` (`provisioning.rs:6695`) and
`any_remote_linger_failure_degrades_instead_of_failing_the_run` (13554) check the login-not-boot wording, so they fix
the incomplete message in place.

Verify: read the lines above; the session loss itself needs a disposable host with lingering refused. Fix: say in the
setup question, the degraded step and the docs that sessions on that host end when the last login does, name the command
an administrator can run, and add the exception to R-X1JQC.

Confidence: confirmed from source for the message and the missing warning; likely for the session loss, which rests on
systemd's behavior as the project's own script and old readme describe it, not observed here.

Spec search for any rule that accepts sessions ending at logout: the reviewer searched CONTRACT/ and every module
`CONTRACT.md` and `INTERNALS.md` for lingering, logout, login session, user manager, start at login or boot, survive and
keep running and read the rules that matched. No rule accepts it, and none mentions logout ending a session.

- Rules on refused lingering cover only the start of the units or the skipped step: R-QS055, R-CK9VV, R-23V6X, R-0WK6P
  (`provisioning/CONTRACT.md`) and R-4ABD7 (login-only setup is not enough for a prepared snapshot). R-CK9VV adds
  `Why: auto-start at boot is what the durability promises assume`, so the link to durability is seen for reboots only.
- Rules against it: R-5519D,
  `Terminals and agent processes outlive the supervisor process; only a host reboot takes sessions down`; R-RGH57,
  sessions depend on `exactly one thing staying up, their host`; R-X1JQC, whose only stated exception is the idle
  sandbox; R-Y06B7, supervisors `outlive clients and the helm: under systemd on remote Linux hosts`.
- Nearest to cover: R-765KA (`CONTRACT/global.md`), `General statements describe ordinary operation`, with
  `sessions survive updates and supervisor restarts` as its example. It could excuse the general promises for lacking a
  caveat. It does not accept the loss or excuse the setup text, which describes this exact refusal and leaves the
  consequence out.
- User docs: `add-a-remote-host.mdx:69` mentions only the start at login; the uninstall pages mention only that the
  setting is left alone.

Possible cover: R-765KA in part ('General statements about product behavior describe ordinary operation'), for the
wording of the general promises only. R-QS055, R-CK9VV and R-23V6X cover the degraded step and when the units start, not
the session loss.
