## What this was about

Grok Build and the Antigravity terminal app keep calling their Farhelm hooks after uninstall. You chose to keep the
files because another installation might share them, and to make the commands succeed quietly when the program they name
is gone.

## Things you should know

An updated supervisor refreshes the files before starting each agent if hook setup is enabled. On a remote host,
updating the desktop alone won't do it. Until the files are refreshed, older commands can still fail after uninstall. If
you already uninstalled, you can remove the files manually if no other installation needs them. Uninstall still lists
the files it finds. Remote uninstall can miss a custom Grok folder, and local uninstall only sees a custom folder if the
shell points to it.

If the named program is missing or no longer executable, Grok gets no output and Antigravity gets an empty JSON object
and a newline. Errors from a program that actually runs still pass through.

## Open questions and possible follow-ups

The separate Goose report remains in the feedback queue. It concerns resuming conversations, outside this decision about
two agents' startup hooks.

## PRs

- [#6929](https://github.com/scode/farhelm/pull/6929/changes) keeps the two agents' hooks quiet after uninstall.

## Checks run, reused and skipped

- Checked
  [Grok Build's command rules](https://github.com/xai-org/grok-build/blob/2bdd1d6a6369de0e8c68132ea4539e9abd9e14a8/crates/codegen/xai-grok-pager/docs/custom-hooks.md)
  and [Antigravity's hook handler](https://antigravity.google/docs/hooks/?tab=cli). Grok uses `sh -c` for commands with
  shell syntax and Antigravity uses `sh` on Linux and macOS. The guard therefore works independently of the login shell.
  Versions checked were Grok Build 2.0.15 (public 1.0.106) and Antigravity 1.6.4.
- The Linux recorder ran `cargo nextest run --locked` for the supervisor, helm and Farhelm binary with filters for hook
  setup, process identity and uninstall. All 111 selected tests passed in `6dbb643d-5a84-4b97-bb1b-a7d535065ac4`. Reused
  those results from `d876a1d2` because the Rust code and tests are unchanged. Temporary programs verified arguments,
  input, output, exit status and process identity, including paths with spaces and quotes. Tests also checked an absent
  program, lost execute permission, a custom Grok folder, refreshing older files, keeping manual hooks and the local and
  remote uninstall notices.
- Rust formatting, test delay and instruction checks, changelog format, Markdown formatting and `git diff --check`
  passed. The spec checker initially rejected an oversized contract. After shortening the summary it passed with 383
  warnings. All three hook source files now route reviewers to the rules for identifying the agent.
- Skipped live vendor sessions and real uninstall to keep user settings intact. Tested the Mac layout with a stand-in
  forwarder on Linux because the worker runs Linux. Skipped the full suite because the change only affects the generated
  commands, which the focused tests execute directly.

## Review gate

Opus High reviewed the change. I corrected the contract size, evidence and wording. The three-part spec review found one
timing ambiguity in the decision history. I corrected it locally and reran the spec check. No user-facing app or CLI
wording changed, so the wording review did not apply.

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one fourteenth. The others are `sandbox-advice`, `visible-yolo`,
`template-mode-help`, `shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `temporary-input`,
`mac-tab-away`, `busy-template-keys`, `resize-history`, `hold-yolo-to-checkout`, `invisible-chars-and-undo`,
`ssh-signin-service-wait`, `startup-duplicate-and-version-recovery`, `mac-moved-app-and-retry-schedule`,
`mac-release-test-evidence`, `recipe-delete-keeps-snapshots`, `chat-restart-missing-folder-test`,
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

`uninstall-local-loss` (#6904) changes what Farhelm says about an uninstall, and `claude-endpoint` (#6907) how an agent
is started. Neither reads the hook files that this plan changes.

#### The landing's review

The executor had already checked this plan against the written rules, and the rebase didn't change the plan's own edits.
So one fresh reviewer took a second look at the main rules and at the whole change. One more read all twenty-one plans
of the round against each other and against what main gained. They found nothing to fix and nothing that needs a
decision from you. The landing changed nothing after the review.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- Until an updated supervisor starts an agent again, the old hook files stay as they are and can still fail after an
  uninstall. The plan keeps the files because another installation might share them.
- Remote uninstall can miss a custom Grok folder, and local uninstall sees one only if your shell points to it. The plan
  didn't change that.
- Goose conversations started by Farhelm still try to run it after an uninstall. That was outside your decision. The
  open report `goose-conversations-call-uninstalled-farhelm` tracks it.

From the landing's review:

- Nobody ran the new hooks with a real Grok or Antigravity. That Grok runs such commands through a shell comes from a
  public guide for an older version. If a newer version didn't, all its Farhelm hooks would fail. The checks with real
  agents would show it, and those run only on request. Nothing tracks it.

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
