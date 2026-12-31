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
