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

### Landing

If you choose Save while closing Settings and then move on, a save that fails no longer takes you away from what you are
doing. Settings stays open and says which page has the problem. If you wait, it shows you that page, as before.

This was the only plan in the round. Since the work was based, main had gained the quiet exit for agent listings piped
into `head`, the check on rule citations, and a new TODO entry with its planning notes. None of them touches Settings.
The one conflict was in `TODO.md`, where this change and main had removed neighboring entries. I kept all the removals.
The landing changed nothing else in the pull request.

An independent spec reader found nothing that had to be fixed, and traced every way a closing Save can stop. The reader
relied on the executor's review for rules in areas this change doesn't affect. A separate review of how this change and
main interact also found nothing.

The spec reader noted three small things, which I left as they are:

- Settings can briefly say the same thing twice. Say you choose an import file while the closing Save is still running,
  then press Close again, and the save fails. Settings shows the failed page with its error, and also the line "Save
  failed. See Checkouts." when you are already on Checkouts. It goes away when you leave the page and come back, or
  change the field. I left it because it is rare and harmless, and fixing it means changing reviewed code. It would be a
  small follow-up.
- "Changes need saving. See Checkouts." stays up while you are on Checkouts, until you save or discard that change. It
  is true and explains why Settings didn't close, so whether to hide it there is a matter of taste.
- The written rule that lists which dialogs let you scroll their notices with the keyboard doesn't mention Settings yet
  (R-73S9R). The rule isn't wrong, only incomplete. Even that one-line edit would have called for another spec review,
  so I left it for the next change to that file.

Separately, the Rust linter currently fails on main. The cause is one line in a chat test added by #6960 on 2026-12-26,
which this plan doesn't touch. I left it because it is unrelated to this work. The app is not affected, but the lint
check will fail until someone fixes that line.

On the test worker (arm64 Linux), all 7,150 of the desktop interface's library tests passed on the rebased change (run
`9322f925-d378-4e68-9947-e04763164e82`). The executor had run only the Settings tests and the inline question tests. The
other 19 only run on request: benchmarks, picture tools and one slow check of how chat rows are drawn, which this change
doesn't touch.

The linter failed on the line described above. With only that lint allowed, it passed for the whole interface crate, so
this change adds no lint errors.

The spec check reported no errors, and its 374 warnings were already on main. The formatting, whitespace, changelog,
instruction, TODO and test delay checks passed. After these ran, main gained only the TODO entry and its planning notes.
I repeated the spec, instruction and TODO checks on top of that. Main now matches the tested tree.

I reused the executor's comparison of five Settings screens with their reference pictures (run
`c4b47864-42d8-4b4d-9ef5-fd877aeab8f9`). It ran before the final wording fixes, which the executor reports change only
messages those screens don't show. The interface code hasn't changed since delivery. I skipped the other test suites
because nothing outside the desktop interface changed.

```sh
python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-gui --lib
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check --warnings
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed-Markdown>
cargo fmt --all -- --check
git diff --check <base> <tip>
```
