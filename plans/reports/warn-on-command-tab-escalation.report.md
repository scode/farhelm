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
