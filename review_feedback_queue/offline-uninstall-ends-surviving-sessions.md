# Uninstalling a host whose supervisor stopped can end sessions still running there without a warning

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Sessions keep running on a host when its supervisor stops. If the supervisor's unit file is also gone, Uninstall no
longer needs a connection, so it cannot list sessions. It goes ahead anyway and ends every session still running, and
the confirmation never says that sessions may be running.

## Details

Bucket: `highest`. Running agents and terminals are ended although Uninstall promises to refuse while any session runs,
and the confirmation does not say so. Both routes need the supervisor stopped and its unit file gone; that is rare, not
unestablished.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-2/l8`, `helm-provisioning-5/f3`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: `R-W9YGA` says the stop covers 'an inactive supervisor whose process-only policy left
hosts alive', so ending them is intended, but not that their sessions may go unchecked. `R-C8FF5`, `R-P5MAK` and
`R-7AFVB` allow the offline retry without mentioning surviving sessions. Commit 728254e49 says the crash case 'was left
out of scope in triage and is not covered here'. That is a commit message, not a rule, BUGS.md entry or recorded outcome
in `TRIAGE_OUTCOMES.md`, and it does not mention the route through the stop advice, so nothing covers it. `R-SJSYW`'s
accepted gap covers only sessions started while removal runs.

Location: `crates/farhelm-helm/src/provisioning/service.rs:2522`

The unconnected arm of `uninstall_plan` (`service.rs:2522-2608`) and the checks after the inspection require only that
no supervisor answers, the unit file is gone and the unit is not running. The planner's own doc says "A supervisor that
exited while its terminal hosts survived still passes, with their sessions unchecked" (`service.rs:2441-2444`). The
plan's stop step then runs `farhelm internal stop-terminal-hosts` whenever `hosts` or `agents` exists
(`crates/farhelm-helm/src/provisioning/backend.rs:3706-3830`), and that command shuts down every live host and hangs up
the program in it (`crates/farhelm-supervisor/src/hosts/stop.rs:1-79`). The dialog's step reads "Stop the supervisor and
its terminal and agent hosts" with no explanation (`crates/farhelm-helm/src/provisioning/plan.rs:431-435`), and the
strings in the dialog source hold no session warning. Terminal hosts survive a plain stop because the unit uses
`KillMode=process` (`crates/farhelm-helm/src/units.rs:629`, R-VN3V4).

Routes, from source: (a) the user stops the unit and deletes its file by hand, then chooses Uninstall, which the app
offers on an unreachable SSH host; (b) an uninstall fails or is cut off after removing the unit file and before the
daemon reload, the user keeps working in new sessions, and then stops the unit. In (b) the refusal shown first tells the
user that `systemctl --user stop` "ends its sessions" (the `unit_running` refusal in `uninstall_plan`), which is untrue
until the reload has happened. R-SJSYW says uninstall refuses "while the host has any session not ended (unknown
counts)". R-P5MAK, R-7AFVB and R-C8FF5 list the offline conditions the code meets, so the rules conflict: they treat a
stopped unit as proof that no session is running.

Fix: on the unconnected route, inspect `hosts` and `agents` for live hosts and refuse, or name the sessions last known
there and ask explicitly; correct the refusal text.

Verify: an unconnected fixture with the unit file gone, the unit inactive and a live terminal host must not plan
silently. `an_unconnected_host_is_refused_unless_its_unit_file_is_gone` uses a fake backend with no surviving hosts, so
it cannot show this.

Confidence: likely; the code path is confirmed from source, and the premise not observed is that systemd leaves the
hosts running after the stop in each route.

Possible cover: R-W9YGA (provisioning `INTERNALS.md`) says the stop covers "an inactive supervisor whose process-only
policy left hosts alive", so ending them is intended; it does not say their sessions may go unchecked.

Second route, merged when recorded: Retrying a failed uninstall on a disconnected host can end live sessions without
naming them

Location: `crates/farhelm-helm/src/provisioning/service.rs:2675`

`uninstall_plan`'s disconnected arm accepts when no supervisor answers, the unit file is gone (`service.rs:2666`) and
`unit_running()` is false (2675-2690). It never asks whether terminal or agent hosts are alive; its doc says so
(2441-2443: 'A supervisor that exited while its terminal hosts survived still passes, with their sessions unchecked;
nothing here covers that route'). The run then calls stop-terminal-hosts whenever hosts/ or agents/ exists
(`crates/farhelm-helm/src/provisioning/backend.rs:3760-3791`).

Route: (1) a confirmed uninstall runs disable and remove-unit, then daemon-reload fails, for example on a dropped ssh
connection; the host stays listed. (2) The supervisor still runs with the loaded unit's `KillMode=process`, which only
the reload forgets (R-VFTYR), and the user starts sessions. (3) The supervisor stops and the sessions survive.

- (a) Crash: it fails past systemd's restarts. This is the triaged case.
- (b) Advice: with the host disconnected, the refusal at 2683-2687 says to run 'systemctl --user stop `<unit>`, which
  ends its sessions'. Under `KillMode=process` that stop leaves them running, so the statement is untrue here. The user
  has at least been told the sessions would end.
- (4) Uninstall is chosen again, plans and ends them.

The confirmation: the dialog (`crates/gui/farhelm-gui/src/hosts/uninstall.rs:299-347`) shows the host's phase and the
helm's plan text and steps; neither it nor `crates/farhelm-helm/src/provisioning/plan.rs` adds a warning about sessions.
The step 'Stop the supervisor and its terminal and agent hosts' is the only hint.

Mac: narrower. A job that is loaded but idle counts as running, so a crash alone does not pass, and the Mac refusal says
to reconnect instead of giving the stop advice. A job booted out by hand would still pass, with the same later
stop-terminal-hosts call.

Tests: `an_unconnected_host_is_refused_unless_its_unit_file_is_gone` (`crates/farhelm-helm/src/provisioning.rs:8633`)
has no surviving-host case.

Rules: R-SJSYW (`CONTRACT/hosts-provisioning.md:446`) requires refusal while any session has not ended; its accepted gap
covers only sessions started while removal runs. R-C8FF5 (484) permits the offline retry once the unit file is gone and
the unit not running, and does not mention surviving sessions.

Verify by source; not executed.

Fix: detect live host sockets in the disconnected inspection and refuse, or name the consequence in the confirmation;
correct the stop advice.

Confidence: likely; unverified premise: systemd keeps `KillMode=process` after the file is deleted until a reload
(stated by R-VFTYR, not tested here).

Possible cover: the triage behind commit 728254e49 for case (a); R-C8FF5; R-W9YGA.

Case for dropping, for the crash case only: the message of commit 728254e49 says "The crash case, where the supervisor
exited but the terminal server holding its sessions kept running, was left out of scope in triage and is not covered
here." No rule's own text records that acceptance, and the message does not mention the route through the stop advice.
