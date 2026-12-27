## What this was about

Pasting an invisible character could lock the wrapper prefix or wipe out Undo when the launcher or template editor
showed the character as a code. Clearing an edited prompt and loading the same text from a template could leave it
unprotected. You chose to distinguish what the user edited from what Farhelm loaded, even when they look identical.

## Things you should know

A pasted zero-width space shows as `<U+200B>`. You can keep typing. One Undo restores the selection's previous text,
including any literal codes elsewhere in an untouched field. Earlier edits remain undoable. Redo reapplies the paste.
Once you edit the field, complete codes stand for the characters they name.

A loaded initial prompt or wrapper prefix containing a character that needs spelling out stays read-only until cleared.
A template that supplies the same value loads it afresh. A template that leaves the field alone preserves its state.
Switching agents can still load the new agent's remembered prefix. Undo on the permission banner restores the old
draft's protections. Pasting over a selection also cancels a template waiting for the model list, even when the text
stays the same.

## Open questions and possible follow-ups

No decision remains. As agreed, a delayed paste from another Wayland app or a rare edit such as deleting part of an
emoji can still reset Undo. Extending Undo to those paths was outside this plan. The next docs refresh could mention the
loaded prompt lock in the template guide. Code PRs leave those pages to that refresh.

## PRs

- [#6936](https://github.com/scode/farhelm/pull/6936/changes) keeps pasted text editable and preserves Undo.

## Checks run, reused and skipped

I ran the GUI tests on Linux x86-64 through `python3 scripts/record-test-run.py` with
`cargo nextest run --locked -p farhelm-gui --lib -E` for the following groups, four slots and no retries.

- The launcher paste test reproduced the lost selection on the original implementation
  (`73133954-58b3-4ea5-bd0e-0ad5e3536816`). Two new tests assumed the wrong typing group
  (`efa52b9d-4d9d-44e0-ac13-1e7999031e09`). The focused rerun passed both and exposed a test counting scrolling twice
  (`ea8d5a42-aef1-4d3c-ba3a-327c8432576e`). The corrected caret test passed (`57322b54-e298-4257-ac08-b339839f5dda`).
- All 1,691 component, launcher and template tests passed at `2518279d` (`d1742b4b-0bcb-4a83-a035-2ca10d3ded96`). I
  reused the component and editor results because the later change only affects the launcher while a template waits. GUI
  Clippy with all targets and warnings denied passed at that revision.
- All 1,083 launcher and template dispatch tests passed at `844b9a5b` (`6ec3e6ae-f4a3-4296-be25-f8d7ef3beac8`). Only the
  new test's focus and selection checks changed after that. The final identical-paste case passed
  (`4e259332-e257-4854-8891-e15f28d2a823`).

`cargo fmt`, `dprint check`, the test delay and agent instruction checks, changelog format and `spec-for check` passed
(383 spec warnings). I skipped the full workspace and screenshot suites because the change concerns editing and
submission in these fields and changes no static layout.

## Review gate

Opus High found a caret that could scroll out of sight and a cancelled input method composition that could reinterpret
literal codes. It verified both repairs. The full spec review caught the waiting template case and three misplaced test
references. An independent delta review verified the fixes. I then checked its requested test assertions locally. No
in-app wording changed, so the wording review did not apply.

### Landing

#### What else landed

Twenty-one plans landed together in this round, this one twelfth. The others are `sandbox-advice`, `visible-yolo`,
`template-mode-help`, `shared-job-lifetime`, `confirm-batch-replace`, `visible-template-undo`, `temporary-input`,
`mac-tab-away`, `busy-template-keys`, `resize-history`, `hold-yolo-to-checkout`, `ssh-signin-service-wait`,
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

`hold-yolo-to-checkout`, just before this plan, and `ready-checkout-and-cache-follow-ups` (#6860, #6862, #6878 and
#6900) work with launches that wait for a checkout. This plan had changed how the launcher tells whether you edited the
form. The fix below covers those launches too.

#### The landing's review

The executor had already checked this plan against the written rules, and the rebase didn't change the plan's own edits.
One fresh reviewer took a second look. As a sample check of that shorter kind of review, two more shared all the written
rules between them. One more read all twenty-one plans of the round against each other and against what main gained. The
first reviewer found nothing. The two others both found the same bug, and nothing that needs a decision from you. If you
chose a folder or a session name that was already in the field, Farhelm took it for an edit. It then dropped a template
that was waiting for the model list, or canceled a launch that was waiting for its checkout. Nothing wrong was launched,
but the launch was lost. Choosing the same value again now changes nothing, as before this plan. There is a new test for
the template (#6936). Four more reviewers, who hadn't seen the first reviews, then read the landing's fixes. Two of them
found that this fix had missed one place. If you had answered "Start, and don't ask again on this host" and chose the
same name again while Farhelm looked up the folder, nothing started, and Farhelm said wrongly that your settings had
changed. The landing fixed that too, with a test (#6936). Two others then read the fixes that came from that. They found
no bug, and the landing corrected two comments they pointed out. Because the shorter review missed the first bug, the
landing will use full reviews for changes to how the launcher keeps its form.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- As you agreed, a delayed paste from another Wayland app, or a rare edit such as deleting part of an emoji, can still
  reset Undo.
- The website's page on templates doesn't mention that a loaded prompt with invisible characters is locked. Only a docs
  refresh may edit it. No note tracks it.

From the landing's review:

- If you edit a session name or a folder by hand and undo it, the old text returns, but the launcher still counts the
  field as edited. It then doesn't number the name, and changing the host doesn't fill in a new folder. That is older
  than this plan, so the landing left it. Nothing tracks it.
- No test covers the first fix for an ordinary launch that waits for its checkout. The tests cover a waiting template
  and the "don't ask again" answer. All three compare the form in the same way, so the landing added no third test.
  Nothing tracks it.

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
