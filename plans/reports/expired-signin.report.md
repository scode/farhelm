## What this was about

An SSH password or code question could disappear after two minutes, sending the last characters and Enter to the
terminal behind it. No actual password disclosure was reported. You chose to keep expired questions open until
dismissed, with the same deadline.

## Things you should know

The question clears the answer and stops accepting input. The keyboard stays on the notice, so finishing the password
and pressing Enter there cannot send it to a terminal or answer a different host. Escape or Dismiss closes the notice.
Add host and the address editor keep the draft so you can try again.

The helm reports expiry as it removes the question. That lets the window distinguish a timeout from a successful answer
even if the clock changes or a reply is still on its way. Only the connection between the window and its embedded helm
changed. Remote supervisors need no update for this. Security key and browser notices still close when SSH stops
waiting.

## Open questions and possible follow-ups

No decision needed. The Manage hosts guide mentions the two-minute limit. I'd explain dismissal and retry there at the
next docs refresh because the docs flow owns guide changes.

## PRs

- [#6916](https://github.com/scode/farhelm/pull/6916/changes) keeps expired SSH questions open until dismissed.

## Checks run, reused and skipped

On Ubuntu x86-64, 775 tests passed at df071cf0 in run `2daec345-fef4-41a5-a846-ccbce4a35875` with
`cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-helm-client -p farhelm-proto --lib -E 'test(/^sign_in::/) | test(/^hosts::/) | test(/^layers_tests::/) | test(/^store_tests::/) | test(/^ssh_sign_in::/) | test(/^ui_channel::/) | test(/^collections::/) | test(/^channel::/)'`.
They cover timeout during typing, terminal input and focus return, a late refusal, a successful answer, mixed removals,
clearing the answer, and editing and retrying after dismissal.

The first implementation used the displayed time. I discarded it and its test results because a clock adjustment could
misidentify a timeout. One build of that version failed to compile in the reply handler (run
`a1e4cf07-ded3-4dd5-bd84-e0b771ff0a48`). With the helm reporting expiry, all 775 passed at 2ff8678f (run
`a02d1680-f3a6-4589-97ee-27d2556827bf`). A new retry check then tried to click a field outside the visible area (run
`505498f1-4b4a-4b2e-85f8-49db3905baba`). Using Tab to reach the field, it passed in isolation with
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(=hosts::add::tests::expired_add_question_keeps_the_draft)'`
(`45fc49eb-8513-4fdd-a3ef-0158e2508065`) and in the final selection.

After the wording review, 579 sign-in, host and layer tests passed at f9b58ef7 (run
`ec9d382f-baac-47ca-940f-d37cf6d89738`, same command limited to farhelm-gui and the first three filters). I reused the
remaining results because only prompt wording and the archive link changed. The test delay checker hit its time limit
once and passed on retry.

Rust and Markdown formatting for the changes, the appended archive entry, changelog, instruction links, test delay
rationales and spec structure passed. The spec checker reported 386 existing warnings. No reference scene shows the
expired question. The tests used a stand-in SSH process and simulated window input, including the Mac click rule on
Linux. No real passwords, live host or Mac desktop were needed.

## Review gate

Opus High identified the timing and focus races. After the change to use the helm's decision, the second review found no
correctness defect. I switched to the shared focus indicator and tested editing and retrying after dismissal. Gemini 4
Neon High suggested clearer retry instructions and button help. Applied all four suggestions, spelling out that Add
keeps the destination and alias so the message cannot suggest it keeps the password. Spec review deferred to landing
(#6855).

### Landing

#### What else landed

Nineteen plans landed together in this round, this one fourteenth. The others are `late-action-bell-notifications`,
`ready-checkout-and-cache-follow-ups`, `delete-jobs`, `confirm-trash-row`, `confirm-old-template`,
`confirm-tensorlake-key`, `import-losses`, `confirm-adopt`, `confirm-takeover`, `forget-host`, `uninstall-local-loss`,
`voice-send`, `claude-endpoint`, `new-tab-focus`, `sandbox-origin`, `linux-survivors`, `checkout-lifetime` and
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

Two things that this plan uses had changed. `late-action-bell-notifications`, the first plan of this round, changed how
the helm tells the window about changes. `settings-consent` (#6888) changed how dialogs declare shortcuts. The landing
fitted the plan to both (#6916). Neither changes what you see.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
nineteen plans of the round against each other and against what main gained. They found gaps in the lists that decide
which rules a reviewer gets to read, and nothing that needs a decision from you. The landing completed the lists and a
rule's short form. It also added a comment on an order in the code that this plan depends on (#6916). More reviewers,
who hadn't seen the first review, then read all the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The website's page on managing hosts mentions the two-minute limit but not how to dismiss the question and try again.
  Only a docs refresh may edit it, so the plan and the landing left it. No note tracks it.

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
