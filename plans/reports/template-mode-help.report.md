### What this was about

Save as template showed a mode beside Approvals even when the box was unchecked. It was easy to read Guarded as a
promise about the next launch. The decision was to explain what the checkbox saves and leave its behavior alone.

### Things you should know

A hint beside Approvals now says that leaving it unchecked leaves the mode unspecified. Hover over the checkbox or use a
screen reader for the two cases. New keeps the mode shown unless switching agents resets it. Launching the template
alone by name uses the agent’s default, Guarded where available and YOLO otherwise. Checking the box saves the mode
shown.

### Open questions and possible follow-ups

None. The earlier fix for direct shortcuts is already on main.

### PRs

- [#6927](https://github.com/scode/farhelm/pull/6927/changes) explains the checkbox in Save as template.

### Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui -E 'test(/templates::|launcher::/)'` with four slots and no
  retries passed all 1,468 selected tests (cb450dce-c037-4fb2-92a7-86cccac25ffc). They cover checked and unchecked
  saves, visible New and direct launches.
- On the first run (bb443079-bf8f-42c8-b00e-c3e63e83719e) a paragraph pushed controls out of reach in eight tests. All
  eight passed with the inline hint. In that focused run (1cd656e1-0426-4864-8aed-663e0d514953) the new test counted a
  delayed folder lookup alongside the save. It passed alone after accounting for that read
  (b9e5543f-1db8-421b-8fa0-1279abebcb9a), then in the full selection above.
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` captured 822 images (060a12bd-823f-40ca-9d9f-72ee0b1c262c).
  I inspected and refreshed four references showing the hint after undo and a refused launch in both themes.
- I reused the 1,468-test run, screenshot run, `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`,
  workspace Rust formatting, instruction, spec structure, test delay and changelog checks from 9730dff3. They passed
  with existing spec warnings. Only the screenshot references, archive link and tooltip strings in the code and test
  changed. No screenshot shows the tooltip. I checked Markdown formatting on the index, outcomes and archive addition.
- On the final revision, whitespace, formatting of both Rust files and the affected test passed
  (12f5bff2-29b3-4751-b831-6488f11dde2b, four slots, no retries).
  `cargo nextest run --locked -p farhelm-gui -E 'test(=templates::save_tests::approvals_explains_the_omission_and_saves_the_mode_on_request)'`
  I skipped live agent launches because launch behavior is unchanged.

### Review gate

Opus High caught the exception when switching agents and suggested naming the YOLO fallback, testing the omission
wording, updating the comments and refreshing the screenshots. All are covered. Gemini 4 Neon High recommended “session
launcher” to include Clone and Restart with, examples of modes and a reference to direct launches. The tooltip now
includes shortcuts alongside launching by name. Spec review deferred to landing (#6855).

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one third. The others are `sandbox-advice`, `visible-yolo`,
`shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `temporary-input`, `mac-tab-away`,
`busy-template-keys`, `resize-history`, `hold-yolo-to-checkout`, `invisible-chars-and-undo`, `ssh-signin-service-wait`,
`hooks-quiet-after-uninstall`, `startup-duplicate-and-version-recovery`, `mac-moved-app-and-retry-schedule`,
`mac-release-test-evidence`, `recipe-delete-keeps-snapshots`, `chat-restart-missing-folder-test`,
`mac-dictation-activation-modifiers` and `delete-empty-tensorlake-without-key`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- Two rounds ago: `suspend-limits` (#6885), `restart-jobs` (#6886), `tab-job-lifetime` (#6891) and `replace-history`
  (#6894).
- The round before this one: `late-action-bell-notifications` (#6887, #6889 and #6892),
  `ready-checkout-and-cache-follow-ups` (#6860, #6862, #6878 and #6900), `delete-jobs` (#6896), `confirm-trash-row`
  (#6897), `confirm-old-template` (#6898), `confirm-tensorlake-key` (#6899), `import-losses` (#6901), `confirm-adopt`
  (#6906), `confirm-takeover` (#6902), `forget-host` (#6903), `uninstall-local-loss` (#6904), `voice-send` (#6905),
  `claude-endpoint` (#6907), `expired-signin` (#6916), `new-tab-focus` (#6913), `sandbox-origin` (#6911),
  `linux-survivors` (#6910), `checkout-lifetime` (#6908) and `close-restart-screen` (#6909).
- Changes to the instructions for agents and to their tools (#6931).
- TODO entries and follow-up plans (#6920, #6921 and #6928).

The report says that direct shortcuts already start from the built-in defaults on main. That is `fresh-template-base`,
which had landed before this plan was started. The new text agrees with it. Nothing else that landed changes what the
checkbox saves.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). One reviewer did it, and
read the code and tests for mistakes. One more read all twenty-one plans of the round against each other and against
what main gained. They found nothing to fix and nothing that needs a decision from you. The landing changed nothing
after the review.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

The report has none. The landing leaves nothing else.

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
