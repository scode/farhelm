## What this was about

One mistaken click in Trash could permanently erase the only copy of work you hadn't committed or pushed. You asked to
name the checkout, explain the loss and start on Cancel.

## Things you should know

Delete and Retry now ask directly below the checkout, so the name and warning stay with the row even in a long list.
Focus starts on Cancel. Enter on Cancel and Escape both keep the checkout. Confirming leaves Trash open. A refresh can't
switch the request to a new row, and reconnecting the host invalidates the old confirmation.

Delete all still starts on Delete permanently and closes Trash on submission, even for a single checkout.

## Open questions and possible follow-ups

The bell's Retry now still immediately retries a cleanup that already failed. It requires a current failure on that
host. The decision covered Trash rows and kept the notice actions on their existing path. I'd consider asking there too
for consistency, since a retry can still erase files.

The session list guide still says a row deletes without asking. The next docs refresh should correct that line. Website
guide edits are reserved for the docs flow.

## PRs

- [#6897](https://github.com/scode/farhelm/pull/6897/changes) asks before deleting a checkout from its Trash row.

## Checks run, reused and skipped

On Ubuntu x86-64, `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(trash::|rail_notices::tests::)/)'` passed
all 107 tests at 19cde2f4 (run `fca1b643-f737-46e0-80dc-35e6e95972c4`). The new scrolling test initially failed because
the helper missed focus after the last Tab (run `78e4dd81-4848-401f-8937-679ce6f8837e`). It passed alone after the fix
(run `311dca89-e91b-4ebd-8c3f-f41e2e6bec32`) and in the combined run.
`python3 scripts/check-gui-goldens.py --scene '*trash*'` matched existing screenshots at 4a056e2d (run
`2cfe7eb0-d3a5-4caa-927d-a8db4ba5a69e`). The new question's visibility is covered by the scrolling test. Reused those
checks for unchanged behavior. After the screenshots, only tests, comments, Markdown and one refusal message changed.
After the combined run, only the archive link and that refusal changed. The test
`a_rows_answer_uses_the_latest_completed_listing` passed again at de47fadb with the final message (run
`5acbb4de-c7ac-4d59-a7ae-546d03e7ac85`). Formatting of Rust, changed Markdown and the new archive entry, test delay
rationales, changelog, instruction links and spec structure passed. The spec warnings concern unrelated rules and
references. Skipped filesystem deletion tests because the request and host cleanup are unchanged.

## Review gate

Opus High caught the risk of scrolling the warning out of view and a needless refusal during routine refreshes. Both are
fixed and covered. Gemini 4 Neon High suggested clearer wording when a checkout changes while the question is open.
Applied and retested. Spec review deferred to landing (#6855) under the approved plan.

### Landing

#### What else landed

Nineteen plans landed together in this round, this one fourth. The others are `late-action-bell-notifications`,
`ready-checkout-and-cache-follow-ups`, `delete-jobs`, `confirm-old-template`, `confirm-tensorlake-key`, `import-losses`,
`confirm-adopt`, `confirm-takeover`, `forget-host`, `uninstall-local-loss`, `voice-send`, `claude-endpoint`,
`expired-signin`, `new-tab-focus`, `sandbox-origin`, `linux-survivors`, `checkout-lifetime` and `close-restart-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `chat-malformed-requests-and-transcript` (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846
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

None of them changes the Trash dialog. `late-action-bell-notifications` changes other notifications in the same panel.
`confirm-old-template` and `confirm-tensorlake-key`, two later plans of this round, ask before other permanent deletions
in the same way.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
nineteen plans of the round against each other and against what main gained. They found that **Retry now** on a
notification about a failed cleanup still deleted without asking, although it deletes the same files as Retry in the
Trash row. The report lists this as a follow-up. A written rule that the plan had to keep says that the two behave
alike, including the question. So the landing decided on your behalf that **Retry now** asks too (#6897). The
Notifications panel closes, and the question names the checkout and starts on **Cancel**. If you'd rather have it retry
at once, that is a small follow-up.

Two new reviewers then read the whole plan again. Both agreed that your decision covers this. They found that the new
question stayed open after its checkout or host was gone. It now closes by itself. The landing also corrected a list in
the written rules, a few comments and a test that they pointed out. More reviewers, who hadn't seen the first review,
then read all the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The open question about **Retry now** in the bell is settled, see above.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The website's page on the session list still says that a Trash row deletes without asking. Only a docs refresh may
  edit it, so the plan and the landing left it. No note tracks it.

From the landing's review:

- If Farhelm can't read the list again while the question is open, confirming says that Trash changed. Nothing is
  deleted. The real reason is that the list couldn't be read. This plan added that check and its words. Nothing is lost,
  so the landing left it. Nothing tracks it.
- The help on **Retry now** doesn't say that it asks first, unlike the help on Retry in Trash. The question itself is
  clear, so the landing left it. Nothing tracks it.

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
