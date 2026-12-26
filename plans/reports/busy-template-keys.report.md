## What this was about

If you pressed Cmd+X on Mac or Ctrl+Shift+X on Linux while Farhelm was busy launching a session or changing a host, the
template shortcut silently failed. The name you typed and Enter could reach the open terminal and even approve an
agent's permission request. You chose to keep those keys inside the shortcut until Enter or Escape.

## Things you should know

Farhelm now says why the launch sequence is unavailable, including while it prepares a quick launch. It discards what
you type while that message is up. Enter or Escape dismisses it without launching anything, even if the first launch
finished while you typed. Wait for the operation to finish and start the shortcut again.

Clicking, switching windows or opening a dialog still ends keyboard capture. If a failed New form is the only thing
waiting, the shortcut still brings back that form with its draft.

## Open questions and possible follow-ups

None for this refusal. Handling unexpected keys after a shortcut starts successfully is a separate scheduled plan,
`invalid-template-keys`.

## PRs

- [#6924](https://github.com/scode/farhelm/pull/6924/changes) keeps refused template shortcuts out of the terminal.

## Checks run, reused and skipped

- The Linux test recorder ran `cargo nextest run --locked -p farhelm-gui --lib` with filters for templates, launcher
  entry, keyboard actions, focus and the shortcut bar. In `f41d7371-e07d-4c5c-b8eb-c3b0167958d1` one new test expected
  an earlier keystroke to be counted twice. With the count corrected, it passed alone in
  `e6355511-d982-455b-958c-c23eb263c5a8`. All 648 tests passed in `80588df7-43e1-4ba3-8925-b31a109dac74`.
- After the label change, all 128 affected tests passed in `edb2c47d-3c57-4715-8758-1626038810a1`. Reused the other
  results from `41b70d04` because only that label, its assertion and an archive link changed. The tests cover a focused
  terminal, holding Enter or Escape, a launch finishing mid-name and a host change with a waiting form.
- Rust formatting, test delay checks, agent instructions, spec checks (383 warnings, no errors) and `git diff --check`
  passed. Reused Markdown and changelog checks for unchanged specs and fragment.
- Skipped a live agent and the full suite. The simulated terminal records exactly which keys reached it. The worker ran
  Linux, so the Mac shortcut was not exercised on macOS.

## Review gate

Opus High caught the input count mistake and suggested sharing the existing wait message, clarifying the rules and
covering host changes. All addressed. Gemini 4 Neon High recommended naming the unavailable launch sequence in the
message. Applied and tested. Spec review deferred to landing (#6855).

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one ninth. The others are `sandbox-advice`, `visible-yolo`,
`template-mode-help`, `shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `temporary-input`,
`mac-tab-away`, `resize-history`, `hold-yolo-to-checkout`, `invisible-chars-and-undo`, `ssh-signin-service-wait`,
`hooks-quiet-after-uninstall`, `startup-duplicate-and-version-recovery`, `mac-moved-app-and-retry-schedule`,
`mac-release-test-evidence`, `recipe-delete-keeps-snapshots`, `chat-restart-missing-folder-test`,
`mac-dictation-activation-modifiers` and `delete-empty-tensorlake-without-key`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- Two rounds ago: `restart-jobs` (#6886), `tab-job-lifetime` (#6891) and `replace-history` (#6894).
- The round before this one: `late-action-bell-notifications` (#6887, #6889 and #6892),
  `ready-checkout-and-cache-follow-ups` (#6860, #6862, #6878 and #6900), `delete-jobs` (#6896), `confirm-trash-row`
  (#6897), `confirm-old-template` (#6898), `confirm-tensorlake-key` (#6899), `import-losses` (#6901), `confirm-adopt`
  (#6906), `confirm-takeover` (#6902), `forget-host` (#6903), `uninstall-local-loss` (#6904), `voice-send` (#6905),
  `claude-endpoint` (#6907), `expired-signin` (#6916), `new-tab-focus` (#6913), `sandbox-origin` (#6911),
  `linux-survivors` (#6910), `checkout-lifetime` (#6908) and `close-restart-screen` (#6909).
- Changes to the instructions for agents and to their tools (#6931).
- TODO entries and follow-up plans (#6920, #6921 and #6928).

`new-tab-focus` (#6913) also discards what you type for a moment, while a new terminal tab opens. The two don't get in
each other's way. The shortcut still works from such a tab. `invalid-template-keys`, which the report names, is still in
the queue.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, and read the code and tests for bugs. One more read all twenty-one plans of the round
against each other and against what main gained. They found nothing that needs a decision from you and nothing to fix in
what the plan does. The landing corrected one written rule, which still said that the message always shows how to
continue, and a description in the code (#6924). Four more reviewers, who hadn't seen the first reviews, then read the
landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the landing's review:

- The website's pages on templates and on keyboard shortcuts don't mention the new message, or that only Enter or Escape
  on the keyboard ends it. Only a docs refresh may edit them, so the landing left them. No note tracks it.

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
