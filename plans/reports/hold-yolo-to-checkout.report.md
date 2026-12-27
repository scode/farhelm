## What this was about

A host that asks before launching in YOLO mode offers **Start, and don't ask again on this host**. While that question
was open, a reconnect could change the checkout folder even for the same repository and session name. The permanent
answer could then change the host preference and launch in the new folder. You chose to hold that answer to the same
folder as the two one-time answers.

## Things you should know

Farhelm checks the folder before saving and again before launching. If it has already changed, nothing is saved or
launched. If it changes during a successful save, Farhelm tells you the host will now start YOLO sessions without
asking, leaves the setting in place and stops the launch. Review the new folder before pressing Launch again.

You can edit or close the form while the first check waits for the folder. Once the save starts, the form stays open
until the reply. If another folder check is pending then, you can already see that the setting was saved. Only an answer
that actually wakes the host after the launcher said it would allocate a folder on wake can start in a different folder.
An independent reconnect doesn't get that exception.

## Open questions and possible follow-ups

No decision needed. At the next docs refresh, I'd update the YOLO confirmation section of Start a session to explain
when Farhelm checks the folder and when the host preference can survive a canceled launch. Guide changes belong to the
separate docs flow.

## PRs

- [#6930](https://github.com/scode/farhelm/pull/6930/changes) keeps permanent YOLO approval tied to the original
  checkout.

## Checks run, reused and skipped

All 999 launcher tests passed on Ubuntu x86-64 at 4164694f with
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^launcher::/)'` (run `c2545649-70ff-4e33-bd77-effd2da504b1`).
They cover changes before and during the save, the same folder on a new connection, wake, failed previews and saves,
focus, edits, templates and closing the form.

The first checkout, wake and YOLO selection at 7c5eb069 passed 156 of 161 (run `9463967d-83c7-4ea7-91c0-354440f2a7bf`).
Five new tests missed the launch history read when the form reopened. The first repair at 813b0772 introduced a new
checkout configuration revision too early and all five still failed (run `c9ffb559-a206-4ec8-95ff-5717edc0c2bf`). After
isolating that read from the revision change, the five passed at dc563345 (run `7f5c46f5-4f74-4fb2-9059-6dfb8bc045fe`)
and in the 996 launcher tests (run `dafb2f9d-bda3-48d3-8c19-1bb0ae1ed5d9`).

Focused tests passed for repeated choices at fc665525 (two cases, `938578ce-7320-4245-8453-d8dd03a3a6c8`), after a
refusal at 3fbbf975 (`f71be7a6-8a45-4e5b-8fc3-19c4bfc726c2`) and after automatic folder numbering at 4164694f
(`80997f73-d825-4763-b93f-60efa3419568`).

The focused runs used the same command with these `-E` filters in order.

- Initial selection `test(/^launcher::(checkout_tests|yolo_tests|wake_tests)::/)`
- Both five-case retries
  `test(/^launcher::(checkout_tests|yolo_tests)::(a_failed_preview_stops_the_permanent_answer_before_saving|closing_before_the_preview_cancels_stop_asking_silently|editing_before_the_preview_cancels_stop_asking|stop_asking_rechecks_the_folder_after_saving|stop_asking_refused_after_preview_keeps_the_question)$/)`
- Repeated choices `test(/^launcher::checkout_tests::choosing_yolo_again_/)`
- After refusal `test(=launcher::checkout_tests::choosing_yolo_again_keeps_the_saved_notice)`
- Automatic numbering `test(=launcher::checkout_tests::automatic_numbering_preserves_the_saved_notice)`

Formatting, changelog, instruction links, test delay rationales and spec structure passed. The spec checker reported 382
warnings, none about the rules changed here. No earlier test results were needed. The tests drive the real launcher with
a simulated host so they can hold replies at precise points. I didn't change a live host preference or start a real YOLO
session. I skipped unrelated suites and screenshot comparisons because the change is confined to launcher behavior and
no captured scene changes.

## Review gate

Opus High found that an edit could hide a successful save, a failed folder check could give a misleading reason and
template presses could be ignored before saving. I corrected those cases and added regression coverage.

The full spec review and follow-up reviews caught cases where choosing YOLO again without editing the form could dismiss
the question or hide the save and refusal, even after Farhelm automatically tried the next folder number. I fixed them
and verified the changes via delta review. The final review was clean. Gemini 4 Neon found no wording issues.

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one eleventh. The others are `sandbox-advice`, `visible-yolo`,
`template-mode-help`, `shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `temporary-input`,
`mac-tab-away`, `busy-template-keys`, `resize-history`, `invisible-chars-and-undo`, `ssh-signin-service-wait`,
`hooks-quiet-after-uninstall`, `startup-duplicate-and-version-recovery`, `mac-moved-app-and-retry-schedule`,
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

`visible-yolo`, earlier in this round, changes the same part of the launcher. The landing joined the two (#6930).
`invisible-chars-and-undo`, the next plan, changes how the launcher decides that a form has changed, which this plan
relies on. The landing fixed that there (#6936).

#### The landing's review

The executor had already checked this plan against the written rules. The landing checked it again in full after the
rebase. Two reviewers shared the written rules between them, and read the code and tests for bugs. One more read all
twenty-one plans of the round against each other and against what main gained. They found one thing to fix and nothing
that needs a decision from you. If your answer saved the setting and then woke the host, and the launch stopped after
that, you saw only why it stopped. Farhelm now also says that the setting was saved. There is a new test for this
(#6930). The gap is older than this plan, but the plan promises to report both. Four more reviewers, who hadn't seen the
first reviews, then read the landing's fixes. One of them found one more such case: the launch could also stop after the
host was awake, for example because you had deleted the custom agent meanwhile. Farhelm says that the setting was saved
there too, with a test. Two others then read the fixes that came from that. They found no bug, and the landing corrected
two comments they pointed out.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The website's page on starting a session doesn't say when Farhelm checks the folder, or that the setting can stay
  saved when the launch is canceled. Only a docs refresh may edit it. No note tracks it.

From the landing's review:

- If your answer saved the setting, the launch went out and the host then refused it, the form comes back with only the
  refusal. It doesn't say that the setting was saved. That is older than this plan, and the rule promises the message
  only until the next launch, so the landing left it. Nothing tracks it.
- While Farhelm looks up the folder after saving, the form says that the host will now start YOLO sessions without
  asking, above a question that still says it asks. That lasts only as long as the lookup, so the landing left it.
  Nothing tracks it.
- If you press the permission mode that is already chosen while the setting is being saved, the reply says that your
  session settings changed, although they didn't. That is older than this plan, and nothing wrong is launched, so the
  landing left it. Nothing tracks it.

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
