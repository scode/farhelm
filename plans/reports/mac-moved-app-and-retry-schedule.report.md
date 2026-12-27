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

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one sixteenth. The others are `sandbox-advice`, `visible-yolo`,
`template-mode-help`, `shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `temporary-input`,
`mac-tab-away`, `busy-template-keys`, `resize-history`, `hold-yolo-to-checkout`, `invisible-chars-and-undo`,
`ssh-signin-service-wait`, `hooks-quiet-after-uninstall`, `startup-duplicate-and-version-recovery`,
`mac-release-test-evidence`, `recipe-delete-keeps-snapshots`, `chat-restart-missing-folder-test`,
`mac-dictation-activation-modifiers` and `delete-empty-tensorlake-without-key`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- The round before this one: `late-action-bell-notifications` (#6887, #6889 and #6892),
  `ready-checkout-and-cache-follow-ups` (#6860, #6862, #6878 and #6900), `delete-jobs` (#6896), `confirm-trash-row`
  (#6897), `confirm-old-template` (#6898), `confirm-tensorlake-key` (#6899), `import-losses` (#6901), `confirm-adopt`
  (#6906), `confirm-takeover` (#6902), `forget-host` (#6903), `uninstall-local-loss` (#6904), `voice-send` (#6905),
  `claude-endpoint` (#6907), `expired-signin` (#6916), `new-tab-focus` (#6913), `sandbox-origin` (#6911),
  `linux-survivors` (#6910), `checkout-lifetime` (#6908) and `close-restart-screen` (#6909).
- Changes to the instructions for agents and to their tools (#6931).
- TODO entries and follow-up plans (#6928).

`startup-duplicate-and-version-recovery`, just before this plan, shows an alert when the app is too old for the running
supervisor. It now names the usual folder too (#6939).

#### The landing's review

The executor had already checked this plan against the written rules. The landing checked it again in full after the
rebase. Two reviewers shared the written rules between them, and read the code and tests for bugs. One more read all
twenty-one plans of the round against each other and against what main gained. They found nothing that needs a decision
from you and nothing that had to be fixed. The landing took up one suggestion. The warning told you to move the app
back, which didn't help if you had only renamed it. It now says to move it there "as Farhelm.app" (#6932). A wording
review read the new text. Four more reviewers, who hadn't seen the first reviews, then read the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The two PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The greyed-out **Update** of this computer still says to run the installer. That leaves you with a second copy. The
  plan keeps it on purpose.
- After a move to the shared Applications folder, the `farhelm uninstall` command can't start, and uninstalling from the
  app leaves a broken link. The plan excludes uninstall. The open report on it stays in the feedback queue.
- If you join a running update check just as it stops, you can be left without a result. The planning council left it
  for separate work. The open report `update-check-unanswered-as-run-stops` tracks it.
- A warning to reinstall can stay after an update is withdrawn. The planning council left this for separate work too.
  The open report `reinstall-warning-outlives-withdrawn-update` tracks it.

From the landing's review:

- The landing didn't try this on a Mac. The executor ran the project's own checks on a Mac before the rebase. The three
  new tests of where the app is passed there. The run failed overall, because two tests of hosts timed out. They don't
  use anything this plan changed. The executor didn't find the causes and didn't run them again. Nothing tracks them.

The landing leaves nothing else.

#### Checks

Checks run now, on the twenty-one plans of this round together. The first reviewers read commit 343f098e. The landing
then made its fixes, which gave commit 747152d3, and the follow-up reviewers read that. Their findings led to two more
fixes in the session launcher, which made 41cb5ec4. Two more reviewers read those and found no bug. They pointed out two
wrong comments. The landing corrected them, which made 880f7b5b, the final version. No test ran again after that.
`cargo fmt --all --check` and `python3 -B scripts/spec-for check` passed on it. Merging gives the commits new ids.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`, at 41cb5ec4; all 6896 passed, 19
  more are ignored by design (run 09efc331-f530-40ea-885a-ef66ec50043c).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed there too.
- The tests of the part that starts the desktop app, `cargo nextest run --locked -p farhelm-desktop --lib`, with the
  fixes; all 207 passed (run 20129108-4e4b-43f5-a3bb-6855c301c0f8). That part didn't change after it.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, at 343f098e. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  6bf73cea-5dab-474a-a4ed-b64f0ece7ecb). Every step of the second passed (run 6e608680-3fb4-4f47-a3e5-7ddc17fcfa11).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at 343f098e; all 8149
  passed, 182 more are ignored by design (run d0b452f9-320a-407d-90ef-1669b71070d9). One of them,
  `the_protocol_survives_a_login_zsh`, passes without checking anything where zsh is not installed, as here.
- After that run the landing's fixes changed two parts outside the app: the startup messages (tested above) and one line
  in how a host connects. The tests of connecting and setting up hosts,
  `cargo nextest run --locked -p farhelm-helm --lib` with a filter for them, ran with the fix; all 776 passed (run
  71e6f911-24ee-43c3-9d10-9ed3369b9168).
- The reference pictures of the app, with the fixes: `scripts/boat/boat-tests.ts goldens`; all 822 match, so none had to
  change (run 850750e1-cdf7-458c-b7f6-6e3f304ab558). The two later fixes change when a message shows, not how anything
  looks.

On the development machine, at 41cb5ec4, these passed: `python3 -B scripts/spec-for check` at each of the round's 24
commits, `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-crate-layering.py`,
`python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
`python3 -B scripts/test-gui-agent.py` passed at 343f098e (98 tests of the tool with which agents drive the app, run
195eb194-9061-4f0f-8870-90b283d118aa). At 41cb5ec4 `python3 -B scripts/spec-for check` reports 0 errors and 384
warnings, and `dprint check` (Markdown formatting) passes on the changed files, except three that main already had
unformatted.

Earlier runs that failed, and why:

- The landing's new test for the Undo notice didn't compile at first (runs 85c791aa-fe43-410c-bba5-8bb15b49cdce and
  9625c3ef-de55-42d7-87d8-6386c9c531da, and a `cargo clippy` run on a cloud machine, which has no run id).
- Then it failed, because the name it used was too narrow to need scrolling (runs 21ab679f-04e9-4532-89ca-1227b3f5e4bd
  and c00c6584-a0a9-492b-8481-69ef646ebb6d). The landing corrected the test.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
