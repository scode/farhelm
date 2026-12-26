### What this was about

Deleting a template returned focus to the top of the list. On a long list, the Undo button could spend all ten seconds
below the last visible row. The decision was to keep ordinary deletion immediate and make Undo visible.

### Things you should know

Undo stays below the scrolling list. Both the notice and Delete's hover help explain that you have about ten seconds.
Closing Templates ends the offer and another deletion replaces it. Review also caught that if another template takes the
name, the refusal could be out of view. The reason now appears beside Undo while it is available. The timing explanation
has a screen reader label.

### Open questions and possible follow-ups

None.

### PRs

- [#6947](https://github.com/scode/farhelm/pull/6947/changes) keeps Undo in view after deleting a template.

### Checks run, reused and skipped

- On Linux the recorder rejected a bare filter before execution (no run ID). All recorded runs used four slots and
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(FILTER)'`.
  - `templates::leave_tests` (138faf5c-dd7c-4506-93f1-340119b9c5ec) passed 38 of 39. The new test saw no request, likely
    because the editor did not fit for the first click.
  - With more room for Delete before resizing to 720 × 560,
    `templates::leave_tests::undo_stays_in_view_above_the_fold_of_a_long_list` (fe75321e-3bf5-42b4-88c1-e04a8874fce3)
    passed alone. It checks the offer, refusal and accessible explanation.
  - `templates::` (c888b9c1-8b05-4d3a-9893-4e4e638a7ef2) passed all 492 tests, including replacement, closing and
    expiry. Both passing runs used `ba5f5f16414b`. Only the archive link changed afterward, so those results still
    apply.
- Rust formatting, whitespace, test delay rationales, instruction links, changelog format and spec structure passed with
  382 spec warnings. Markdown formatting passed for the changed material. The full archive check found older formatting
  differences outside this entry, which the archive rules preserve.
- Skipped unrelated suites and screenshot comparisons because the change is confined to Templates and no saved scene
  shows the offer or Delete tooltip.

### Review

Addressed all six Opus High findings, including keeping long names readable and exposing the deadline to screen readers.
The Antigravity wording review found no issues. Spec review deferred to landing (#6855).

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one sixth. The others are `sandbox-advice`, `visible-yolo`,
`template-mode-help`, `shared-job-lifetime`, `confirm-batch-replace`, `temporary-input`, `mac-tab-away`,
`busy-template-keys`, `resize-history`, `hold-yolo-to-checkout`, `invisible-chars-and-undo`, `ssh-signin-service-wait`,
`hooks-quiet-after-uninstall`, `startup-duplicate-and-version-recovery`, `mac-moved-app-and-retry-schedule`,
`mac-release-test-evidence`, `recipe-delete-keeps-snapshots`, `chat-restart-missing-folder-test`,
`mac-dictation-activation-modifiers` and `delete-empty-tensorlake-without-key`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- The round before this one: `import-losses` (#6901), `confirm-adopt` (#6906), `confirm-takeover` (#6902), `forget-host`
  (#6903), `uninstall-local-loss` (#6904), `voice-send` (#6905), `claude-endpoint` (#6907), `expired-signin` (#6916),
  `new-tab-focus` (#6913), `sandbox-origin` (#6911), `linux-survivors` (#6910), `checkout-lifetime` (#6908) and
  `close-restart-screen` (#6909).

`confirm-old-template` had landed before this plan was started. It asks before deleting a template that Undo can't
restore. An Undo that is already on offer keeps its time when you cancel that question.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). One reviewer did it, and
read the code and tests for mistakes. One more read all twenty-one plans of the round against each other and against
what main gained. They found two things to fix and nothing that needs a decision from you. Both are in the Undo notice
(#6947):

- Its first line was larger than the rest, because it had moved out of the scrolling list, which sets the size. It has
  the old size again.
- In a small window, a long name with a refused Undo needs more room than the notice may take. You couldn't scroll to
  the end of the reason with the keyboard. Page Down on **Undo** now does it. There is a new test for this.

Four more reviewers, who hadn't seen the first reviews, then read the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the landing's review:

- Nobody looked at the notice in the running app after these fixes. The tests check its place, its text and the
  scrolling, not its size. None of the reference pictures shows it. Nothing tracks it.
- If you press **Undo** just before the ten seconds end and it is refused, the reason soon moves from the notice to the
  line under the list. With a long list you have to scroll to see it. It was no better before this plan, so the landing
  left it. The open report `refused-template-save-reason-hidden` describes the same problem for a refused save.
- The website's page on templates doesn't say that deleting another template ends Undo. Only a docs refresh may edit it,
  so the landing left it. No note tracks it.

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
