## What this was about

Remove suggested that adding an SSH host again would undo the removal. You get the sessions back, but their pins,
groups, mutes and read marks are gone. You asked to explain those losses before removal and keep the existing behavior.

## Things you should know

The question and the approval dialog for an agent's request now explain that you also lose host settings such as
permissions, tunnels and credential choices, along with recent folders and setups. Container templates that used this
host need you to choose a host again.

The supervisor and sessions keep running. Removing a host leaves files there, including any credentials already sent. To
clear those copies first, set the choices to None in **Host settings → Credentials** while connected, save and check
that delivery succeeded. The credentials in **Settings → Credentials** stay saved.

When removal is available, the confirmation still opens with **Remove** focused. With **Remove hosts without asking**
on, removal still starts immediately. The menu help warns about permanent losses even then. Deleting a sandbox or
container still asks separately.

## Open questions and possible follow-ups

None for this decision.

## PRs

- [#6903](https://github.com/scode/farhelm/pull/6903/changes) explains what removing an SSH host forgets.

## Checks run, reused and skipped

- Recorded `cargo nextest run --locked -p farhelm-gui -E 'test(hosts::) | test(approvals::)'` on Ubuntu x86-64 for the
  question, spoken help, skip behavior and approvals. Two of 604 failed initially
  (acbdbd4d-197c-4b47-8373-754fa5a10d7d). One test expected one paragraph and another read the dialog behind **Forget
  this host**. Both passed after correcting the assertions (6321f374-f0e7-49b8-ad1d-d359187215ff). All 604 passed before
  and after wording review (8f2f9a76-2472-4a74-a37c-6619c9eb31fe and d39ab3a1-a459-454a-a755-3a0bca6fef60).
- Both full Ubuntu screenshot updates (`python3 scripts/check-gui-goldens.py --update`,
  ca329b5b-cf92-40eb-969a-ec86fbfb98cb and 217cc20e-3111-4883-822a-9ef025a503c2) succeeded. I inspected both changed
  pictures each time. Only Remove in light and dark changed. I reused the final tests and renders from 44f934fc because
  only the two reference IDs changed afterwards.
- Rust formatting, the test delay check, scene JSON parsing, Markdown formatting of the changes, changelog formatting,
  agent instructions and spec structure checks passed. I reran interrupted checks. I skipped the full desktop smoke and
  broader suites because the opening sentence the smoke uses still matches and removal behavior is unchanged. No native
  macOS run on the Linux worker.

## Review

Spec review deferred to landing (#6855). Opus High caught the smoke test's reliance on the opening sentence, the missing
list removal in spoken help and the need to choose a host again in container templates. I kept the opening sentence,
addressed the omissions and updated the screenshot checks. Neon High suggested one wording revision. I used the
launcher's terms and quoted the confirmation for credential delivery.

### Landing

#### What else landed

Nineteen plans landed together in this round, this one tenth. The others are `late-action-bell-notifications`,
`ready-checkout-and-cache-follow-ups`, `delete-jobs`, `confirm-trash-row`, `confirm-old-template`,
`confirm-tensorlake-key`, `import-losses`, `confirm-adopt`, `confirm-takeover`, `uninstall-local-loss`, `voice-send`,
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

`uninstall-local-loss`, the next plan, describes the same losses for Uninstall. Its text now names the same things as
this plan's. Nothing else that landed changes removing a host.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). One reviewer did it, and
read the code and tests for mistakes. One more read all nineteen plans of the round against each other and against what
main gained. They found nothing to fix and nothing that needs a decision from you. The landing changed nothing after the
review.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the landing's review:

- The website's page on managing hosts says that Remove loses pins, groups and read marks, but not host settings, recent
  folders or recent setups. Its picture of the question shows the old text. Only a docs refresh may edit it, so the
  landing left it. No note tracks it.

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
