## What this was about

A sequence could choose Codex with Guarded in one template, switch to OpenCode in the next and launch with YOLO before
you saw the change. A switch could also silently clear the model or effort you had picked.

## Things you should know

When the final automatic permission is less restrictive than an earlier one, New compares it with the most recent safer
mode and waits for a fresh Launch. In this example the warning shows Guarded → YOLO. Dismiss leaves OpenCode on YOLO.
Launch requests YOLO and the host can still ask for confirmation. Undo restores the starting draft. If you moved on,
Open launcher brings back the form and starts the eight seconds to undo.

An explicit mode on or after the last agent switch still wins unless a later template resets it to the default. A
sequence ending on Command keeps its own YOLO answer. Other lost choices appear in New or in one window notice if the
sequence starts out of sight.

## Open questions and possible follow-ups

None.

## PRs

- [#7113](https://github.com/scode/farhelm/pull/7113/changes) shows permission increases and dropped choices in template
  sequences.

## Checks

I ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Template sequence disclosure' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(templates::|launcher::|main_view_tests::)/)'`.
Four tests expected the wrong loss explanation in `27222502-2a7a-459c-8fc8-aa066a9abe29`. I corrected the wording and
expectations and added coverage. All 1,588 selected tests passed on the rerun at `79284738` in
`b2e97a9d-f888-4c3e-8981-016b6feb94e8`.

I also ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Template sequence disclosure' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(templates::.*sequence|main_view_tests::|launcher::escalation_tests::)/)'`.
All 78 selected tests passed at `79284738` in `7e152c11-d846-4d1a-8d8b-28df8d398bac`. All 78 passed again on the final
wording at `9633d9b1` in `95a82dbc-b7ba-468f-af24-2483407b5b35`. They include pressing Enter before the warning appears,
opening a parked form, Undo, a pending checkout preview and a refused launch.

I reused these results for the routing and comment changes because neither changes the GUI. I skipped unrelated suites
and live launches because the simulated helm records every create and the window tests inspect the visible and announced
text.

Rust and Markdown formatting, whitespace, TODO, agent instructions and changelog checks passed. The test delay check
timed out once and passed on retry. The spec checker reported 370 warnings and no errors.

## Review gate

Opus found that a second Enter could arrive before the warning reached the screen. I added a presentation check and
corrected how the notice explains dropped choices. Both spec reviewers found that reviews could miss the warning and
Undo rules. I updated the launcher review instructions and corrected a comment about warning timing. The follow-up spec
review passed at `98d33f01`. Gemini 4 Neon reviewed the wording. I clarified which permission was lost and when a notice
refers to unused agent settings. I verified these wording changes locally.

### Landing

A sequence of templates now stops and shows you when it ends with fewer permission checks than you picked, and says
which other choices it dropped.

This landed together with nine other plans. #7104 and #7105 also change the launcher, and #7105 shares the code that
finds a permission increase. Each still compares with the right earlier permission, and Undo brings back the right form.
Since this work was built, main had gained eight earlier plans (#7087, #7088, #7089, #7094, #7095, #7097, #7102 and
#7103), a change to the plan review page (#7115) and planning text. Only #7102 changes the launcher. It makes the
launcher ignore outdated folder checks, and Undo here can't bring one back. An independent reviewer compared all of
these and found no conflict in behavior. The only conflict was with #7105, in a code comment that both changed. I
combined the two. The code went in as delivered. In the TODO list it removes only this plan's entry.

I fixed the message about a dropped effort. It could blame the model when choosing another one wouldn't help:

- If the last agent has no effort setting at all, such as OpenCode, it now says that a later template changed the setup.
- If the agent has the setting but none of its models offers the level you picked, it now says that the model or agent
  doesn't support it. For example, Codex has no Max. This also applies when you use a template inside the launcher.

If another of the agent's models does offer the level, it still blames the model. I added tests for these cases and
checked that they fail without the fix. What gets launched didn't change.

The executor had already had the whole change reviewed against the rules. Two independent reviewers together read all of
it again here, and one found the first case. Fresh reviewers then checked my fixes one at a time. The first found the
second case. The next found that my wording could name an earlier template that didn't exist, and I corrected it. The
last found nothing more to fix.

One small thing remains. If you start a sequence outside the launcher and it later fails, the form comes back without
repeating what was dropped, because a window notice already said it. I left it because the rule for these notices
accepts it. It has no TODO entry, so it needs one if you want it changed. The only other things I left are three older
style warnings, described with the checks below.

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
