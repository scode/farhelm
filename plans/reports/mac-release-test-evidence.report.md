### What this was about

The Mac release checks could count a skipped install as an update or mistake the original app for a relaunch. The two
ways to test window zoom could disagree about a missed double-click. When an extra upgrade timed out, deleting the
disposable Mac also lost the observations needed to tell what was still behind.

### Things you should know

The checks now require the updater’s full completion message for the candidate. Switching to the test update source must
replace the app process. That process must then stay the same until Restart to update. The host checks the saved process
IDs and start times independently.

Both runners finish all four double-clicks unless a separate problem stops the test. Two or more misses on a complete,
attributable trace fail even if the tester reported a delivery problem. After one miss with three real toggles, the
panel directs the operator to double-click an unselected folder in Finder. If Finder also misses, the result stays
inconclusive. If it opens the folder, Farhelm failed. A late measurement or missing image cannot prove broken zoom.

On a historical upgrade timeout the saved report shows the expected version, whether a replacement app was running at
the deadline, the installed and bundle versions and the local supervisor versions. The disk versions cannot identify the
running app. The timeout alone still stops that upgrade as “could not run”. Only validated version numbers and fixed
diagnostic wording cross into the new report fields.

### Open questions and possible follow-ups

None. The release gates, including the automated runner’s stop rules around feedback, are unchanged.

### PRs

- [#6934](https://github.com/scode/farhelm/pull/6934/changes) requires evidence of installation and relaunch.
- [#6935](https://github.com/scode/farhelm/pull/6935/changes) checks zoom measurements and prompts for Finder.
- [#6941](https://github.com/scode/farhelm/pull/6941/changes) preserves the last upgrade observations.

### Checks run, reused and skipped

- Ran `python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py' -v` through the recorder on Linux. All
  530 tests passed on the first draft (`c1d4df62-50be-4d6c-a445-8cfa4898dd69`). The combined run
  (`7736e055-038f-4e15-b742-b1dab5da6a74`) caught repeated step numbers in the assignment. Reproduced with
  `-p 'test_skydive_assignment.py' -k test_other_pairs` (`cd328301-af00-4cd7-acd4-7d716efdd625`), corrected the
  instructions and passed that test (`cef195e1-1b50-4af7-9886-60e2e7cb4966`). Final discovery passed all 534 tests on
  f0f40b6f (`e03b6ad6-2b87-497b-9f9f-659accb7b874`). Reused that result because only the spec lookup changed afterward.
- Focused discovery runs passed. Zoom and panel behavior used
  `-k window -k zoom -k gesture -k frame -k test_skydive_control -k contract` for 42 tests each
  (`0dbae5a2-ca62-42d6-a3f8-3a2fc057dd25`, `249c0f02-bd59-4561-b594-a1a3fd5356b2`), host replay used
  `-p 'test_skydive.py'` for 15 tests (`e1acae64-f9fb-41f0-bdf6-fdc8e3f7dc3e`) and deadline reports used
  `-k upgrade_timeout -k upgrade_deadline` for two tests each (`c9942781-c6ae-4b1c-9b58-867fce65d9a6`,
  `7de4e585-9287-49ef-9ca6-e4764e41cc77`). No earlier run substituted for final discovery.
- `python3 scripts/check-agents-md.py`, `git diff --check` and `dprint check` on the inventories and TODO passed. The
  two release guides had pre-existing dprint differences. Only the edited paragraphs were formatted.
- Portable simulations only. Linux lacks the Mac SDK for the Swift type checks and click test. The plan excluded VMs and
  release runs, so these checks establish neither native focus behavior nor a release verdict.

### Review gate

Opus High reviewed each draft. The install review was clean. The zoom review led to checks for late measurements, extra
diagnostic images, incorrect pass claims and malformed evidence. The timeout review clarified the deadline wording and
added coverage for old disk versions and a recorded stop. The whole-stack spec review found that the review lookup
missed two title-bar rules. A separate delta review verified the corrected lookup and both rules against the stack.
`python3 -B scripts/spec-for check` reported no errors and 383 warnings across the repository. The in-app wording review
was skipped because the prompts belong to the release test tools. No Farhelm user interface or end-user CLI text
changed.

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one seventeenth. The others are `sandbox-advice`, `visible-yolo`,
`template-mode-help`, `shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `temporary-input`,
`mac-tab-away`, `busy-template-keys`, `resize-history`, `hold-yolo-to-checkout`, `invisible-chars-and-undo`,
`ssh-signin-service-wait`, `hooks-quiet-after-uninstall`, `startup-duplicate-and-version-recovery`,
`mac-moved-app-and-retry-schedule`, `recipe-delete-keeps-snapshots`, `chat-restart-missing-folder-test`,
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

This plan changes only the tools for testing a release on a Mac. No other plan here changes them.

#### The landing's review

The executor had already checked this plan against the written rules. The landing checked it again in full after the
rebase. One reviewer did it, and read the code and tests for mistakes. One more read all twenty-one plans of the round
against each other and against what main gained. They found nothing to fix and nothing that needs a decision from you.
The landing changed nothing after the review.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The three PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the landing's review:

- Nobody ran the changed checks on a Mac. The report lists the parts that need one as not run. The next release test
  will be their first real use. Nothing else tracks it.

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
