## What this was about

On a Mac with Left Command bound to dictation, returning to Farhelm with Command down could look like a new press. That
risks opening the microphone or sending an unfinished hands-free recording. This is a defensive fix. We haven't
established a particular app-switcher sequence that triggers it.

The maintainer chose to require a fresh press. Farhelm now checks which modifiers macOS reports down when the window
first opens or becomes active. It ignores those keys for lone-modifier dictation until all modifiers are up. If you
released Command in another app, the first press back works.

## Things you should know

Even deliberately holding the key before switching back requires releasing it and pressing again. This relies on macOS
reporting current flags at activation. The tests inject those flags into the window observer and check microphone
starts, retained audio and uploads. A separate change to the recording time limit (#6905) touches the same dictation
rule. Both requirements apply.

## Open questions and possible follow-ups

None.

## PRs

- [#6944](https://github.com/scode/farhelm/pull/6944/changes) Require a fresh dictation press on Mac activation.

## Checks run, reused and skipped

- On Linux,
  `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'voice|dictation|modifier' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/voice|dictation|modifier/)'`
  passed all 193 selected tests, run `f8c90535-9e46-4903-99bf-f806426ba4ee`. This covers both arrival states while idle
  and recording hands-free, initial attachment, overlapping keys and the wrong side.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt -p farhelm-gui -- --check` and
  `python -B scripts/check-test-sleeps.py` passed for the GUI and test changes. `python3 -B scripts/spec-for check`
  found no errors and 383 unrelated warnings.
- Reused the changed Markdown dprint check, `python3 scripts/check-agents-md.py` and
  `python3 releasing/check-changelog.py format` from `5d2b507e`. Only Rust test code changed afterwards.
- No native Mac run. The worker runs Linux and the plan excludes manual testing. Verified the Mac flag sampling order by
  reading GPUI. Skipped screenshot and workspace suites because this changes only keyboard state in the GUI.

## Review gate

Opus found two test gaps. Added the already-active window case and checked that the tests for a release elsewhere
actually start with stale key state. Whole-stack spec review was clean at `1e6fb0b0`. Skipped wording review because no
in-app text changed.

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one twentieth. The others are `sandbox-advice`, `visible-yolo`,
`template-mode-help`, `shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `temporary-input`,
`mac-tab-away`, `busy-template-keys`, `resize-history`, `hold-yolo-to-checkout`, `invisible-chars-and-undo`,
`ssh-signin-service-wait`, `hooks-quiet-after-uninstall`, `startup-duplicate-and-version-recovery`,
`mac-moved-app-and-retry-schedule`, `mac-release-test-evidence`, `recipe-delete-keeps-snapshots`,
`chat-restart-missing-folder-test` and `delete-empty-tensorlake-without-key`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- The round before this one: `late-action-bell-notifications` (#6887, #6889 and #6892),
  `ready-checkout-and-cache-follow-ups` (#6860, #6862, #6878 and #6900), `delete-jobs` (#6896), `confirm-trash-row`
  (#6897), `confirm-old-template` (#6898), `confirm-tensorlake-key` (#6899), `import-losses` (#6901), `confirm-adopt`
  (#6906), `confirm-takeover` (#6902), `forget-host` (#6903), `uninstall-local-loss` (#6904), `voice-send` (#6905),
  `claude-endpoint` (#6907), `expired-signin` (#6916), `new-tab-focus` (#6913), `sandbox-origin` (#6911),
  `linux-survivors` (#6910), `checkout-lifetime` (#6908) and `close-restart-screen` (#6909).

`voice-send` (#6905) had changed the same written rule. The landing joined the two (#6944). Both requirements apply, as
the report says: at the time limit Farhelm keeps the recording, and on returning to the app you need a fresh press.

#### The landing's review

The executor had already checked this plan against the written rules. The landing checked it again in full after the
rebase. One reviewer did it, and read the code and tests for mistakes. One more read all twenty-one plans of the round
against each other and against what main gained. They found nothing to fix and nothing that needs a decision from you.
The landing only added one existing test to the list of tests that check the rule (#6944). Four more reviewers, who
hadn't seen the first reviews, then read the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the landing's review:

- No test shows that macOS always reports the held keys correctly when you switch to the app. The plan accepts that.
  Nobody tried this on a Mac. The executor and the landing had only Linux. Nothing tracks it.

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
