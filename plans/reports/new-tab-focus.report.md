## What this was about

After choosing New terminal, you could start typing a command while the agent still had the keyboard. Even the first
letter could approve a permission request. You chose to select the opening tab immediately and explain that it can't
accept typing yet. You also chose to keep a failed open on screen until dismissal or a switch.

## Things you should know

The button and shortcut now give the opening tab the keyboard as soon as Farhelm accepts the request. Wait for the shell
before typing. Early keys, including Tab completion and Enter, are discarded. You need to type them again.

If opening fails, Dismiss returns to the previous tab. You can also switch tabs. A late success or failure leaves you
where you switched. If the host reports success but the tab hasn't appeared, you can dismiss the wait. The shell may
have already exited. Dismiss doesn't stop a shell that shows up later.

A temporary host outage covers the opening tab. The separate recovery card for a missing agent still replaces the whole
pane when no shell is listed.

## Open questions and possible follow-ups

None.

## PRs

- [#6913](https://github.com/scode/farhelm/pull/6913/changes) gives a new terminal tab the keyboard immediately.

## Checks run, reused and skipped

- A Linux test build caught a borrow error in the strip before any tests ran (`cb8f1c37-4321-4c79-8bcc-14ea72c28cdf`).
  The strip now copies the label before laying out the controls.
- The Linux recorder ran `cargo nextest run --locked -p farhelm-gui --lib` for terminal tabs, attached terminals, focus
  and the session header. All 634 selected tests passed in `4ab3b7de-be3d-4274-bdf5-21b8d32b8b67`. They cover both
  orders of the reply and session update, a pending permission request in chat, slow startup, failure, switching away, a
  missing tab, recovery and an unavailable host.
- Rust formatting, test delay checks, agent instructions and spec checks (386 warnings, no errors) passed. Reused
  changelog format and selected Markdown formatting from `683799c1` because only Rust and the separately checked archive
  link changed. Checked the archive link and ran `git diff --check`.
- Skipped the full suite and live agents. Simulated streams show which keys reach each program. No host or protocol code
  changed. The Linux run didn't exercise native macOS keyboard handling.

## Review gate

Opus High flagged Tab completion, a missing tab after success, host recovery, layout and remembered choices. I addressed
those and the scope review's findings on shared focus handling, the recovery card and the All tabs selection. Gemini 4
Neon High suggested shorter text and different hover help for a failed open. Both fixes passed the checks. Spec review
deferred to landing (#6855).

### Landing

#### What else landed

Nineteen plans landed together in this round, this one fifteenth. The others are `late-action-bell-notifications`,
`ready-checkout-and-cache-follow-ups`, `delete-jobs`, `confirm-trash-row`, `confirm-old-template`,
`confirm-tensorlake-key`, `import-losses`, `confirm-adopt`, `confirm-takeover`, `forget-host`, `uninstall-local-loss`,
`voice-send`, `claude-endpoint`, `expired-signin`, `sandbox-origin`, `linux-survivors`, `checkout-lifetime` and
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

`late-action-bell-notifications`, the first plan of this round, also changes what happens when a tab opens late. The
landing joined the two (#6913). After 20 seconds the opening tab says that the host didn't confirm the terminal in time.
It keeps discarding what you type until you dismiss it or switch. A shell that opens after that appears as a separate
tab. You then choose it yourself, even if you never left. If it fails after that, Notifications says why.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
nineteen plans of the round against each other and against what main gained. They found bugs to fix and nothing that
needs a decision from you. All fixes are in #6913:

- If the connection to a remote host broke before the answer came, the tab said that opening failed, even with the new
  shell already in the strip. It now says that the terminal may not have opened, and that it appears as a separate tab
  if it did. It says the same when the host reports that opening failed for certain, because Farhelm can't tell the two
  apart at that point. The session's header then gives the reason.
- On a Mac with **Skip session confirmations** on, Cmd+W right after the opening tab had disappeared, together with the
  agent's terminal, deleted the session without asking. It now asks first in that case, even with that setting on.
- Messages about uploads could stay hidden after a short outage.
- With many tabs, the All tabs menu could start on a row out of view.

There are new tests for the first two. The landing also wrote down, and tested, that the shortcut for closing a tab does
nothing while the opening tab is shown. On a Mac, Cmd+W there doesn't delete the session either. Use **Dismiss** once it
is offered, or switch tabs. More reviewers, who hadn't seen the first review, then read all the landing's fixes. They
showed that one more fix, for a tab closed before its open is answered, could never matter, so the landing took it out
again.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The report describes a success, a failure, and a success whose tab hasn't appeared. There are now two more cases: the
  host takes longer than 20 seconds, and Farhelm can't tell whether the tab opened. Both are described above.
- The rest still holds.

#### Leftovers

From the landing's review:

- Nobody tried this on a Mac. The executor and the landing had only Linux. That includes the fix for Cmd+W, which only
  tests cover.
- The website's pages on working in a session and on keyboard shortcuts don't mention the opening tab, that it discards
  typing, or that Cmd+W does nothing there. Only a docs refresh may edit them, so the landing left it. No note tracks
  it.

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
