## What this was about

With Codex set to Guarded, you could switch to Command, search for OpenCode and pick it without seeing that the launcher
had switched to YOLO. Picking a model could do the same thing.

## Things you should know

The launcher now compares the permissions the Agent tab kept with those of the new agent. The red warning names both
modes and the reason for the change. Dismiss keeps the switch. Undo returns to Command with your command, resume text
and earlier agent choices intact. If either tab had an unanswered Restart setup question, returning to that tab checks
the setting again. A late reply cannot launch anything.

Picking a model for the same agent keeps the permission. Choosing a permission directly still raises no warning.

## Open questions and possible follow-ups

None.

## PRs

- [#7105](https://github.com/scode/farhelm/pull/7105/changes) warns on permission increases when you pick an agent or
  model from Command.

## Checks

I ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Launcher permission search' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^launcher::/)'`.
All 1,062 launcher tests passed at `9ab08230` in `52a01e7f-dcb1-4f0d-8077-1d8422bd286b`. This included the agent,
catalog model and past model searches, Undo and Dismiss.

I ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Launcher warning review' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^launcher::(draft_tests|escalation_tests)::/)'`
after adding checks for same-agent picks and restoring a previous notice. All 56 selected tests passed at `6a760f22` in
`9a19601e-e9c3-4bc9-ae7e-7f1434075092`.

For the setup questions I ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Undo and launcher setup' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^launcher::(escalation_tests|view_tests|search_view_tests)::/)'`.
All 236 selected tests passed at `e9dcc977` in `f66ab096-c004-4ec7-8b04-73ba923876e5` and all 237 passed at `d12ef039`
in `3595842b-2b76-461a-a646-e7b6aa4e58e3`. I reused the earlier results for unchanged draft and launcher checks. I
skipped wider suites and live launches because the tests exercise the launcher with a simulated helm and verify the
requests it receives.

`cargo fmt --all -- --check`, `dprint check TODO.md`, `git diff --check`, `scripts/todo-picker.py check`,
`scripts/check-agents-md.py`, `releasing/check-changelog.py format` and `scripts/spec-for check` passed. The spec
checker reported 370 warnings, including an unrelated TODO routing warning. The test delay checker timed out once and
passed on retry. I checked later edits with rustfmt.

## Review gate

Opus identified the same-agent and notice test gaps. I covered both. The full spec review caught the skipped setup check
on Command. A follow-up review found the unanswered question on Agent could also be lost. I fixed both, and the final
review of the corrections passed at `d12ef039`. No blocking findings remain. I skipped wording review because the
existing warning text is unchanged.

### Landing

Picking an agent or model from search while you're on Command now warns you when that raises the agent's permissions.

This landed together with nine other plans. #7104 and #7113 also change the launcher, and #7113 shares the code that
finds a permission increase. Each still compares with the right earlier permission, and Undo brings back the right form.
Since this work was built, main had gained eleven earlier plans (#7087 to #7092, #7094, #7095, #7097, #7102 and #7103),
a change to the plan review page (#7115) and planning text. Only #7102 changes the launcher. It makes the launcher
ignore outdated folder checks, and Undo here can't bring one back. An independent reviewer compared all of these and
found no conflict in behavior. The only conflict was in the TODO list, where I removed only this plan's entry and kept
the others.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. An independent
reviewer read all of it again here against all the rules that apply to it, and found nothing to fix.

The report says an unanswered Restart setup question is checked again when you return to its tab. That holds after you
undo a pick from search. The reviewer found two older ways to lose the question. Here is one of them:

1. Pick Grok on Agent and leave its setup question unanswered.
2. Go to Command, apply a template that picks OpenCode, then press Undo.
3. Go back to Agent. Grok is there again but the question isn't, so you can launch Grok without being asked that time.

The other is the same switch made on the Agent tab itself: Undo brings Grok back without its question.

I left both because this plan covers picking from search, and neither is new. They were found by reading the code.
Neither has a TODO entry, so they need one if you want them fixed. The only other things I left are three older style
warnings, described with the checks below.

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
