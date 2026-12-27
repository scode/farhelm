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

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one fifteenth. The others are `sandbox-advice`, `visible-yolo`,
`template-mode-help`, `shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `temporary-input`,
`mac-tab-away`, `busy-template-keys`, `resize-history`, `hold-yolo-to-checkout`, `invisible-chars-and-undo`,
`ssh-signin-service-wait`, `hooks-quiet-after-uninstall`, `mac-moved-app-and-retry-schedule`,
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

`mac-moved-app-and-retry-schedule`, the next plan, warns about a Mac app outside the usual folder. That warning is in
the window, which doesn't open when the versions are incompatible. So the alert of this plan now has to name the folder
itself, see below.

#### The landing's review

The executor had already checked this plan against the written rules. The landing checked it again in full after the
rebase. One reviewer did it, and read the code and tests for mistakes. One more read all twenty-one plans of the round
against each other and against what main gained. They found three things to fix and nothing that needs a decision from
you. All fixes are in #6939:

- An old copy of the app outside the usual folder sent you round in circles. The alert said to run the installer and
  open Farhelm again, but the installer updates only the copy in Applications in your home folder. The alert now tells
  you to open that one, or the app you built.
- If the app had started an older supervisor itself, a second launch gave advice for a supervisor that somebody else had
  started. It didn't mention the `FARHELM_DESKTOP_FARHELM` setting or rebuilding. Now it does, before the other steps.
- The short form of a written rule had dropped that Farhelm never takes over by itself. It says so again.

A wording review then put the steps in the order in which you need them. Four more reviewers, who hadn't seen the first
reviews, then read the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The report describes the advice for a supervisor that is already running. That advice now begins with the program
  override and with rebuilding.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The window still doesn't open after other failures of this computer's background service, incompatible versions and
  identity problems included. You left that open. The open report `local-service-fault-hides-remote-hosts` tracks it.

From the landing's review:

- Nobody tried this on a Mac. The executor and the landing had only Linux.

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
