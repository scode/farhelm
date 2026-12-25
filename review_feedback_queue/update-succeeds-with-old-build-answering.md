# Update reports success while an old hand-started supervisor still answers, and automatic updates repeat

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a remote host's Farhelm was started by hand and is an older version speaking the same protocol, an update installs
the new program and restarts a background service that is not the one answering. Farhelm reports the update as completed
although the old version is still running. With automatic updates on (the default) it can then update the host again,
disconnecting its sessions each time.

## Details

Bucket: `high`. Session views on the host are disconnected repeatedly and an update that changed nothing is reported as
done. Nothing is lost and the setup is uncommon, so `other` is defensible.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-3/l2`, `helm-provisioning-5/l3`, `helm-provisioning-6/l3`.
Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: `R-HNJRC` says of hand-started supervisors that 'refusing with a clear message is enough';
here nothing refuses and success is reported. `R-ZXJSR` covers failed attempts only.

Location: `crates/farhelm-helm/src/provisioning/automatic.rs:242`

- (1) Discovery adopts any answering supervisor (R-5JEKM). `plan_update_owned`
  (`crates/farhelm-helm/src/provisioning/service.rs:1952-2130`) checks build, schema, floor and identity but not whether
  the provisioned service owns the running supervisor.
- (2) On Linux the Update's restart is only `systemctl --user restart`
  (`crates/farhelm-helm/src/provisioning/backend.rs:3439-3454`). The unit is `Type=simple` with `Restart=on-failure`
  (units.rs:624,631), so the command succeeds although the new process later refuses because the hand-started one holds
  the state-directory claim (`crates/farhelm-supervisor/src/service/core.rs:6683-6722`, 8715-8736). (3)
  `attach_supervisor` accepts any connected client with a new incarnation and never compares the reported build with the
  one installed (`service.rs:4137-4142`); its own retry makes the new incarnation. (4) `end_run` publishes Completed and
  bumps the feed; `remember_automatic_failure` is reached only on failures, and the scan suppresses a host only for the
  attempted or the failed incarnation (`automatic.rs:237-256`). The host is Connected with an older build, so
  `connection_needs_update` is true (`automatic.rs:167-172`) and a new run starts. A protocol-skewed old supervisor does
  not loop: `attach_refusal` fails that run (`service.rs:483-502`).

Tests: none guards this. `automatic_updates_run_one_at_a_time_without_taking_an_interactive_slot`
(`crates/farhelm-helm/src/provisioning.rs:2378`) itself relies on the behaviour: its fixture keeps reporting the old
build, and a host is updated again right after its update completed.

Verify: by source, or with a `FakeBackend` whose supervisor keeps reporting the old build after a completed automatic
Update, counting runs.

Fix: have Attach (or the automatic path) treat a supervisor that still reports an older build than the one installed as
a failed run, which R-ZXJSR then suppresses; no detection of the setup is needed.

Confidence: confirmed by source; not executed.

Possible cover: R-HNJRC (best-effort setups: 'Do not spend significant complexity making setup or Update detect, adapt
to, coexist with, or preserve them; refusing with a clear message is enough') covers not adapting to the setup, but not
an endless run that reports success. R-ZXJSR covers failed attempts only.

How long it repeats depends on systemd's start limit. Two other reviewers looked at this, and an endless loop is
possible but not established:

- The unit (`crates/farhelm-helm/units/farhelm-supervisor.service.in`) sets `Restart=on-failure` and none of
  `RestartSec`, `StartLimitIntervalSec` or `StartLimitBurst`, and nothing in provisioning runs `reset-failed`. systemd's
  defaults therefore apply: a retry after 100 ms and at most 5 starts in 10 seconds, unless the host's manager
  configuration changes them. systemd.unit(5) says the limit also covers manual starts, and that the unit can be started
  again once the interval has passed.
- Each Update asks for two starts itself (`enable --now`, `crates/farhelm-helm/src/provisioning/plan.rs:827`, and
  restart, `plan.rs:839`), and the refused process is restarted in between. If the limit is already reached at the
  restart step, systemctl fails and so does the Update, even the first one. If not, the step succeeds and the run can
  end Completed on the old build.
- A later Update inside the window fails, and that failure stops automatic retries until the next reconnect. A later
  Update after the window can succeed falsely again. If each update takes longer than the window, nothing in the helm
  stops the repeats.
- Not settled: whether `daemon-reload`, which every Update runs, clears the start counter. The start-limit behavior is
  from the manual pages, not observed.

Further points: the helm's own retry interrupts the connection and redials, so the same old supervisor gets a new
incarnation (`crates/farhelm-helm/src/manager.rs:7449-7454`), and a Completed run records nothing for the new connection
(`automatic.rs:251-257`; `service.rs:3816`). Uninstall does check that the answering supervisor runs under the unit
(`R-Y1A56`); Update does not. The sign-in fixture changes the fake host's build at the restart step
(`crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs:379`), so no test keeps the old build. The failure
message should name both versions and say that another supervisor is answering.

The whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9` adds the case where the new
release speaks another protocol, which this file mentions only to say that it does not repeat.

In that case every step passes until 'Connect to the supervisor'. That step fails with 'the helm refused the supervisor
this run installed: ...' and advice to update Farhelm on the host (`attach_refusal`,
`crates/farhelm-helm/src/provisioning/service.rs:483-502`). The supervisor that answered is the old one that was started
by hand, and the update has just installed the new version. Re-run fails in the same way each time. Nothing says that an
older supervisor is still running or that stopping it is what helps, so the host cannot be updated from the app.

The user can get here by following Farhelm's own advice: after a reboot the host's row says to start the supervisor on
the host by hand (`crates/farhelm-helm/src/manager.rs`, about 7676).

The check planned in PR 6 of `plans/queue/host-updates-land-safely.md` runs after a successful connection, so it does
not reach this case. A fix: when the refused peer's version is older than the one just installed, use the same sentence
there, which says that another Farhelm supervisor is still running on the host and to stop it. Confidence: confirmed
from source; not executed.
