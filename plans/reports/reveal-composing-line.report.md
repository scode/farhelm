### What this was about

When you use an input method in a growing text box, the line you're editing can wrap out of view before you commit the
text. Cancelling can also move that line above the form. This happened in dialogs and when answering an agent's
question.

### Things you should know

Starting, revising or cancelling composition now scrolls the form just enough to show the typing line. You can still
scroll away between edits. Moving the caret alone or replacing the draft from the application leaves that scroll
position alone.

The plan quoted an earlier version of the rule. I kept the newer provision that brings an answer back into view when a
permission request appears or changes above it.

### Open questions and possible follow-ups

None.

### PRs

- [#7090](https://github.com/scode/farhelm/pull/7090/changes) Keep the typing line visible during composition.

### Checks run, reused and skipped

All 1,407 selected desktop tests passed at `f69e099f` (`43c5a90f-acd3-42ab-84d9-f3daab251305`). With the new dialog and
answer tests, all 1,409 passed at `59ca5dba` (`265d1b6f-046f-418b-b5d1-12b85f4e7e63`). I reused those results because
only comments and a test changed afterward. The final dialog and question run at `4b8ba64a` passed all 98 tests
(`f2704e9e-b770-44fb-83bc-548b15c8c771`).

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Text fields, forms and direct agent editors' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(components|direct_agent)::/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Composition, replacement and scrolling' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^components::tests::dialog::/) | test(/^direct_agent::tests::questions::/)'
```

The tests used real text layout and simulated input-method events, including Linux cancellation. They covered revisions
of equal byte length that wrap differently, manual scrolling, caret movement and replacing marked text. I skipped live
input methods and unrelated suites because the change starts after the platform delivers those events. Formatting,
whitespace, test delay, changelog and instruction checks passed. The spec checker reported 370 warnings and no errors.

### Review gate

Opus High identified a missing test for replacing marked text and comments that needed updating. I addressed both. The
full spec review found one missing reference to that test. I added and verified the reference locally. This was the only
change after the 98-test run. No in-app wording changed, so I skipped the wording review.
