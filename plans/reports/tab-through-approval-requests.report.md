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

### Landing

On a Mac with Keyboard navigation off, Tab now reaches the answer buttons and the other waiting requests once focus is
on an approval card.

This landed together with nine other plans. #7108 changes where focus goes after you leave a card, and this one changes
where Tab goes inside it, so they don't affect each other. #7109's new Linux card has ordinary Open and Deny buttons,
which Tab reaches too. Since this work was built, main had gained nine earlier plans (#7087, #7088, #7089, #7092, #7094,
#7095, #7097, #7102 and #7103), a change to the plan review page (#7115) and planning text. None of it changes approval
cards. An independent reviewer compared all of these and found no conflict in behavior. The only conflict was in the
TODO list, where I removed only this plan's entry and kept the others.

I only rewrapped one long comment. The executor had already had the whole change reviewed against the rules. Because it
affects how you approve things, two independent reviewers together read all of it again here against all the rules that
apply to it. They found nothing to fix.

This landing adds no follow-ups about the change itself. The only other things I left are three older style warnings,
described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the helm, the supervisor and the
protocol with all ten plans in place. All 13,727 that ran passed (`39a5e22c-e0a8-4677-bd8a-86560041d437`). So did 196
tests of the command line tool (`64a650e9-50a5-409d-b852-a76893956a49`). I fixed #7101 and #7113 and made small edits to
#7098, #7106 and #7108 during these checks (their own reports have the details). After the last edit I ran the desktop
interface's and supervisor's tests again on the final code, and all 10,346 passed
(`bd6579cf-3ca4-458c-ab38-2c4cd29e0b6b`). None of those changes touches the helm, the protocol or the command line tool,
so their results still count. The first run skipped 34 tests that are marked to be run separately, mostly benchmarks and
helpers that other tests start. Two of them need a real Mac.

On an x86_64 Linux test machine, all 96 tests of applying templates and dismissing upload messages passed on the final
code (`fa29555f-4ac3-4750-9b1c-eaed002dc829`). With my two fixes taken out, the four tests that cover them failed, as
they should (`9a5ae573-d6b4-4650-87b7-b46a3422ffe1`). An earlier version of the new chat test failed because its setup
never put a link under the button (`4332a463-af25-4cea-9d43-12f0221f5c71`). It failed the same way in a longer run that
I then stopped (`0a105c41-e118-4301-8a2e-cb73c97d8075`). I corrected the setup.

The reference screenshots all matched (`a9ebe206-3761-41f1-a3f5-c41e5ac8f138`). I made my last edits after that run.
They change tests, the limit raised in #7098 and the wording of one message. No screenshot shows any of these.

The Rust linter passed for the whole project, and again for the desktop interface on the final code. I allowed three
style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a roundabout error
check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are
unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the end-to-end and installer tests because the unit tests cover the changed parts with stand-ins for the
hosts. I used no live hosts and ran nothing on a Mac because this round's test machines run Linux.

The spec check reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO and
instruction checks passed. The test delay check first stopped at its size limit. It passed after I raised the limit in
#7098, and its own tests passed too. While I was checking and merging, main gained a corrected Mac test of dragging the
window, the draft v0.48.2 release notes and planning text. None of that touches this work, so the results still count.
Apart from those, main now matches the tree I tested.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-supervisor -p farhelm-proto --lib
cargo nextest run --locked -p farhelm --bins --test spawn_cli
cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor --lib
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(upload_dismiss) | test(direct_sequence) | test(a_listed_model_takes_the_blame)
      | test(templates::apply_tests)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
