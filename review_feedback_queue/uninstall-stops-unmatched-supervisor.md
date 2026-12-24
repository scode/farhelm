# Uninstall checks the connected supervisor's sessions but stops whichever one the service runs

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Uninstall promises to refuse while sessions are running. If a machine has two Farhelm supervisors under one account, one
started by hand and one run by the service, Uninstall can check the first and then stop the second. Any sessions on the
second would end without being shown to the user.

## Details

Bucket: `other`. Ending unchecked sessions would be `highest`, but no shipped control was found that gives the entry a
second supervisor while the service's own supervisor holds live sessions. What is established is milder: Uninstall can
stop the wrong supervisor and leave the connected one running from deleted files. A shown route to live sessions would
move it to `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-1/f1`, `helm-provisioning-2/l15`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: `R-HNJRC` limits effort for hand-started supervisors but names setup and Update, not
uninstall, and `R-Y1A56` already promises this refusal. `R-S2AWK` ('at most one per user') describes the model and does
not accept the outcome.

Location: `crates/farhelm-helm/src/provisioning/backend.rs:3637`

For a connected host the session list comes from the connected supervisor
(`crates/farhelm-helm/src/provisioning/service.rs:2469`). The service check only asks whether the unit is active and
which file it was loaded from (`backend.rs:3637-3638`; `service.rs:2691`, 2703). Nothing compares the unit's process or
its `--state-dir` with the supervisor that answered. R-Y1A56's detail and the refusal text at `service.rs:2691` both say
the answering supervisor must be the service's own, so the code checks less than it claims. After the unit file is
removed and systemd reloaded, systemctl --user stop (`backend.rs:3768`) ends the unit's whole control group (R-VFTYR),
including terminal and agent hosts belonging to the other state directory. The binary check
(`crates/farhelm-helm/src/provisioning/plan.rs:937`) does not separate the two when both run the lib directory's
farhelm.

Route: NOT established through ordinary controls. It needs a hand-started supervisor with another state directory beside
the panel's service. The Add host dialog has no state-directory field that the reviewer found, but a host whose ssh
environment sets `XDG_STATE_HOME` reaches such a supervisor, and Update of such a host itself leaves both running (it
sets up a service on the standard folder while the old supervisor keeps the other one). The reviewer did not find a
shipped sequence in which the service's supervisor also holds live sessions while the row is connected to the other one.

How to verify: fake inspection with unit active and the planned `FragmentPath`, connected client with an empty session
list and a state directory different from the unit's; the plan is accepted.

Fix: read the unit's `--state-dir` (or MainPID and its command line) in `inspect_uninstall` and refuse when it is not
the state directory being kept.

Confidence: confirmed for the missing comparison; the harm depends on the unverified premise that both supervisors are
in use.

Possible cover: R-S2AWK, R-HNJRC (its detail speaks of setup and Update, not uninstall).

Sequence found: after such an Update the host is still connected to the old supervisor, while the unit runs a second one
on the standard folder. Uninstall then sees the unit active and passes the check meant to refuse a supervisor the unit
is not running (`service.rs:2691`). It stops the unit's supervisor, removes the lib directory and forgets the host,
while the connected supervisor keeps running. R-Y1A56 (`provisioning/CONTRACT.md`) gives exactly that as its reason:
'removing its lib directory would leave it running from deleted files.' No live session is ended there: the second
supervisor has none that the reviewer could establish, and the first one's sessions were checked. Derived from source,
not run.

Further points from a second reviewer:

- `uninstall_plan`'s doc requires the connected supervisor "to be the one the unit runs" (`service.rs:2436-2437`). The
  inspection returns only `ActiveState` and `FragmentPath` for the unit (`backend.rs:3636-3640`).
- After the reload the unit's process-only stop policy is gone, so the stop signals the whole group
  (`backend.rs:3720-3724`, `R-69HF6`). The host stop that follows is given only the connected entry's folder.
- A custom data folder can be recorded through the helm's host API (`crates/farhelm-helm/src/hosts.rs:1027`), its probe
  request (`crates/farhelm-helm/src/provisioning/http.rs:48`) and the ensure-hosts file
  (`crates/farhelm-helm/src/ensure.rs:70`). The app's dialogs do not ask for one
  (`crates/gui/farhelm-gui/src/hosts/setup.rs:729` only sends the stored value back), and
  `crates/farhelm-desktop/CONTRACT.md` `R-9ZXFW` limits the ensure-hosts file to agent builds. None of these is a
  control the shipped app offers.
- Test gap: `uninstall_refuses_hosts_whose_removal_farhelm_does_not_own` claims to cover a supervisor started by hand
  but only sets the unit inactive, so it never has both running (`crates/farhelm-helm/src/provisioning.rs:8758-8760`).

Arguments about dropping it: `R-S2AWK` (`CONTRACT/global.md`) says every host runs "at most one per user". `R-HNJRC`
(`CONTRACT/hosts-supported-setup.md`) says of hand-started supervisors: "Do not spend significant complexity making
setup or Update detect, adapt to, coexist with, or preserve them; refusing with a clear message is enough." Against
dropping: that text names setup and Update, not uninstall; the sessions at risk belong to the supported service; and
`R-Y1A56` already promises the refusal.
