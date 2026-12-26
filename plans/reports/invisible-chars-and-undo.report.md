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
