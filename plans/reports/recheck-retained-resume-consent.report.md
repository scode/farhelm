### What this was about

You could turn Resume off, apply a template that answered No to the YOLO question for a new start command, then turn
Resume back on. Farhelm could take that No as an answer for the old resume command too, even if you had previously
answered Yes or left the question open.

Now the launcher keeps both commands and asks again before it will send them. While Resume is off you can still launch
the start command alone.

### Things you should know

If you had already answered No for both commands, turning Resume off and back on keeps that answer. A manual answer
counts even while Resume is off. A template that replaces both commands can still answer for both. Choosing Custom still
supplies Yes only while Custom is selected.

### Open questions and possible follow-ups

No decision needed.

### PRs

- [#7104 Recheck the YOLO answer when restoring Resume](https://github.com/scode/farhelm/pull/7104/changes)

### Checks run, reused and skipped

All 1,567 selected tests passed at dfda01d8 (run 8e6e9f25-7ae8-40ca-a01f-d561da72a86a). The selection excluded 5,703
tests. No runtime skips. Ran
`env CARGO_BUILD_JOBS=2 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Launcher and template replay' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(templates::) | test(launcher::)'`.
The new tests applied templates to the launcher, checked what a saved template would include and exercised the same
request builder as Launch.

Formatting, diff, instruction, TODO and changelog checks passed. The test delay audit timed out twice, then verified all
335 delays. The spec checker reported 370 warnings and no errors. The warning mentioning TODO.md concerns an unrelated
rule. No earlier runtime results reused. Skipped screenshot checks because no layout or text changed.

### Review gate

Opus found two gaps in the tests. They now exercise a manual answer by changing the selected option and show that the
hidden command needed a new answer before testing replacement. The full spec review found the delivered revision clean.
No in-app wording changed, so the text review did not apply.

### Landing

A No that a template gave while Resume was off no longer counts for the old resume command. Turn Resume back on and
Farhelm asks again.

This landed together with nine other plans. #7105 and #7113 also change the launcher. Undo in both of them brings this
unanswered question back with the rest of the form. Since this work was built, main had gained eleven earlier plans
(#7087 to #7092, #7094, #7095, #7097, #7102 and #7103), the v0.48.1 release notes, a change to the plan review page
(#7115) and planning text. Only #7102 changes the launcher, and it concerns folder checks. An independent reviewer
compared all of these and found no conflict in behavior. The change went onto the new main as delivered. In the TODO
list it removes only this plan's entry.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. An independent
reviewer read all of it again here against all the rules that apply to it, and found nothing to fix.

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
