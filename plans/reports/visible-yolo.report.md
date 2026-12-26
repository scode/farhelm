### What this was about

Pressing Enter on an agent in the session launcher could start it in YOLO while the form still showed Guarded. On a host
set to skip the YOLO question, the launcher could close before you saw the warning or had a chance to undo the switch.
The decision in triage was that the permissions you see must cover what you launch.

### Things you should know

When choosing an agent with Enter raises permissions, the first press selects it. You can change the mode or launch once
the new mode appears. A held Enter or a second press before the update appears cannot launch. This also covers the first
agent choice, which has no warning banner. When no mode is selected, including after a shell, the comparison starts at
Guarded. Switching to another Guarded agent still takes one Enter. Hosts that ask about YOLO still ask.

### Open questions and possible follow-ups

None for agent selection. The reviewer raised a separate possibility that a template might leave an unseen agent setup
behind the Command tab. They found no example. This plan covers Enter on an agent button and leaves switching tabs
unchanged.

### PRs

- [#6923](https://github.com/scode/farhelm/pull/6923/changes) Wait for a fresh launch action after a permission
  increase.

### Checks run, reused and skipped

- Recorded GUI library tests on Linux with four nextest slots and no retries. All 1,470 launcher and template tests
  passed at `0e9faaa6` (run `02809ed4-7242-4258-9c1e-2df67cbb0604`). Reused that coverage for unchanged template and
  launch paths. After review, all 78 launcher tests matching Enter, permission or hidden remembered mode passed at
  `59196aa8` (run `64efb9b5-e571-423b-b301-3ec99e6d5c0a`). The tests use a simulated helm with the host question
  disabled to check the outgoing launch.
  - `02809ed4-7242-4258-9c1e-2df67cbb0604` ran
    `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(launcher|templates)::/)'`
  - `64efb9b5-e571-423b-b301-3ec99e6d5c0a` ran
    `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/launcher::.*(enter|permission|hidden_remembered)/)'`
- GUI Clippy with warnings denied passed at `59196aa8`. Only the archive link changed afterwards. Rust formatting, test
  delay checks, changelog format, instruction checks, spec structure and whitespace checks passed. The spec checker
  reported 383 warnings. Repository-wide dprint flagged six files. The changed Markdown and the new archive entry pass
  separately. Left earlier archive entries and unrelated files alone because they predate this change.
- Skipped screenshots and unrelated suites because the change concerns keyboard dispatch and presentation timing without
  changing the layout.

### Review gate

Opus High reviewed the change. Corrected a needless second Enter for a hidden remembered mode, covered the default first
choice, reused the focus helper and clarified the docs. Verified the corrections locally and on the boat.

Spec review deferred to landing (#6855). Skipped the wording review because no in-app text changed.

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one second. The others are `sandbox-advice`, `template-mode-help`,
`shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `temporary-input`, `mac-tab-away`,
`busy-template-keys`, `resize-history`, `hold-yolo-to-checkout`, `invisible-chars-and-undo`, `ssh-signin-service-wait`,
`hooks-quiet-after-uninstall`, `startup-duplicate-and-version-recovery`, `mac-moved-app-and-retry-schedule`,
`mac-release-test-evidence`, `recipe-delete-keeps-snapshots`, `chat-restart-missing-folder-test`,
`mac-dictation-activation-modifiers` and `delete-empty-tensorlake-without-key`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- Two rounds ago: `settings-consent` (#6888), `interrupt-jobs` (#6895), `suspend-limits` (#6885), `restart-jobs`
  (#6886), `tab-job-lifetime` (#6891) and `replace-history` (#6894).
- The round before this one: `late-action-bell-notifications` (#6887, #6889 and #6892),
  `ready-checkout-and-cache-follow-ups` (#6860, #6862, #6878 and #6900), `delete-jobs` (#6896), `confirm-trash-row`
  (#6897), `confirm-old-template` (#6898), `confirm-tensorlake-key` (#6899), `import-losses` (#6901), `confirm-adopt`
  (#6906), `confirm-takeover` (#6902), `forget-host` (#6903), `uninstall-local-loss` (#6904), `voice-send` (#6905),
  `claude-endpoint` (#6907), `expired-signin` (#6916), `new-tab-focus` (#6913), `sandbox-origin` (#6911),
  `linux-survivors` (#6910), `checkout-lifetime` (#6908) and `close-restart-screen` (#6909).
- Changes to the instructions for agents and to their tools (#6931).
- TODO entries and follow-up plans (#6920, #6921 and #6928).

`hold-yolo-to-checkout`, later in this round, changes the same part of the launcher. The landing joined the two there
(#6930). Pressing Enter on an agent still waits when it raises permissions, until the new mode has been shown. The
answer to the YOLO question still launches only what the question showed. `invisible-chars-and-undo`, also later, sends
Undo and Redo through the same check.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, and read the code and tests for bugs. One more read all twenty-one plans of the round
against each other and against what main gained. They found nothing to fix and nothing that needs a decision from you.
The landing changed nothing after the review.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The report says that nobody found an example of a template that leaves an unseen agent behind the Command tab. There
  is one, see the leftover.
- The rest still holds.

#### Leftovers

From the landing's review:

- One path can still launch an agent in YOLO that you never saw. It takes a host that doesn't ask about YOLO, a launcher
  with no agent chosen, and a template sequence that picks an agent whose default is YOLO (Pi, OpenCode, Goose or a
  custom agent) and ends with a command template. The form then shows the Command tab. Pressing Enter on the Agent tab
  switches to it and launches in one press. Both reviewers found this by reading the code. Nobody ran it. It is older
  than this plan, and the plan covers only Enter on an agent button, so the landing left it. Nothing tracks it.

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
