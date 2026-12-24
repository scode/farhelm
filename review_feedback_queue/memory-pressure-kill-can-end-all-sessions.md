# One memory-pressure kill on a Linux host might end every session at once

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Some Linux machines run a service that kills whole groups of processes when memory runs short. All of Farhelm's
background processes for terminals and agents on a host sit in one such group together with the supervisor. If that
group were picked, every running session on the host would end together. Whether that happens on real systems has not
been checked.

## Details

Bucket: `other`. Two premises about systemd-oomd are unproven, so the established-route rule keeps it out of highest. If
a supported distribution enables memory-pressure kills for user services and the supervisor's group can be picked, it is
highest: every running session on the host is lost at once.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-1/l3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No rule accepts it: `R-SCDAF` and `R-VN3V4` state the placement in the supervisor's
control group but do not mention a memory kill, and `R-VN3V4` lists the things that end hosts without it. The filter
"Harm whose route is not established in shipped code" may fit, since both systemd premises are unverified. It is kept
because the shared group and the missing settings are established and the first premise is a distribution default that
can be looked up.

Location: `crates/farhelm-helm/units/farhelm-supervisor.service.in:9`

What is set, from source:

- Unit (`crates/farhelm-helm/units/farhelm-supervisor.service.in`): Type=simple, ExecStart, Environment=PATH,
  UnsetEnvironment for the three session markers, KillMode=process, TimeoutStopSec, Restart=on-failure. It does not set
  Delegate, OOMPolicy, OOMScoreAdjust, any ManagedOOM* property, Slice or a memory limit. `units.rs` has a test that
  compares the rendered text exactly.
- Agent and tab commands (`crates/farhelm-supervisor/src/scope.rs:952`, `launch_prefix`): systemd-run --user --scope
  --collect --quiet, --expand-environment=no where supported, `--unit=<name>`, --. No --property and no --slice, so no
  OOM or memory setting there either. This gives the command inside the host its own scope, outside the supervisor's
  group.
- The host processes themselves: no scope. `host_launch.rs` module docs ('a host gets no systemd scope of its own') and
  R-SCDAF ('it lives in the supervisor's control group') say so, for terminal and agent hosts alike.
- A session that an earlier release started without a systemd scope has no prefix, so its command stays in the host's
  group too. New launches on Linux always have one.
- A search of the supervisor, helm, farhelm, terminal-host and agent-host sources for Delegate, OOMPolicy, ManagedOOM,
  MemoryMax, --property and --slice found no use on a unit or scope Farhelm runs (the one --property hit in `scope.rs`
  is a query of ControlGroup).

Settled from the local man pages: systemd.resource-control(5) says systemd-oomd selects a descendant cgroup and sends
SIGKILL to all processes under it, and that a unit left at auto can be a candidate when an ancestor is set to kill.
KillMode (systemd.kill(5)) governs what systemd signals on unit stop, not that. systemd.service(5): without Delegate,
OOMPolicy defaults to DefaultOOMPolicy=.

Unproven premises about systemd: (1) that a supported distribution sets ManagedOOMMemoryPressure=kill or
ManagedOOMSwap=kill by default on an ancestor of the user's services; (2) that systemd-oomd would select the
supervisor's group rather than an agent's scope, which normally uses far more memory. (1) is the deciding one.
Separately, what DefaultOOMPolicy= is on those distributions decides what a kernel OOM kill of one host does to the
supervisor unit: 'kill' would take the whole group (the man page says the kernel is told to kill the unit's remaining
processes), 'stop' ends the supervisor and, under KillMode=process, leaves the other hosts running.

Whether a rule accepts it: no. R-VN3V4 (`crates/farhelm-helm/src/provisioning/CONTRACT.md`) and R-SCDAF state the
placement, and R-VN3V4 gives the reason for KillMode=process: an explicit Update must not kill the hosts. It lists what
ends the hosts as the user's delete, a reboot and an uninstall; a group-wide memory kill is not among them and neither
rule mentions it. If the premises hold, the outcome therefore contradicts R-VN3V4's list rather than being accepted by
it.

What would settle it: the shipped systemd-oomd configuration and user-service drop-ins of the supported distributions,
read on such a system, and systemd-oomd's selection order. Possible fixes: ManagedOOMPreference=avoid or omit on the
unit (the man page: honored for memory pressure when the unit's group and the monitored ancestor have the same owner),
or a scope per host.

Reviewer's suggested bucket: other, because the route is not established. It would be highest (running processes lost in
every session) if both premises hold. Confidence: the shared group and the absent settings are confirmed from source;
the kill is unverified.

Checked while recording: on one Ubuntu 24.04 machine without the `systemd-oomd` package, nothing under
`/usr/lib/systemd` or `/etc/systemd` mentions `ManagedOOM`, so the first premise does not hold there. Distributions that
install systemd-oomd by default still need to be checked.
