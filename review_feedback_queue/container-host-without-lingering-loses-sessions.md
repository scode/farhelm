# Closing Farhelm can stop containers on a host whose account does not keep running after logout

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that sessions keep running when the app is closed, the Mac sleeps or the network drops. On a Linux
machine where the user's account is not set to keep running after logout, a container session is expected not to: when
Farhelm's last login to that machine ends and nobody else is logged in as that user, the machine shuts down what that
account's service manager runs, including the containers. Farhelm reports the machine as fit for containers and gives no
warning.

## Details

Bucket: `highest`. Running agents and their unsaved state would be lost on closing the app, sleep or a network drop,
with no warning. Uncertain: that the container ends with the user manager is documented systemd behavior and stated in
the repository only for the supervisor, not observed here. If that counts as an unshown step this is high.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-environment-2/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: none found. R-QS055 and R-CK9VV cover only when Farhelm's units start on a host set up by
Farhelm. R-3B3G0 covers restarting a stopped container after a reboot, an external stop or an out-of-memory kill.

Location: `crates/farhelm-helm/src/environment/podman_probe.rs:1777`.

Shown in the repository:

- Session containers are created and started through `systemd-run --user --scope` (`podman.rs`, `scoped_output` 497-528;
  run() 673; change()), so they are placed under the account's systemd user manager.
- The host check accepts Linux, architecture, rootless Podman, cgroup v2, the systemd cgroup manager, a readable manager
  environment and one `systemd-run --user --scope true` (`podman_probe.rs`, `probe_inner` 1777-1893; `validate_info`
  2014-2040). Nothing under environment/ reads or enables lingering for the container host; the only uses are inside the
  images (`podman/build.rs:57-60`). R-8A4M7 and the user docs omit it.
- The project knows the effect for its own supervisor. `scripts/test-provision-centos.sh:365-368`:
  `without linger, systemd tears the user manager down when the last session ends, taking the just-started supervisor with it`.
  `docs/old_readme.md:80-83`: lingering is offered
  `so the supervisor starts at boot and survives logout (some managed machines refuse linger; the unit then runs only while you are logged in)`.
  These are a comment and a retired document, not a test, and neither mentions containers.
- The module spec states the intent this breaks. R-P76PV (`environment/INTERNALS.md`): the scope
  `keeps conmon and the container's network helper outside the helm's cgroup and a remote SSH login's lifetime`. That is
  enforced by review only, and the rule names no lingering condition.
- The shared SSH connection stays 60 seconds after its last use (`ssh.rs:430`).
- Ordinary host setup tries `loginctl --no-ask-password enable-linger` and carries on when refused
  (`provisioning/backend.rs:3401-3430`, 4110-4126), telling the user only that Farhelm starts at login, not at boot. A
  container host where Farhelm was never installed never gets even that attempt; R-31EF2 covers such hosts.

General platform knowledge, not shown in the repository and not observed here:

- that logind counts Farhelm's SSH connection as the login that keeps the user manager alive, and stops the manager
  shortly after the last one ends;
- that stopping the user manager also ends the transient scopes under it, and so Podman's monitor process and the
  container's own processes. The repository states the teardown only for the supervisor's service;
- how often users' hosts have lingering off.

Effect if so: agents and unsaved process state in the container are lost and its files stay. On reconnect the helm finds
it Stopped and starts it once if the container host's own Farhelm is connected (otherwise it stays stopped), and the
user must Restart each agent. Contradicts R-X1JQC (`closing the app, network loss, Mac sleep, a helm upgrade` ...
`sessions keep running, local and remote`) and R-RGH57. R-3B3G0 covers recovery from a reboot, an external stop or an
OOM kill, and does not accept this case. R-P76PV's aim would hold only on accounts with lingering.

Test gap: the remote worker and sandbox bootstraps enable lingering first (`scripts/test-worker/remote/bootstrap.sh:36`,
`scripts/tensorlake/bootstrap.sh:31-34`), so runs there cannot show it.

Verify: on a disposable host with lingering off, start a container session, end every login of that user, wait, and look
at the container's state. Fix: read the account's Linger property in the probe, then either refuse new containers with
the command that enables it, or try to enable it and warn when refused; add it to R-8A4M7.

No rule in CONTRACT/ or the module specs accepts sessions ending at logout, and R-5519D says
`only a host reboot takes sessions down`.

Confidence: likely. Confirmed from source: the scope placement and the missing check. Unverified premise: the platform
points above.

What would settle the bucket: one check on a disposable host with lingering off, with every login of that user ended.

Possible cover: none found. R-QS055 and R-CK9VV cover only when Farhelm's units start on a host set up by Farhelm.
R-3B3G0 covers restarting a stopped container after a reboot, an external stop or an out-of-memory kill.
