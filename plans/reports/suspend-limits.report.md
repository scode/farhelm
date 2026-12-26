## What this was about

Suspend promised that a container's processes would continue on Resume. Rebooting the machine running that container
ends the processes, even though saved files survive. You asked for that distinction in the existing help and on the
suspended session page, without adding a question.

## Things you should know

The container's Suspend menu description, hover help, spoken help and suspended session page explain the reboot risk.
Pausing still frees CPU and keeps memory in use. Tensorlake sandbox wording and billing information stay the same.
Nothing changes about what Farhelm stops, preserves or starts.

## Open questions and possible follow-ups

The separate Stop and suspend help, the Hosts confirmation and the bulk Suspend explanation still describe ordinary
suspension without the reboot caveat. I left them alone because this decision covered Suspend help and the suspended
session page. A follow-up could repeat the warning there for people who go straight to those actions.

## PRs

- [#6885](https://github.com/scode/farhelm/pull/6885/changes) explains what a reboot does to paused container processes.

## Checks run, reused and skipped

On Ubuntu x86-64, ran
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(session_pane::environment_tests|session_list::environment_tests|hosts::lifecycle|environment_ui::)/)'`
through the recorder. All 68 selected tests passed in `8cd6c940-856b-43ee-a86e-61b3f1415444`. With the menu test, all 69
passed in `bed76f74-90dc-46aa-8873-6adb98d595d3` and again with final wording in `872382b4-f58c-4c9d-a584-a0a7a77cbf7a`.
The tests check container and sandbox text, including what a screen reader hears. No earlier test result was needed for
the final revision.

Rust and changed Markdown formatting, changelog, test delays, instruction links and spec structure passed. Checked only
the new archive entry to leave older formatting alone. None of the 385 spec warnings name the changed files. No
screenshot fixture shows the changed container text. Skipped reboot and provisioning tests because only wording changed.

## Review gate

Opus High caught the menu's unqualified promise and a gap in the spoken description. Both are fixed. Applied three
Gemini 4 Neon High wording suggestions, including distinguishing paused processes from an agent deliberately stopped
before suspension. Spec review deferred to landing (#6855), as you authorized for work that follows the approved plan.
