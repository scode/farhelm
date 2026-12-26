### What this was about

When you uninstalled Farhelm from a remote host, the question said the host's data would stay. It did not say you would
lose host settings and even ended sessions would disappear from the list. The decision was to explain both effects
without changing what Uninstall removes or promising what a reinstall will bring back.

### Things you should know

The last step now says Farhelm forgets the host's name, icon, color, permissions, checkout settings, credential choices
and tunnels. The host's sessions leave the list and lose their pins, mutes and group memberships. The question
identifies the folder that stays on the host, says it includes session data and warns that deleting it removes that
data. The success notice stays on one line. Hover over it or read its accessible name for both parts. Copy still copies
the folder path.

### Open questions and possible follow-ups

The separate decision about warning users that delivered credentials can remain on the host has its own plan. This
change explains the loss of the app's credential choice.

### PRs

- [#6904](https://github.com/scode/farhelm/pull/6904/changes) explains local losses and retained remote data.

### Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui -p farhelm-helm -E 'test(/hosts::|uninstall/)'` passed all 660
  selected tests with four slots and no retries on the first wording (d1959ff6-a2a2-4ee6-96da-170718925f87), the
  revision after review (38fa32d2-afec-45a7-82e7-9df4fe8d6430) and the final text
  (a217b727-b2be-4001-9218-edf41762f3b5).
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` captured 822 images (dcb8422d-7ccd-4c51-b0be-2fc0c75e7aa6).
  I inspected and updated four references covering the host menu and confirmation in light and dark themes. The final
  run captured 822 images again (8f7abdda-8973-41b4-a823-9959f7892a47). I inspected and refreshed both confirmation
  images.
- `cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings` passed. Rust formatting, Markdown
  formatting of edited text, whitespace, instruction, spec structure, test delay and changelog checks passed with
  existing warnings. I repeated the source checks after one interrupted attempt. I reused Clippy from 129a1c2a because
  only wording, test strings, references and an archive link changed. I skipped a live uninstall and reinstall because
  removal behavior is unchanged and this work makes no restoration guarantee.

### Review gate

Opus High caught dependencies on the original notice wording, omitted mutes and checkout settings, and a description
that suggested only session data stayed. I corrected all three and updated the comments. Gemini 4 Neon High suggested
including color, using the plural for credential choices and simplifying the group wording. Those edits are in. I kept
the separate sentence about session data to preserve the notice opening that the end-to-end smoke test checks. Spec
review deferred to landing (#6855).

### Landing

#### What else landed

Nineteen plans landed together in this round, this one eleventh. The others are `late-action-bell-notifications`,
`ready-checkout-and-cache-follow-ups`, `delete-jobs`, `confirm-trash-row`, `confirm-old-template`,
`confirm-tensorlake-key`, `import-losses`, `confirm-adopt`, `confirm-takeover`, `forget-host`, `voice-send`,
`claude-endpoint`, `expired-signin`, `new-tab-focus`, `sandbox-origin`, `linux-survivors`, `checkout-lifetime` and
`close-restart-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- The round before this one: `session-activity-and-status-follow-ups` (#6865, #6871, #6879 and #6890),
  `close-and-delete-frozen-shell-tabs` (#6851 and #6867), `guarded-advice` (#6880), `preserve-isolation` (#6881),
  `edit-hidden-command` (#6883), `mac-uninstall-list` (#6882), `fresh-template-base` (#6884), `grant-reach` (#6893),
  `settings-consent` (#6888), `interrupt-jobs` (#6895), `suspend-limits` (#6885), `restart-jobs` (#6886),
  `tab-job-lifetime` (#6891) and `replace-history` (#6894).
- Changes to the instructions for agents and to their tools (#6917, #6918 and #6931).
- Corrections to the written rules (#6914), records of the product council's opinions (#6912), and TODO entries and
  follow-up plans (#6915, #6920, #6921 and #6928).

`forget-host`, just before this plan, describes the same losses for Remove. `mac-uninstall-list` (#6882) changes only
what the `farhelm uninstall` command says when a program still uses the installed version, not this plan's question.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
nineteen plans of the round against each other and against what main gained. They found one thing to fix and nothing
that needs a decision from you. Uninstall forgets the same things as Remove, but its text left some of them out. The
question and the notice afterwards now also name recent folders, recent setups, read marks, and container templates that
will need another host (#6904). A rule now says that the text must name them. A wording review read the new text. More
reviewers, who hadn't seen the first review, then read all the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The report lists what the last step names. That list is longer now, see above.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- Uninstall doesn't warn that credentials Farhelm delivered can stay on the host. The report says that this has a plan
  of its own. The open report `uninstall-leaves-tokens-unmentioned` describes it.

From the landing's review:

- The website's pages on managing hosts and on uninstalling don't say what Farhelm forgets when you uninstall it from a
  remote host. Only a docs refresh may edit them, so the landing left it. No note tracks it.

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
