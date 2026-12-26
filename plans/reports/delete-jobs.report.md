### What this was about

A server or other background job can outlive the agent that started it. Deleting the session can stop the job even when
the session says it has exited. With no terminal tabs open, Delete in the session list can do this immediately.

### Things you should know

The help for Stop, Delete and Replace now warns that these actions can stop background jobs. This covers marked
sessions, Stop and suspend, and the launch button in Replace with. The existing questions for an exited session also
mention the risk, including the question opened by the Delete shortcut. This is a general warning. Farhelm does not
check which jobs are alive or promise to stop every job. No new question was added. Delete in the session list still
runs immediately for an ordinary exited session without tabs. Cleanup is unchanged.

### Open questions and possible follow-ups

None.

### PRs

- [#6896](https://github.com/scode/farhelm/pull/6896/changes) warns about jobs that can stop after the agent exits.

### Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui` with four slots and no retries selected the session list,
  session pane and Replace with tests. Run 19ae057c-e3eb-4037-89c3-495b4679fcb2 had three stale Replace expectations
  among 1,391 tests. The corrected assertions passed in 72736baa-261d-48bf-a9fd-6614b6dac526 and
  88509c85-3c7b-4e51-b00a-2a9470fc1942. All 1,391 passed in 2da31e63-4fb6-47eb-9ead-57a511d77b4d, including a check that
  the exited row warns before the click and still sends Delete without asking. The final wording passed all 1,391 again
  (4e192244-a567-4f5b-a620-962a0df41cd0). Four interrupted attempts returned no results or recorder IDs.
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` produced 822 images in 1744931d-c53f-40ea-9e12-5159a196b218.
  I inspected and refreshed four Stop confirmations in light and dark themes. The same command without `--update`
  matched the references on the final revision (c8a4096e-fe1d-4338-8af1-3802ffbb2029).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` passed at 9a9731a1. Reused because only text, its
  assertions, screenshot references and the archive link changed afterwards. Rust formatting, Markdown formatting on the
  edited entries and documents, whitespace, instruction, spec structure, test delay and changelog checks passed with
  existing warnings. Process cleanup tests were skipped because no cleanup code changed.

### Review gate

Opus High identified gaps in the existing questions and Stop and suspend help and stale test expectations. The draft
addresses them. Gemini 4 Neon High suggested clarifying which action can stop jobs and removing repeated labels in help.
All five edits are in the draft. Spec review deferred to landing (#6855).

### Landing

#### What else landed

Nineteen plans landed together in this round, this one third. The others are `late-action-bell-notifications`,
`ready-checkout-and-cache-follow-ups`, `confirm-trash-row`, `confirm-old-template`, `confirm-tensorlake-key`,
`import-losses`, `confirm-adopt`, `confirm-takeover`, `forget-host`, `uninstall-local-loss`, `voice-send`,
`claude-endpoint`, `expired-signin`, `new-tab-focus`, `sandbox-origin`, `linux-survivors`, `checkout-lifetime` and
`close-restart-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `background-file-uploads` (#6875), `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868),
  `chat-malformed-requests-and-transcript` (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846
  and #6852) and `recipe-reconnect` (#6872).
- The round before this one: `session-activity-and-status-follow-ups` (#6865, #6871, #6879 and #6890),
  `close-and-delete-frozen-shell-tabs` (#6851 and #6867), `guarded-advice` (#6880), `preserve-isolation` (#6881),
  `edit-hidden-command` (#6883), `mac-uninstall-list` (#6882), `fresh-template-base` (#6884), `grant-reach` (#6893),
  `settings-consent` (#6888), `interrupt-jobs` (#6895), `suspend-limits` (#6885), `restart-jobs` (#6886),
  `tab-job-lifetime` (#6891) and `replace-history` (#6894).
- Small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll` (#6870) and
  `close-request-length` (#6873).
- Changes to the instructions for agents and to their tools (#6917, #6918 and #6931).
- Corrections to the written rules (#6914), records of the product council's opinions (#6912), and TODO entries and
  follow-up plans (#6915, #6920, #6921 and #6928).

`restart-jobs` (#6886) had already added a warning about background jobs to Restart. Its words stay there, and this
plan's words are on Stop, Delete and Replace. The marked sessions' bar has one combined button for Restart and Replace.
It keeps the words from `restart-jobs`, which cover both.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
nineteen plans of the round against each other and against what main gained. They found three things to fix and nothing
that needs a decision from you.

- When an agent asks to delete a session that has ended, the approval dialog didn't mention background jobs. It now says
  "any background jobs left running" (#6896).
- Two open reports described words that this plan replaced. They now describe what remains.
- The written rule on leftover background jobs still described the old questions. It now says that the help for Stop,
  Delete and Replace gives the warning.

More reviewers, who hadn't seen the first review, then read all the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The report says that the existing questions for an exited session mention the risk. That was untrue for the approval
  dialog and is true now.
- The rest still holds.

#### Leftovers

From the landing's review:

- If a session was interrupted, or its Antigravity (Farhelm) agent failed, the Delete question doesn't mention leftover
  jobs. The help on the button does, which the plan allows, so the landing left it. Nothing tracks it.
- The website's page on stopping and restarting sessions mentions background jobs for Stop, but not for Delete or
  Replace. Only a docs refresh may edit it, so the landing left it. No note tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the nineteen plans of this round together. The first reviewers read commit 3bf864ec, the second group
57d3fd54 and the third a3634a00. After a3634a00 the landing changed only two code comments, the names of two tests in a
written rule, and the list of reference pictures. It also moved the round onto what main had gained meanwhile (#6921,
#6928 and #6931), which changes only planning tools, agent instructions, TODO entries and queued plans. That made commit
ffa689b2. The landing checked those changes itself. Merging gives the commits new ids.

On the test worker (Linux on arm64), at a3634a00:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; all 6835 passed, 19 more are
  ignored by design (run 2787c40f-d37e-4f02-bfb0-2ce81699cca7).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 520fe1cd-d019-4bf0-9509-8fdae503ef65). Every
  step of the second passed (run c57e979e-e000-4909-9708-7564955f754e).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at cb3630d8; all 8103
  passed, 180 more are ignored by design (run a3bbd1eb-6b16-4007-a6b0-61782a3eccec). One of them,
  `the_protocol_survives_a_login_zsh`, passes without checking anything where zsh is not installed, as here.
- After cb3630d8 the landing changed the daily cleanup of cached repositories and the text about Uninstall outside the
  app. The tests of those two and of the helm's channel to the window,
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm --lib` with a filter for them, ran on the final
  version of that code; all 136 passed (run b56d47b4-e7a8-415e-9823-ed106e6fca3b).
- The app's reference pictures, `python3 scripts/check-gui-goldens.py --update`, on the final version of the app's code
  (run 43084733-ac51-4b0e-92f4-35ee89b7abe7). Compared with the pictures that the plans had recorded, only the Uninstall
  question differed, in the light and the dark theme, because the landing made its text longer (#6904). The landing
  looked at both and published them.

On the development machine, at a3634a00, these passed: `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with
which agents drive the app, run 5a333f39-47da-43c7-858e-406d05df7452), `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, and `python3 -B scripts/spec-for check` at each of the round's 24 commits.
These passed at ffa689b2: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
`python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown formatting) on the changed files, and
`python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Earlier runs that failed, and why:

- The first build didn't compile, because plans of this round and main meet in the same code (run
  05c0a143-14c5-43b6-a2a0-a7551bf449d5). The landing fixed it.
- One app test then failed, because two plans of this round treat a tab that opens late differently (run
  2f3d504d-9102-4c66-b713-4151175d616a). The landing joined them (#6913).
- After the first fixes, three app tests failed (run 75131f3b-f1d7-46bc-8122-c07745099d23), and after the second fixes
  two (run 6c5ee3b1-f956-4198-b392-14b5475ba5eb). They expected the earlier words or steps. The landing updated them.
- The first version of the landing's new test for the daily cleanup failed, because the test itself was wrong (run
  ed4f4826-dc79-4b65-8ec0-e5ffb8d5df7e).

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent, a real screen reader and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
