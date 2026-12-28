### What this was about

On a Mac with Keyboard navigation off, the approval shortcut put focus on Copy ID, but Tab skipped the answer buttons
and the other requests waiting for approval.

### Things you should know

Once focus is inside an approval card, Tab and Shift+Tab now reach its buttons and the waiting request headers. Choosing
a header moves focus to Copy ID on that request. You can focus an answer during the brief pause after a card opens, but
pressing Enter then does nothing.

Tab can still leave the cards for the page. Over a dialog it stays in the cards, and a tunnel warning keeps its own
focus order. Tab from the page still skips ordinary buttons.

### Open questions and possible follow-ups

None.

### PRs

- [#7106](https://github.com/scode/farhelm/pull/7106/changes) Let Tab reach approval buttons on macOS.

### Checks run, reused and skipped

All 367 selected GUI tests passed at `81da5188` (`951f2cad-f676-4b3c-892d-7545af5067a2`). With the new cases, all 369
passed at `b380eab6` (`bd2f3da9-21ea-48d8-b163-0425dbb18474`).

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Approval cards and keyboard navigation' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(approvals|focus_tests|layers|prompt_tests|components::tests::button)::/)'
```

The Linux harness exercised both keyboard settings, Option-Tab, disabled controls, paused answers, page exit, dialog
isolation and the raised warning. I skipped a live Mac run because the platform setting reader is unchanged. I skipped
unrelated suites because only the focus coordinator's Tab walk changed. Rust and Markdown formatting, whitespace, test
delay, changelog and instruction checks passed. I reused the delay check from `259e1572` because only comments and
documentation changed afterward. The spec checker flagged an oversized document. After I shortened it, the checker
reported no errors. The final check reported 369 warnings. I reused the GUI results at `b380eab6` because only review
metadata changed afterward.

### Review gate

Opus High found two comments that described the old behavior. I updated both. The spec review found that the desktop
app's dependency on GUI focus and the approval guide's coverage of keyboard navigation were missing from the spec index.
I added both mappings and had the changes independently verified in a delta review. No in-app wording changed, so I
skipped the wording review.
