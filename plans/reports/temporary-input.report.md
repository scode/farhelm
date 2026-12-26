## What this was about

Dropping a file into a session gives the agent a copy even on the same computer. A reviewer worried that edits to the
copy could disappear. You chose to keep that behavior and explain why. Attachments let people refer to text, images,
documents and audio in a prompt without making temporary files themselves.

## Things you should know

Editing the copy leaves the original alone. Stop and supervisor restarts keep attachments, except when a restart
finishes an interrupted Delete. Deleting the session removes the copies. Even if a later step fails and Farhelm reports
the failure, the files can already be gone. This change adds no warnings, labels or Save controls.

A recording has separate protection. Even after the WAV uploads, Farhelm keeps the local recording until delivery to the
terminal or chat draft, or until the user discards it. Retrying a failed upload still takes another Send.

## Open questions and possible follow-ups

No decision needed. The separate `attachment-lifetime` plan covers what Delete and Replace ask before removing files.

## PRs

- [#6948](https://github.com/scode/farhelm/pull/6948/changes) clarifies temporary prompt copies and closes
  `local-file-drop-gives-copy.md`.

## Checks run, reused and skipped

The first spec check found the attachments document over budget. After tightening the affected rules, spec checks passed
with 382 unrelated warnings. Markdown formatting for the contracts and decision history, instruction checks and diff
whitespace checks passed. Verified the archived decision against the original. No checks reused or runtime tests run
because only prose and review records changed.

Commands at the final revision, with the original stack base abbreviated

- `git diff --check 79e037bb..HEAD`
- `dprint check CONTRACT/attachments.md CONTRACT/voice-dictation.md spec-lore/HISTORY.md`
- `python3 scripts/check-agents-md.py`
- `python3 -B scripts/spec-for check --warnings --diff 79e037bb..HEAD`
- `python3 -B scripts/spec-for check`

## Review gate

Opus High confirmed the recovery guarantees and flagged the size limit, quoted rules and a heading. I shortened the
text, preserved the quoted wording and made the heading explicit. Spec review deferred to landing (#6855). Skipped
user-facing text review because no in-app or CLI wording changed.

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one seventh. The others are `sandbox-advice`, `visible-yolo`,
`template-mode-help`, `shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `mac-tab-away`,
`busy-template-keys`, `resize-history`, `hold-yolo-to-checkout`, `invisible-chars-and-undo`, `ssh-signin-service-wait`,
`hooks-quiet-after-uninstall`, `startup-duplicate-and-version-recovery`, `mac-moved-app-and-retry-schedule`,
`mac-release-test-evidence`, `recipe-delete-keeps-snapshots`, `chat-restart-missing-folder-test`,
`mac-dictation-activation-modifiers` and `delete-empty-tensorlake-without-key`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- The round before this one: `expired-signin` (#6916), `new-tab-focus` (#6913), `sandbox-origin` (#6911),
  `linux-survivors` (#6910), `checkout-lifetime` (#6908) and `close-restart-screen` (#6909).

This plan changes only written rules. `mac-dictation-activation-modifiers`, later in this round, changes another rule
about dictation. The two agree.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). One reviewer did it, and
read the changes for mistakes. One more read all twenty-one plans of the round against each other and against what main
gained. They found nothing to fix in the rules and nothing that needs a decision from you. The landing corrected one
open report that still pointed to the report which this plan closes (#6948).

#### What changed in the report

- The checks in the report ran before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The report says that the plan `attachment-lifetime` covers what Delete and Replace ask before removing files. That
  plan is in the queue. It records why they need no warning of their own.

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
