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

### Landing

The line you're typing now stays in view while you compose text with an input method.

This landed together with two plans about hosts, #7091 (setup advice after Adopt) and #7092 (when Farhelm offers to
forget a container host). Neither changes the desktop interface's code. Since this work was built, main had gained only
the v0.48.1 release notes and planning text. The only conflict was in the TODO list, where I kept every other entry.

I changed nothing in the PR. An independent reviewer read the whole change against its goal and rules and found nothing
to fix. Another independent reviewer compared all three plans with each other and with what main had gained, and found
no conflict in behavior.

The tests simulate input-method events. Neither the executor nor I tried a real input method. The executor skipped it
because the change starts after the system delivers those events, and I relied on the same tests.

This landing adds no follow-ups about the change itself. The only other things I left are three older style warnings,
described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface and the helm with all three plans in
place. All 10,145 that ran passed (`82d47ebd-35e8-433d-b1eb-0c2067b191fc`). I then corrected the advice #7092 gives when
a container host's login shell exits without running Farhelm's command (its own report has the details). After that I
ran the helm's tests again on the final code, and all 2,893 passed (`a46151e9-2ca3-4b1d-a963-ca59b8221fcb`). The
correction doesn't touch the desktop interface, so its results still count. The first run skipped 21 tests that are
marked to be run separately, mostly benchmarks. Two of them need a real Mac.

The Rust linter passed for the desktop interface and the helm, and again for the helm after the correction. I allowed
three style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a roundabout
error check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they
are unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the reference screenshots because no screenshot shows text being composed and the other two plans don't change
what is drawn. I skipped the supervisor and protocol tests because no plan changes their code. I skipped the end-to-end
and installer tests because the unit tests cover the changed parts with stand-ins for SSH and the hosts. I used no live
hosts and ran nothing on a Mac because this round's test machine is a Linux machine with simulated hosts.

The spec check reported no errors and 370 warnings, all older. The formatting, whitespace, changelog, TODO and test
delay checks passed. While I was checking, main gained the final v0.48.1 release notes and a planning change (#7099).
Both are text only, so the test and linter results still count. Apart from those, main now matches the tree I tested.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-helm --lib
cargo nextest run --locked -p farhelm-helm --lib
cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
