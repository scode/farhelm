### What this was about

With confirmations skipped, holding Stop on marked sessions could close a terminal that opened during the click. The
marked bar and combined menu now ignore that release. Click again to act on the updated selection.

### Things you should know

The same protection covers Delete, Restart/Replace, Stop and suspend, Suspend and Resume. A changed title alone can cost
a click. An unchanged redraw keeps the click. If a restart or activity check finishes before the screen updates, the
click still excludes the sessions or hosts shown as busy. Other eligible targets can proceed.

### Open questions and possible follow-ups

Restart/Replace can already look available while every eligible marked session is restarting. A second click sends
nothing. Consider disabling it with an explanation until a session is available. This plan kept the existing
availability rules and addressed what a click can authorize.

### PRs

- [#7498](https://github.com/scode/farhelm/pull/7498/changes) protects marked actions when the offer changes during a
  click.

### Checks run, reused and skipped

All 269 focused GUI tests passed on Linux, including 13 new cases on the bar and menu. Run
`8269a394-ced2-4c11-bc9b-4597eb7e95f7` used
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^session_list::bulk/) | test(/^session_list::marking_tests::/)'`.
The draft reused that run and the spec check from `3806595b` because only the commit message changed. Rust formatting,
changed Markdown formatting, test delay, changelog and instruction checks passed. The draft reused those checks from
`d32d03f8` after a spec wording correction and a fresh format check of that file. The full Markdown check flagged five
unchanged Mac test guides and the triage archive. Those files are outside this fix. No broader runtime suite ran because
the change is confined to the desktop app's handling of marked actions.

### Review gate

Opus verified the fixes, including a missing explanation for another marked session on a busy host. The whole change
received spec review, followed by a local wording correction clarifying which activity checks exclude a host. The
user-facing text review was skipped because no interface wording changed.

### Landing

The Claude work on main made it possible to tell two runs apart even when both had already exited with the same status.
Both cross-plan reviews found that a Restart waiting behind another session could act on the newer run. The landing fix
checks the run again before sending Restart or Replace. A changed run also invalidates a held click and requires a fresh
answer to an open Stop, Delete or Stop and suspend question. This does not add a host check when a filter hides the row.
A failed Restart that restores the old run may cost a click. The app can briefly show an earlier error after a
successful Restart too, so matching error IDs alone don’t establish that the run stayed the same. An independent review
checked the fix.

This round covered approval and dictation controls, recipe imports, Mac removal advice, launcher setup, marked actions,
CLI prompt paths and retries, and Settings feedback. I ran full independent spec reviews on each rebased plan and
checked how the changes work together, including the Claude work on main.

On Linux x86-64, `python3 scripts/record-test-run.py` recorded two runs of
`cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib -E '<selection>'` with four slots and no retries.
The first passed 3,164 tests at `bc1cf4b5` (run `77397d34-388d-4e55-9790-4f4e453e532e`). After the landing fixes I reran
the selection and added permission Copy, steering and chat questions. All 3,270 passed at `aed379d0`, the same tree as
`04224be1` (run `210e074d-c9fb-43fb-a439-078cff66e761`). No selected test skipped at runtime. The final selection was

`test(/^installation::/) | test(/^settings::/) | test(/^launcher::/) | test(/^operations::/) | test(/^session_list::bulk/) | test(/^session_list::marking_tests::/) | test(/^approvals::/) | test(/^session_pane::/) | test(/^voice::/) | test(/^focus/) | test(/^layers::/) | test(enter_on_a_recent_setup) | test(approval) | test(dictation) | test(credential_delivery) | test(recording) | test(return_focus) | test(permission_copy) | test(steering) | test(/^direct_agent::tests::questions::/)`

The final tree passed `git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown, the test
delay, instruction, TODO and changelog checks and `scripts/spec-for check` (370 warnings, no errors). I used no earlier
test results in place of these runs. I skipped unrelated suites and screenshots because the fixes concern input timing
and a warning outside the captured scenes. The Mac change is advice only, so I didn’t install or reboot. The CLI plan
changed only written rules.
