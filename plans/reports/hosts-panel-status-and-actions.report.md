### What this was about

Hosts could show the same error twice, leave a retry countdown frozen or look stuck during an upload or a save. When two
machines shared a short name, it was hard to tell which one needed attention. Some recovery advice was available only by
hovering, and older hosts left users to work out how to stop the service.

### Things you should know

Hosts now explains which machine needs an update. While a tunnel retries, Hosts shows “Tunnels failed (retrying)” and
the cause. A failed deletion directs you to Retry in that host’s menu. I kept the local explanation when the supervisor
is missing. An earlier change gave it information the raw error lacks. You can still copy the error. Even a healthy host
counts when deciding whether a short name would be ambiguous.

The menu explains what needs to finish before a command becomes available. Trying to close Host settings during a save
tells you why the window stays open. A later save starts without that earlier close request.

During a remote binary upload, Hosts and the progress card show how much has reached the remote machine. If the host is
too old to update in place, the dialog lists the Linux and macOS commands for a service Farhelm set up. The user still
runs the appropriate command on the host. From Close, press Shift+Tab and then End to read the final steps. Copy
includes all of them.

### Open questions and possible follow-ups

The plan's TODO and nine resolved reports are gone. Nine reports remain under Host setup and connections. I recommend
checking one next. A machine that never answers can still say Connecting for minutes. Removing the frozen countdown
leaves that initial delay untouched. First verify when Farhelm knows an attempt failed and when the user needs to act.
The other reports involve different decisions about connection errors, naming, offline machines and documentation. The
existing dialog scrolling control solved the keyboard issue here.

One passing test of changing a Tailscale route logged a background panic about a missing simulated resolver. The
isolated rerun passed without it. I left the fixture alone because the test and resolver were unchanged and I could not
reproduce the panic separately.

### PRs

- [#7460](https://github.com/scode/farhelm/pull/7460/changes) clarifies host names, errors and retry advice.
- [#7463](https://github.com/scode/farhelm/pull/7463/changes) explains busy commands and saves in progress.
- [#7464](https://github.com/scode/farhelm/pull/7464/changes) shows upload progress and recovery steps.

### Checks run, reused and skipped

Two builds stopped before tests ran. Limiting Cargo to one build job let the combined run finish. All 1,405 selected GUI
and helm tests passed at `c99f7b11` (run `01fd31c7`). The isolated route test passed in `7c7beaf8`. At `e3bfef27`, all
540 Hosts tests passed (`4fe09003`), including keyboard access to the final step. Clippy for all GUI and helm targets
showed the same warnings at the same locations as the base.

I reused those results for unchanged behavior. Later edits covered rule summaries, wording, matching assertions and
screenshots. All 57 affected menu, update and provisioning tests passed at `cd62cc35` (`f39a150b`). I inspected both
themes for the unreachable host and the update refusal, refreshed four references and verified all eight screenshot
groups at `642f36f6` (`ea743813`), the same files as the final draft at `30635c1c`.

Formatting, diff, changelog, TODO, instruction, spec and test delay checks passed with warnings in the instruction and
spec checks. I skipped the full workspace suite because the focused runs covered the affected screens and provisioning
paths.

### Review gate

Independent review caught a stale close request between saves and recovery steps beyond keyboard reach. Both fixes have
regression tests and passed re-review. Three reviewers checked the complete stack at `b40a8a7c`. I corrected four rule
summaries locally to match the reviewed save, download and recovery behavior. The wording review at `ac35ac46` caught a
promise that commands would return after uninstall and clarified which machine's operating system determines the
recovery command. I applied both corrections and verified the wording and screenshots through `30635c1c`.
