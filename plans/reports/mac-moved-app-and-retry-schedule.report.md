### What this was about

Opening a released Mac app outside the Applications folder in your home folder silently disabled updates. Separately,
when an automatic check found another install in progress, setting the clock back could delay the next try by nearly a
day in a release candidate. The maintainer chose to explain how to get back to the installed copy and keep trying every
minute while the installation is busy.

### Things you should know

The sidebar now explains where to open Farhelm. If the usual place was empty at launch, quit and check that it's still
empty before moving the app back. If Farhelm found a complete installation there, open that copy. If it couldn't tell
what was there, check first and don't replace anything. The warning reflects what Farhelm saw at startup. The app moves
nothing and starts no updater in a moved copy. A link to the installed app still works. The installer also explains
where to keep the app, including when an older installer finishes the job.

Busy automatic checks keep trying every minute while automatic updates are on. Joining a running check shows the result
and leaves the retry in place. A busy check you start yourself neither starts retries nor cancels one.

### Open questions and possible follow-ups

No decision needed. The disabled Update action on the local host still suggests running the installer, as the plan
requires. That installs in the usual place and leaves the moved copy where it is. After a move to the shared
Applications folder, the uninstall command can no longer start and in-app uninstall leaves a broken link. That issue
stays open because the plan explicitly excludes uninstall changes. The council left two other issues for separate work.
Joining a check as it stops can leave you without a result. A reinstall warning can linger after an update is withdrawn.

### PRs

- [#6932](https://github.com/scode/farhelm/pull/6932/changes) explains why a moved Mac app cannot update.
- [#6938](https://github.com/scode/farhelm/pull/6938/changes) keeps busy automatic checks due across clock changes.

### Checks run, reused and skipped

The final Linux runs used `59ce2c1b`, an empty child of `6b7a7a88`. No selected test reported a runtime skip.

- `bash scripts/test-install-sh.sh --farhelm target/debug/farhelm` passed all 583 checks including closed output during
  handoff (`e51eff96-b744-4489-a8f3-8b52675ffe40`).
- `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui --lib` with
  `-E 'test(/^(updater|bundle|bootstrap|sidebar|desktop::updates|update_readout)::/)'` passed 179 tests
  (`2df9404c-0ccf-4088-810e-de8a5c8b20c6`), including clock rollback, minimum sidebar width with a full attention list,
  and screen reader text.

The version readout screenshot comparisons passed at `ca7d2488` (`check-gui-goldens.py --scene 'version-readout-*'`,
`8324dcbb-e195-4d09-b54d-646d4862afc7`). These scenes show the installed app, unaffected by moved-copy wording.

The new native Mac step passed all three updater location tests at `eeac5c6d` including links and missing or occupied
destinations (`d551696c-d8b1-401e-9d06-272bccf2275b`). Later scheduling and wording changes don't affect location
detection. The step adds desktop compilation to the on-demand Mac uninstall job because the separate Mac was unreachable
and Linux can't verify native file behavior.

**[The Mac job failed overall](https://github.com/scode/farhelm/actions/runs/52006669860).** Before the new step, the
agent host timed out under descriptor pressure (`60066cd2-4d31-4315-b2ed-c18e0c453e69`) and the supervisor timed out
waiting for a terminal tab to reconnect (`78478049-b400-467e-9a30-d3e522fcdcd3`). Both failure records were retained.
The causes are unknown. I didn't rerun the whole job for these unrelated host tests. Neither exercises the changed app
or installer paths.

The recorded Mac commands for location, descriptor pressure and reconnect, respectively, were

```sh
cargo nextest run --locked -p farhelm-desktop --lib -E 'test(/the_updater_runs_only_for_the_installed_release_bundle|a_symlinked_path_to_the_installed_bundle_counts|a_moved_release_hands_the_window_only_location_advice/)'
cargo nextest run -p agent-host
cargo nextest run -p farhelm-supervisor -p farhelm-teststate -p farhelm --lib --test terminal_host_spawn --test terminal_host_client --test terminal_host_stop --test terminal_host_registry --test terminal_host_runtime -E 'test(/^hosts::/) | binary(terminal_host_spawn) | binary(terminal_host_client) | binary(terminal_host_stop) | binary(terminal_host_registry) | binary(terminal_host_runtime)'
```

Shell syntax, ShellCheck, Rust formatting, Markdown formatting, changelog, agent instructions, test delays and spec
structure passed. The spec checker reported 383 warnings. Skipped the full workspace and release run because the focused
checks cover the affected app and installer paths. No live installation was used.

### Review outcome

Opus High reviews led to coverage for a location that can't be checked, a named broken-pipe assertion, a stronger test
for unsupported versions and a correction to the release note. The last stable release already handled clock rollback.
The full spec review of both PRs led to two local corrections. The summary now distinguishes a confirmed home copy from
an uncertain destination, and the decision history no longer treats existing menu behavior as a new decision. Gemini 4
Neon High prompted clearer wording about which copy to move and which versions support updates. I kept the condition
that the home copy must still be there because the location check runs only at startup.
