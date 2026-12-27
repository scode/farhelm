### What this was about

If you chose Save when closing Settings and started typing elsewhere, a delayed failure could pull you back to the
failed page. The next keystroke could land in the wrong field.

### Things you should know

- The
  [product council's seventh decision](https://github.com/scode/farhelm/blob/main/product-council/decisions/2026-12-26-settings-pages-keep-edits-review.md#L207-L219)
  was confident that the latest input should win. Even a click to glance at another page counts. Settings keeps your
  page, search, focus and typing in place. An accessible message names the problem and where to find it. You open that
  page yourself for the details.
- If you wait, Settings shows the affected page directly. Asking to close again while the save runs renews that request.
  Moving on alone doesn't prevent a successful close. Only the versions you approved are sent, and earlier successes
  stand when a later save fails.
- A credential can be saved even if delivery to some hosts fails. The message points to the list on Credentials while
  that list exists. Cancelling a later credential edit clears the list, so the message goes away too.

### Open questions and possible follow-ups

No decision needed. The plan left ordinary page Save scrolling and recovery of rejected checkout text to separate work.
A rejected checkout command can still be replaced by the stored value. Review also noted that the specified single-pane
layout at 620 pixels or less remains unimplemented. The minimum window width is larger, and this plan didn't change the
layout.

### The PRs

- [#7042](https://github.com/scode/farhelm/pull/7042/changes) keeps Settings where you moved while saving on close.

### Checks run, reused and skipped

- On Linux,
  `python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/settings::|prompt_tests::.*inline/)'`
  passed 645 tests at `06bb2741` (62d2b41e-f116-48cb-a34d-aef882b642b6). Controlled replies exercise search, typing, a
  renewed close, file selection, keyboard scrolling, delivery and the order of failures. Run
  `77d16df5-68bc-429a-921c-f1448755a71e` exposed a search that matched the supposedly hidden page and an obsolete
  expectation that waiting would leave a pending deletion hidden. Run `a4871079-a860-48bb-aac4-5aabb8774bc1` exposed a
  test answering fake requests out of order. After corrections the focused reruns passed
  (`6adc03f1-4c19-4ee9-a922-397f29c725e9` and `64e12930-5c8d-4d80-9403-320ffeff1312`), as did the final selection.
- Reused five Settings scenes from `0824085f` (`c4b47864-42d8-4b4d-9ef5-fd877aeab8f9`). `scripts/check-gui-goldens.py`
  matched the reference images for search, unsaved edits, an unseen failure and refused notification and custom agent
  saves. The subsequent wording changes affect only messages absent from those scenes.
- Formatting, spec, instruction, changelog, TODO and test-delay checks passed. The spec checker reported 374 warnings,
  none on the wording edits. Skipped unrelated runtime suites because only the Settings dialog and its inline question
  focus path changed.

### Review gate

Opus high findings were resolved, including keeping a failure visible when it is below the fold and clearing it on
Discard. Whole-plan spec review followed by independent delta reviews covered the delivery list, keyboard access and
real text layout. The last delta was clean. Gemini 4 Neon high suggested five wording fixes. All five were applied and
verified locally without changing the rules.
