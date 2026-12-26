### What this was about

If you added this computer over SSH before Farhelm recognized it locally, the built-in entry could become a duplicate.
Farhelm then waited 30 seconds and quit on every launch. The window now opens so you can see which entry holds the
computer in Hosts, remove the extra SSH entry and choose Retry on the built-in entry. Nothing is removed automatically.

### Things you should know

Only a compatible connection refused because another Farhelm manages this computer offers Take over. Incompatible
versions still prevent the window from opening. The alert names the older side and gives recovery steps. The
four-character ID, when available, can come from an earlier connection. Changing versions can disconnect another
Farhelm.

Update an older app externally. For an older supervisor, the advice depends on whether this launch started it. If it
did, correct or remove the program override if set. Otherwise rebuild both together or reinstall the released Mac app.
For one already running, check the service and its state folder before stopping anything. Stopping a service leaves it
installed and it may start again. Farhelm takes no action on your behalf.

### Open questions and possible follow-ups

Opening the window on other failures, including incompatible versions and identity problems, remains in the feedback
queue. The maintainer adopted recovery advice for incompatible versions and left broader startup changes undecided.

### PRs

- [#6939](https://github.com/scode/farhelm/pull/6939/changes) Open Farhelm on a duplicate and explain version conflicts.

### Checks run, reused and skipped

- On Linux, ran `systemctl --user show -p MainPID -p FragmentPath -p ExecStart <test-unit>` and
  `systemctl --user stop <test-unit>` against a disposable service. Confirmed it became inactive with no main process
  (ed0397e5-3170-4d99-93e6-d2df432d3309).
- Ran
  `cargo nextest run --locked -p farhelm-desktop -p farhelm-helm -p farhelm-gui --lib -E 'test(duplicate) | test(skew) | test(the_supervisor_unit) | test(provisioning::macos::) | test(identity_advice_names_only) | test(local_supervisor) | test(startup) | test(supervisor_refusal) | test(older_app) | test(recovery_checks) | test(local_host::) | test(managed_supervisor) | test(native_refusal)'`
  on Linux with the nextest recorder, four slots and no retries. All 168 selected tests passed in each run, covering the
  startup decision, alert quoting, ownership evidence, service commands and Hosts recovery. Initial run
  10e28a61-4a41-4c26-9f19-402d333357c0, platform correction e25eafe3-aa02-4ecc-a685-9b98e9d71b24, final wording
  997a178e-1c28-4017-9e4a-d1c79bb29885.
- The first host and provisioning build was interrupted before tests (775d051a-082c-4eeb-9074-1072d34ad468). The
  recorder declined a build flag on the next attempt before creating a run. Neither counts as a pass.
- Checked the diff, desktop Rust formatting, Markdown formatting, agent instructions, changelog, test delays and spec
  structure. No errors. The spec checker reported 383 warnings.
- No earlier test pass reused. Read the Mac provisioning code, isolated launchd test source and source comments
  describing earlier observations to check the job name, user domain, state folder and shutdown sequence. These were
  reference material only. No fresh Mac run on this Linux worker. No live installation touched. Skipped the full suite
  and GUI screenshots because the change is confined to desktop startup and the existing Hosts actions are unchanged.

### Review gate

Opus High reviewed the change. I clarified what happens when a service uses another folder or starts again, kept
commands distinct on one line, and extended coverage for a remembered owner and a mismatched binary override. The full
spec review caught installer advice that did not apply to Linux and a comment overstating when removal is needed. A
fresh delta review verified the corrections. I applied eight wording suggestions from Gemini 4 Neon High via
Antigravity, then verified the wording and matching tests locally.
