## What this was about

Typing `exit` in a shell tab can end jobs you deliberately detached. The tab closes without a question, so a warning on
the close button alone was easy to miss. You asked for advance notice without another dialog.

## Things you should know

New terminal now shows the shortcut followed by a warning about exiting the new tab's shell. The warning can wrap
without being cut off after a fixed number of lines. When a session needs recovery, the button still explains why you
can't open a tab.

Farhelm still cleans up jobs it can reach when the shell exits. Some detached jobs can survive. The warning describes a
risk and makes no guarantee about a particular job.

## Open questions and possible follow-ups

The next docs refresh should mention that typing `exit` can end detached jobs. The guide to working in a session
describes the effect of closing a tab but calls typing `exit` a clean close without spelling out that consequence. This
code plan leaves the guide to the docs flow.

## PRs

- [#6891](https://github.com/scode/farhelm/pull/6891/changes) adds the warning to New terminal help.

## Checks run, reused and skipped

On Ubuntu x86-64,
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(terminal::set::tests::|layers::tooltip_tests::|components::tests::hover_help::)/)'`
passed all 233 selected tests before and after review. Recorder runs were `f90d08df-65f6-45e5-aac3-4934dcd11cc2` and
`5d54581a-7c2b-4059-ae51-a61cb0aad390`. Reused the second run at f5e089f6 for the final revision because only the
archive entry changed. Coverage includes the shortcut, warning, unavailable control and paragraph help. Rust and changed
Markdown formatting, the new archive entry, test delays, changelog, instruction links and spec structure passed. The 385
spec warnings concern unrelated rules and references. No screenshot fixture shows the changed help. Skipped process
cleanup tests because the change leaves cleanup untouched. The test worker ran Linux. The existing Mac shortcut constant
was unchanged.

## Review gate

Opus High caught that “this tab” could mean the one already open. The warning now names the new tab's shell. Gemini 4
Neon High found no wording issues. Spec review deferred to landing (#6855), as authorized for work that follows the
approved plan.
