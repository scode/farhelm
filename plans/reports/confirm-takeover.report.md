## What this was about

Recovering a host on a new Mac could erase the last copies of the GitHub token and API credentials that the previous
Farhelm put on that host. Add host warned only about the old installation losing access. The host menu took over without
asking. You asked to explain the loss and ask first from either place.

## Things you should know

Take over starts on Cancel in both places. A new host has nothing selected, so Farhelm tries to remove both files. On
this machine, Farhelm also tries to remove both. For a listed remote host the question explains how this installation's
choices replace the previous ones and how None removes a delivered copy. It describes the choices because they can
change before delivery. The question shows no secrets.

A menu confirmation applies only to the installation and owner the menu showed. If the owner changes, the helm can
refuse that confirmation. The question stays open with the reason. Running sessions keep their environment. A later
session or Restart may need new credentials.

## Open questions and possible follow-ups

The Manage hosts guide describes recovering sessions on a new Mac without mentioning the loss of delivered credentials.
I'd add that warning at the next docs refresh. The docs flow owns guide changes.

## PRs

- [#6902](https://github.com/scode/farhelm/pull/6902/changes) asks before taking over and explains credential loss.

## Checks run, reused and skipped

On Ubuntu x86-64, `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^hosts::/)'` passed 460 tests at fdf63581
(run `554cc49b-3fb3-4203-9cc1-7cccfa35e19d`). The same 460 passed after the wording edits at 07e1adee (run
`903708d3-f682-4b65-b4fd-11bff687ef95`). The first run (`03ed9c9c-0878-4df4-8008-74f48c3a536a`) found a test clicking
the new keyboard scroll region to simulate an empty click. With the click moved to empty footer padding, the test passed
in isolation (`368c2035-14e3-4c88-946e-fc4aa5870189`) and with the other host tests.

`python3 scripts/check-gui-goldens.py --jobs 16 --update` captured 822 images at fdf63581 (run
`ed6c3097-c4a0-4adb-b2d7-0f81483c736a`). Inspected and updated only the Add host takeover question in light and dark.
Reused the captures because later edits affect only the menu and its question, neither in these scenes, plus tests and
the archive link. Formatting of Rust, changed Markdown and the new archive entry, test delay rationales, changelog,
instruction links and spec structure passed. The spec checker still flags existing wording and unrelated references.
Skipped live host transfers and credential delivery tests because the request and cleanup behavior are unchanged.

## Review gate

Opus High caught the missing alias and the need to explain the new host's empty selection directly. Both are fixed.
Added tests for success and competing host work and updated the reference pictures. Gemini 4 Neon High confirmed the Add
host wording. Clarified whose credentials replace the old ones and revised the menu help and refusal messages after its
review. Spec review deferred to landing (#6855) under the approved plan.

### Landing

#### What else landed

Nineteen plans landed together in this round, this one ninth. The others are `late-action-bell-notifications`,
`ready-checkout-and-cache-follow-ups`, `delete-jobs`, `confirm-trash-row`, `confirm-old-template`,
`confirm-tensorlake-key`, `import-losses`, `confirm-adopt`, `forget-host`, `uninstall-local-loss`, `voice-send`,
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

`confirm-adopt`, just before this plan, changed the same menu code. The landing joined the two, so both send your answer
and show a refusal in the same way (#6902).

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
nineteen plans of the round against each other and against what main gained. They found three things to fix and nothing
that needs a decision from you. The first was that a refusal in the question gave the reason but not what to do next.
The question keeps the owner that you saw, so trying again there can't work once the owner has changed. It now ends
with: "If the host's owner or state changed, cancel and reopen the host menu." The second was the text about
credentials, which didn't make clear that a credential set to None here is removed from the host. The landing reworded
it. The third was an open report that this plan answers. The landing deleted it. More reviewers, who hadn't seen the
first review, then read all the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The website's page on managing hosts describes recovering sessions on a new Mac without mentioning that delivered
  credentials are lost. Only a docs refresh may edit it, so the plan and the landing left it. No note tracks it.

From the landing's review:

- The reason in a refusal can call the host by an internal number that the app shows nowhere else, for example "host 2
  is no longer awaiting this takeover". Adopt has the same problem. It is older than this plan, so the landing left it.
  The user experience effort tracks it (`host-refusals-use-internal-numbers`).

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
